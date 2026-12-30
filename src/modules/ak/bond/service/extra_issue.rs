//! Specialized CNINFO bond-issue datasets.

use serde_json::{Map, Value};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// One translated CNINFO record serialized as the source DataFrame's flat row.
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct CninfoIssueItem {
    #[serde(flatten)]
    pub data: HashMap<String, Value>,
}

#[derive(Clone, Copy)]
enum ColumnKind {
    Text,
    Date,
    Number,
}

type Column = (&'static str, &'static str, ColumnKind);

const COMMON_ISSUE_COLUMNS: &[Column] = &[
    ("SECCODE", "债券代码", ColumnKind::Text),
    ("SECNAME", "债券简称", ColumnKind::Text),
    ("F004D", "发行起始日", ColumnKind::Date),
    ("F003D", "发行终止日", ColumnKind::Date),
    ("F006N", "计划发行总量", ColumnKind::Number),
    ("F005N", "实际发行总量", ColumnKind::Number),
    ("F007N", "发行价格", ColumnKind::Number),
    ("F008N", "单位面值", ColumnKind::Number),
    ("F009D", "缴款日", ColumnKind::Date),
    ("F028N", "增发次数", ColumnKind::Number),
    ("F002V", "交易市场", ColumnKind::Text),
    ("F013V", "发行方式", ColumnKind::Text),
    ("F014V", "发行对象", ColumnKind::Text),
    ("DECLAREDATE", "公告日期", ColumnKind::Date),
    ("BONDNAME", "债券名称", ColumnKind::Text),
];

const CORPORATE_ISSUE_COLUMNS: &[Column] = &[
    ("SECCODE", "债券代码", ColumnKind::Text),
    ("SECNAME", "债券简称", ColumnKind::Text),
    ("DECLAREDATE", "公告日期", ColumnKind::Date),
    ("F003D", "交易所网上发行起始日", ColumnKind::Date),
    ("F004D", "交易所网上发行终止日", ColumnKind::Date),
    ("F005N", "计划发行总量", ColumnKind::Number),
    ("F006N", "实际发行总量", ColumnKind::Number),
    ("F008N", "发行面值", ColumnKind::Number),
    ("F007N", "发行价格", ColumnKind::Number),
    ("F013V", "发行方式", ColumnKind::Text),
    ("F014V", "发行对象", ColumnKind::Text),
    ("F015V", "发行范围", ColumnKind::Text),
    ("F017V", "承销方式", ColumnKind::Text),
    ("F022N", "最小认购单位", ColumnKind::Number),
    ("F023V", "募资用途说明", ColumnKind::Text),
    ("F052N", "最低认购额", ColumnKind::Number),
    ("BONDNAME", "债券名称", ColumnKind::Text),
];

const CB_ISSUE_COLUMNS: &[Column] = &[
    ("SECCODE", "债券代码", ColumnKind::Text),
    ("SECNAME", "债券简称", ColumnKind::Text),
    ("DECLAREDATE", "公告日期", ColumnKind::Date),
    ("F029D", "发行起始日", ColumnKind::Date),
    ("F003D", "发行终止日", ColumnKind::Date),
    ("F005N", "计划发行总量", ColumnKind::Number),
    ("F006N", "实际发行总量", ColumnKind::Number),
    ("F007N", "发行面值", ColumnKind::Number),
    ("F052N", "发行价格", ColumnKind::Number),
    ("F013V", "发行方式", ColumnKind::Text),
    ("F014V", "发行对象", ColumnKind::Text),
    ("F015V", "发行范围", ColumnKind::Text),
    ("F017V", "承销方式", ColumnKind::Text),
    ("F021V", "募资用途说明", ColumnKind::Text),
    ("F026N", "初始转股价格", ColumnKind::Number),
    ("F027D", "转股开始日期", ColumnKind::Date),
    ("F053D", "转股终止日期", ColumnKind::Date),
    ("F051D", "网上申购日期", ColumnKind::Date),
    ("F031V", "网上申购代码", ColumnKind::Text),
    ("F032V", "网上申购简称", ColumnKind::Text),
    ("F008N", "网上申购数量上限", ColumnKind::Number),
    ("F066N", "网上申购数量下限", ColumnKind::Number),
    ("F067N", "网上申购单位", ColumnKind::Number),
    ("F068D", "网上申购中签结果公告日及退款日", ColumnKind::Date),
    ("F004D", "优先申购日", ColumnKind::Date),
    ("F065N", "配售价格", ColumnKind::Number),
    ("F028D", "债权登记日", ColumnKind::Date),
    ("F054D", "优先申购缴款日", ColumnKind::Date),
    ("F086V", "转股代码", ColumnKind::Text),
    ("F002V", "交易市场", ColumnKind::Text),
    ("BONDNAME", "债券名称", ColumnKind::Text),
];

