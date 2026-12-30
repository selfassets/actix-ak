use crate::modules::ak::calendar::dto::TradeDateItem;
use chrono::{Duration, NaiveDate};
use std::collections::BTreeSet;

const SINA_TRADE_DATE_URL: &str = "https://finance.sina.com.cn/realstock/company/klc_td_sh.txt";
const SINA_EPOCH_OFFSET_DAYS: i64 = 7657;

struct BitReader {
    values: Vec<u8>,
    position: usize,
}

impl BitReader {
    fn new(encoded: &str) -> Result<Self, String> {
        let mut values = Vec::with_capacity(encoded.len());
        for byte in encoded.bytes() {
            let value = match byte {
                b'A'..=b'Z' => byte - b'A',
                b'a'..=b'z' => byte - b'a' + 26,
                b'0'..=b'9' => byte - b'0' + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return Err("新浪交易日历包含无法识别的编码字符".to_string()),
            };
            values.push(value);
        }
        Ok(Self {
            values,
            position: 0,
        })
    }

    fn read_bit(&mut self) -> bool {
        let value = self
            .values
            .get(self.position / 6)
            .map(|value| value & (1 << (self.position % 6)) != 0)
            .unwrap_or(false);
        self.position += 1;
        value
    }

    fn read_bits(&mut self, width: usize) -> Result<u64, String> {
        if width > 62 {
            return Err("新浪交易日历编码字段长度异常".to_string());
        }
        let mut value = 0u64;
        for bit in 0..width {
            if self.read_bit() {
                value |= 1u64 << bit;
            }
        }
        Ok(value)
    }

    fn read_unary_signed(&mut self) -> i64 {
        let sign = if self.read_bit() { 1 } else { -1 };
        let mut magnitude = 1;
        while self.read_bit() {
            magnitude += 1;
        }
        sign * magnitude
    }
}

/// 解码新浪压缩交易日历数据，仅保留日历格式使用的交易日期分支。
fn decode_trade_dates(encoded: &str) -> Result<Vec<NaiveDate>, String> {
    let mut bits = BitReader::new(encoded)?;
    let _version = bits.read_bits(12)?;
    let format = bits.read_bits(6)?;
    if format != 63 {
        return Err("新浪交易日历编码版本不受支持".to_string());
    }

    let mut day_offset = bits.read_bits(18)? as i64 - 1;
    let end_offset = bits.read_bits(18)? as i64;
    let mut skip_width = 0i64;
    let mut next_date_gap = -1i64;
    let mut dates = Vec::new();

    while day_offset < end_offset {
        day_offset += 1;
        let weekday = day_offset.rem_euclid(7);
        if weekday == 3 || weekday == 4 {
            day_offset += 5 - weekday;
        }

        let date = NaiveDate::from_ymd_opt(1970, 1, 1)
            .and_then(|epoch| {
                epoch.checked_add_signed(Duration::days(SINA_EPOCH_OFFSET_DAYS + day_offset))
            })
            .ok_or_else(|| "新浪交易日历日期超出有效范围".to_string())?;
        if next_date_gap <= 0 {
            if bits.read_bit() {
                skip_width += bits.read_unary_signed();
            }
            let width = skip_width
                .checked_mul(3)
                .ok_or_else(|| "新浪交易日历编码字段长度异常".to_string())?
                .max(0) as usize;
            next_date_gap = bits.read_bits(width)? as i64 + 1;
            if dates.is_empty() {
                dates.push(date);
                next_date_gap -= 1;
            } else {
                dates.push(date);
            }
        } else {
            dates.push(date);
        }
        next_date_gap -= 1;
    }

    if dates.is_empty() {
        return Err("新浪交易日历未返回交易日期".to_string());
    }
    Ok(dates)
}

fn extract_encoded_dates(response: &str) -> Result<&str, String> {
    let assignment = response
        .find("datelist")
        .and_then(|index| response[index..].find('=').map(|offset| index + offset + 1))
        .ok_or_else(|| "新浪交易日历响应格式不匹配".to_string())?;
    let value = response[assignment..].trim_start();
    let quoted = value
        .strip_prefix('"')
        .ok_or_else(|| "新浪交易日历响应缺少编码数据".to_string())?;
    let end = quoted
        .find('"')
        .ok_or_else(|| "新浪交易日历响应编码数据未闭合".to_string())?;
    Ok(&quoted[..end])
}

/// 获取新浪财经历史交易日历。
pub async fn get_calendar_trade_date_hist_sina() -> Result<Vec<TradeDateItem>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|error| format!("构建 HTTP 客户端失败: {}", error))?;
    let response = client
        .get(SINA_TRADE_DATE_URL)
        .send()
        .await
        .map_err(|error| format!("请求新浪交易日历失败: {}", error))?;
    if !response.status().is_success() {
        return Err(format!("新浪交易日历响应状态码: {}", response.status()));
    }
    let body = response
        .text()
        .await
        .map_err(|error| format!("读取新浪交易日历响应失败: {}", error))?;
    let encoded = extract_encoded_dates(&body)?;
    let dates = decode_trade_dates(encoded)?;

    let dates: BTreeSet<_> = dates
        .into_iter()
        .chain(std::iter::once(
            NaiveDate::from_ymd_opt(1992, 5, 4).expect("fixed valid calendar date"),
        ))
        .collect();
    Ok(dates
        .into_iter()
        .map(|date| TradeDateItem {
            trade_date: date.format("%Y-%m-%d").to_string(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_bits(fields: &[(u64, usize)]) -> String {
        const BASE64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut stream = Vec::new();
        for (value, width) in fields {
            for bit in 0..*width {
                stream.push(((value >> bit) & 1) as u8);
            }
        }
        let mut encoded = String::new();
        for chunk in stream.chunks(6) {
            let value = chunk
                .iter()
                .enumerate()
                .fold(0u8, |acc, (bit, value)| acc | (value << bit));
            encoded.push(BASE64[value as usize] as char);
        }
        encoded
    }

    #[test]
    fn decodes_encoded_calendar_date() {
        let encoded = encode_bits(&[(0, 12), (63, 6), (1, 18), (1, 18), (0, 1)]);
        let dates = decode_trade_dates(&encoded).expect("valid encoded calendar");

        assert_eq!(dates.len(), 1);
        assert_eq!(
            dates[0],
            NaiveDate::from_ymd_opt(1970, 1, 1)
                .unwrap()
                .checked_add_signed(Duration::days(SINA_EPOCH_OFFSET_DAYS + 1))
                .unwrap()
        );
    }

    #[test]
    fn extracts_encoded_value_from_sina_response() {
        assert_eq!(
            extract_encoded_dates(r#"var datelist="abc+/";var KLC_TD_SH=datelist;"#).unwrap(),
            "abc+/"
        );
    }
}