const CB_CONVERSION_COLUMNS: &[Column] = &[
    ("SECCODE", "债券代码", ColumnKind::Text),
    ("SECNAME", "债券简称", ColumnKind::Text),
    ("DECLAREDATE", "公告日期", ColumnKind::Date),
    ("F001V", "转股代码", ColumnKind::Text),
    ("F002V", "转股简称", ColumnKind::Text),
    ("F003N", "转股价格", ColumnKind::Number),
    ("F004D", "自愿转换期起始日", ColumnKind::Date),
    ("F005D", "自愿转换期终止日", ColumnKind::Date),
    ("F017V", "标的股票", ColumnKind::Text),
    ("BONDNAME", "债券名称", ColumnKind::Text),
];

/// Treasury-bond issuance records, matching `bond_treasury_issue_cninfo`.
pub async fn get_bond_treasury_issue_cninfo(
    start_date: &str,
    end_date: &str,
) -> Result<Vec<CninfoIssueItem>, String> {
    fetch_issue_records(
        "p_sysapi1120",
        Some((start_date, end_date)),
        COMMON_ISSUE_COLUMNS,
    )
    .await
}

/// Local-government bond issuance records, matching
/// `bond_local_government_issue_cninfo`.
pub async fn get_bond_local_government_issue_cninfo(
    start_date: &str,
    end_date: &str,
) -> Result<Vec<CninfoIssueItem>, String> {
    fetch_issue_records(
        "p_sysapi1121",
        Some((start_date, end_date)),
        COMMON_ISSUE_COLUMNS,
    )
    .await
}

/// Corporate bond issuance records, matching `bond_corporate_issue_cninfo`.
pub async fn get_bond_corporate_issue_cninfo(
    start_date: &str,
    end_date: &str,
) -> Result<Vec<CninfoIssueItem>, String> {
    fetch_issue_records(
        "p_sysapi1122",
        Some((start_date, end_date)),
        CORPORATE_ISSUE_COLUMNS,
    )
    .await
}

/// Convertible bond issuance records, matching `bond_cb_issue_cninfo`.
pub async fn get_bond_cb_issue_cninfo(
    start_date: &str,
    end_date: &str,
) -> Result<Vec<CninfoIssueItem>, String> {
    fetch_issue_records(
        "p_sysapi1123",
        Some((start_date, end_date)),
        CB_ISSUE_COLUMNS,
    )
    .await
}

/// Convertible-bond conversion records, matching `bond_cb_conversion_cninfo`.
pub async fn get_bond_cb_conversion_cninfo() -> Result<Vec<CninfoIssueItem>, String> {
    fetch_issue_records("p_sysapi1124", None, CB_CONVERSION_COLUMNS).await
}

async fn fetch_issue_records(
    endpoint: &str,
    date_range: Option<(&str, &str)>,
    columns: &[Column],
) -> Result<Vec<CninfoIssueItem>, String> {
    let url = format!("http://webapi.cninfo.com.cn/api/sysapi/{endpoint}");
    let client = reqwest::Client::builder()
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/93.0.4577.63 Safari/537.36",
        )
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let mut request = client
        .post(url)
        .header("Accept", "*/*")
        .header("Accept-Enckey", encrypted_timestamp_key()?)
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .header("Cache-Control", "no-cache")
        .header("Origin", "http://webapi.cninfo.com.cn")
        .header("Pragma", "no-cache")
        .header("Referer", "http://webapi.cninfo.com.cn/")
        .header("X-Requested-With", "XMLHttpRequest");

    if let Some((start_date, end_date)) = date_range {
        let start_date = format_cninfo_date(start_date);
        let end_date = format_cninfo_date(end_date);
        request = request.query(&[("sdate", start_date), ("edate", end_date)]);
    }

    let response = request
        .send()
        .await
        .map_err(|e| format!("请求巨潮资讯债券发行接口失败: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("巨潮资讯接口状态码: {}", response.status()));
    }

    let json: Value = response
        .json()
        .await
        .map_err(|e| format!("解析巨潮资讯 JSON 失败: {}", e))?;
    if json["resultcode"].as_i64().is_some_and(|code| code != 200) {
        return Err(format!(
            "巨潮资讯接口返回错误: {}",
            json["resultmsg"].as_str().unwrap_or("未知错误")
        ));
    }
    let records = json["records"]
        .as_array()
        .ok_or_else(|| "巨潮资讯响应中缺失 records 字段".to_string())?;

    Ok(parse_records(records, columns))
}

fn format_cninfo_date(date: &str) -> String {
    let chars: Vec<char> = date.chars().collect();
    format!(
        "{}-{}-{}",
        chars.iter().take(4).collect::<String>(),
        chars.iter().skip(4).take(2).collect::<String>(),
        chars.iter().skip(6).collect::<String>()
    )
}

fn parse_records(records: &[Value], columns: &[Column]) -> Vec<CninfoIssueItem> {
    records
        .iter()
        .map(|record| {
            let mut row = Map::new();
            for (source, target, kind) in columns {
                let value = record
                    .get(*source)
                    .map(|value| parse_column(value, *kind))
                    .unwrap_or(Value::Null);
                row.insert((*target).to_string(), value);
            }
            CninfoIssueItem {
                data: row.into_iter().collect(),
            }
        })
        .collect()
}

fn parse_column(value: &Value, kind: ColumnKind) -> Value {
    if value.is_null() {
        return Value::Null;
    }
    let text = match value {
        Value::String(text) => text.as_str(),
        _ => {
            return match kind {
                ColumnKind::Text => value.clone(),
                ColumnKind::Date => value
                    .as_i64()
                    .and_then(|number| normalize_date(&number.to_string()))
                    .map(Value::String)
                    .unwrap_or(Value::Null),
                ColumnKind::Number => value
                    .as_f64()
                    .and_then(serde_json::Number::from_f64)
                    .map(Value::Number)
                    .unwrap_or(Value::Null),
            }
        }
    };

    match kind {
        ColumnKind::Text => value.clone(),
        ColumnKind::Date => normalize_date(text)
            .map(Value::String)
            .unwrap_or(Value::Null),
        ColumnKind::Number => text
            .trim()
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
    }
}

fn normalize_date(date: &str) -> Option<String> {
    let date = date.trim();
    for format in ["%Y-%m-%d", "%Y%m%d", "%Y/%m/%d"] {
        if let Ok(date) = chrono::NaiveDate::parse_from_str(date, format) {
            return Some(date.format("%Y-%m-%d").to_string());
        }
    }
    date.split_once('T')
        .and_then(|(date, _)| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
        .or_else(|| {
            date.split_once(' ')
                .and_then(|(date, _)| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
        })
        .map(|date| date.format("%Y-%m-%d").to_string())
}

fn encrypted_timestamp_key() -> Result<String, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("获取当前时间失败: {}", e))?
        .as_secs()
        .to_string();
    let mut padded = timestamp.into_bytes();
    let padding = 16 - (padded.len() % 16);
    padded.extend(std::iter::repeat(padding as u8).take(padding));

    const KEY: [u8; 16] = *b"1234567887654321";
    let mut previous = KEY;
    let mut ciphertext = Vec::with_capacity(padded.len());
    for block in padded.chunks_exact(16) {
        let mut block: [u8; 16] = block.try_into().expect("AES block has 16 bytes");
        for (byte, previous_byte) in block.iter_mut().zip(previous) {
            *byte ^= previous_byte;
        }
        aes128_encrypt_block(&mut block, &KEY);
        ciphertext.extend_from_slice(&block);
        previous = block;
    }
    Ok(base64_encode(&ciphertext))
}

fn aes128_encrypt_block(block: &mut [u8; 16], key: &[u8; 16]) {
    const SBOX: [u8; 256] = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab,
        0x76, 0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4,
        0x72, 0xc0, 0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71,
        0xd8, 0x31, 0x15, 0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2,
        0xeb, 0x27, 0xb2, 0x75, 0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6,
        0xb3, 0x29, 0xe3, 0x2f, 0x84, 0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb,
        0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf, 0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45,
        0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8, 0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5,
        0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2, 0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44,
        0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73, 0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a,
        0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb, 0xe0, 0x32, 0x3a, 0x0a, 0x49,
        0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79, 0xe7, 0xc8, 0x37, 0x6d,
        0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08, 0xba, 0x78, 0x25,
        0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a, 0x70, 0x3e,
        0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e, 0xe1,
        0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
        0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb,
        0x16,
    ];
    const RCON: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

    let mut round_keys = [0u8; 176];
    round_keys[..16].copy_from_slice(key);
    let mut generated = 16;
    let mut round = 0;
    let mut temp = [0u8; 4];
    while generated < round_keys.len() {
        temp.copy_from_slice(&round_keys[generated - 4..generated]);
        if generated % 16 == 0 {
            temp.rotate_left(1);
            temp.iter_mut()
                .for_each(|byte| *byte = SBOX[*byte as usize]);
            temp[0] ^= RCON[round];
            round += 1;
        }
        for byte in temp {
            round_keys[generated] = round_keys[generated - 16] ^ byte;
            generated += 1;
        }
    }

    add_round_key(block, &round_keys[..16]);
    for round in 1..10 {
        block
            .iter_mut()
            .for_each(|byte| *byte = SBOX[*byte as usize]);
        shift_rows(block);
        mix_columns(block);
        add_round_key(block, &round_keys[round * 16..(round + 1) * 16]);
    }
    block
        .iter_mut()
        .for_each(|byte| *byte = SBOX[*byte as usize]);
    shift_rows(block);
    add_round_key(block, &round_keys[160..176]);
}

fn add_round_key(block: &mut [u8; 16], round_key: &[u8]) {
    for (byte, key_byte) in block.iter_mut().zip(round_key) {
        *byte ^= key_byte;
    }
}

fn shift_rows(state: &mut [u8; 16]) {
    let previous = *state;
    for row in 0..4 {
        for column in 0..4 {
            state[row + 4 * column] = previous[row + 4 * ((column + row) % 4)];
        }
    }
}

fn mix_columns(state: &mut [u8; 16]) {
    for column in state.chunks_exact_mut(4) {
        let [a, b, c, d] = [column[0], column[1], column[2], column[3]];
        let xtime = |value: u8| (value << 1) ^ if value & 0x80 == 0 { 0 } else { 0x1b };
        column[0] = xtime(a) ^ (xtime(b) ^ b) ^ c ^ d;
        column[1] = a ^ xtime(b) ^ (xtime(c) ^ c) ^ d;
        column[2] = a ^ b ^ xtime(c) ^ (xtime(d) ^ d);
        column[3] = (xtime(a) ^ a) ^ b ^ c ^ xtime(d);
    }
}

fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let first = chunk[0] as u32;
        let second = chunk.get(1).copied().unwrap_or(0) as u32;
        let third = chunk.get(2).copied().unwrap_or(0) as u32;
        let bits = (first << 16) | (second << 8) | third;
        encoded.push(ALPHABET[((bits >> 18) & 0x3f) as usize] as char);
        encoded.push(ALPHABET[((bits >> 12) & 0x3f) as usize] as char);
        encoded.push(if chunk.len() > 1 {
            ALPHABET[((bits >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        encoded.push(if chunk.len() > 2 {
            ALPHABET[(bits & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::{
        aes128_encrypt_block, parse_records, CB_CONVERSION_COLUMNS, CB_ISSUE_COLUMNS,
        COMMON_ISSUE_COLUMNS, CORPORATE_ISSUE_COLUMNS,
    };
    use serde_json::json;

    #[test]
    fn parses_common_issue_columns_and_coerces_invalid_values() {
        let records = [json!({
            "SECCODE": "010107",
            "SECNAME": "国债示例",
            "F004D": "2026-09-14 00:00:00",
            "F003D": "not-a-date",
            "F006N": "100.5",
            "F005N": null
        })];
        let rows = parse_records(&records, COMMON_ISSUE_COLUMNS);

        assert_eq!(rows[0].data["债券代码"], "010107");
        assert_eq!(rows[0].data["发行起始日"], "2026-09-14");
        assert!(rows[0].data["发行终止日"].is_null());
        assert_eq!(rows[0].data["计划发行总量"], 100.5);
        assert!(rows[0].data["实际发行总量"].is_null());
        assert!(rows[0].data["公告日期"].is_null());
        let serialized = serde_json::to_value(&rows[0]).unwrap();
        assert_eq!(serialized["债券代码"], "010107");
        assert!(serialized.get("data").is_none());
    }

    #[test]
    fn corporate_issue_maps_its_distinct_output_columns() {
        let records = [json!({
            "F003D": "2026-01-02",
            "F004D": "2026-01-03",
            "F008N": 100,
            "F022N": "1000",
            "F023V": "项目建设"
        })];
        let rows = parse_records(&records, CORPORATE_ISSUE_COLUMNS);

        assert_eq!(rows[0].data["交易所网上发行起始日"], "2026-01-02");
        assert_eq!(rows[0].data["交易所网上发行终止日"], "2026-01-03");
        assert_eq!(rows[0].data["发行面值"], 100.0);
        assert_eq!(rows[0].data["最小认购单位"], 1000.0);
        assert_eq!(rows[0].data["募资用途说明"], "项目建设");
    }

    #[test]
    fn convertible_issue_and_conversion_have_separate_columns() {
        let issue_records = [json!({
            "F029D": "2026-02-03",
            "F026N": "12.34",
            "F031V": "370001",
            "F068D": "2026-02-10"
        })];
        let issue_rows = parse_records(&issue_records, CB_ISSUE_COLUMNS);
        assert_eq!(issue_rows[0].data["发行起始日"], "2026-02-03");
        assert_eq!(issue_rows[0].data["初始转股价格"], 12.34);
        assert_eq!(issue_rows[0].data["网上申购代码"], "370001");
        assert_eq!(
            issue_rows[0].data["网上申购中签结果公告日及退款日"],
            "2026-02-10"
        );

        let conversion_records = [json!({
            "F001V": "110001",
            "F003N": "15.5",
            "F017V": "示例股票"
        })];
        let conversion_rows = parse_records(&conversion_records, CB_CONVERSION_COLUMNS);
        assert_eq!(conversion_rows[0].data["转股代码"], "110001");
        assert_eq!(conversion_rows[0].data["转股价格"], 15.5);
        assert_eq!(conversion_rows[0].data["标的股票"], "示例股票");
    }

    #[test]
    fn aes_encryption_matches_aes_128_known_vector() {
        let key = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ];
        let mut block = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        aes128_encrypt_block(&mut block, &key);
        assert_eq!(
            block,
            [
                0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4,
                0xc5, 0x5a
            ]
        );
    }
}
