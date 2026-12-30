//! Service implementations for AkShare equity-index endpoints.

use crate::modules::ak::index::dto::IndexQuery;
use serde_json::{json, Value};
use std::collections::HashMap;

const EM_CLIST: &str = "https://80.push2.eastmoney.com/api/qt/clist/get";
const EM_KLINE: &str = "https://push2his.eastmoney.com/api/qt/stock/kline/get";

type Rows = Vec<Value>;
static NULL_VALUE: Value = Value::Null;

async fn get_text(url: &str, query: &[(&str, String)]) -> Result<String, String> {
    let response = reqwest::Client::new()
        .get(url)
        .query(query)
        .header("User-Agent", "Mozilla/5.0")
        .send()
        .await
        .map_err(|e| format!("HTTP request failed: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("upstream returned HTTP {}", response.status()));
    }
    response
        .text()
        .await
        .map_err(|e| format!("response read failed: {e}"))
}

async fn get_json(url: &str, query: &[(&str, String)]) -> Result<Value, String> {
    let text = get_text(url, query).await?;
    serde_json::from_str(&text).map_err(|e| format!("invalid JSON response: {e}"))
}

fn as_rows(value: &Value) -> Vec<Value> {
    if let Some(rows) = value.as_array() {
        return rows.clone();
    }
    if let Some(rows) = value.as_object() {
        let mut keyed: Vec<_> = rows.iter().collect();
        keyed.sort_by_key(|(key, _)| key.parse::<u64>().unwrap_or(u64::MAX));
        return keyed.into_iter().map(|(_, row)| row.clone()).collect();
    }
    Vec::new()
}

fn field<'a>(row: &'a Value, key: &str) -> &'a Value {
    row.get(key).unwrap_or(&NULL_VALUE)
}

fn number(value: &Value) -> Value {
    if value.is_null() {
        return Value::Null;
    }
    let raw = value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| value.to_string())
        .replace(',', "")
        .trim()
        .to_string();
    if raw.is_empty() || raw == "-" || raw == "--" {
        return Value::Null;
    }
    raw.parse::<f64>()
        .ok()
        .and_then(serde_json::Number::from_f64)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

fn as_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn scaled_number(value: Value, scale: f64) -> Value {
    value
        .as_f64()
        .and_then(|v| serde_json::Number::from_f64(v * scale))
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

fn em_rows_from_kline(data: &Value) -> Result<Vec<Vec<String>>, String> {
    let rows = data
        .get("data")
        .and_then(|v| v.get("klines"))
        .and_then(Value::as_array)
        .ok_or_else(|| "Eastmoney response is missing data.klines".to_string())?;
    rows.iter()
        .map(|row| {
            row.as_str()
                .map(|s| s.split(',').map(str::to_owned).collect())
                .ok_or_else(|| "Eastmoney kline row is not a string".to_string())
        })
        .collect()
}

fn kline_query(
    secid: &str,
    period: &str,
    start: &str,
    end: &str,
    adjust: &str,
) -> Vec<(&'static str, String)> {
    vec![
        ("secid", secid.to_string()),
        ("ut", "7eea3edcaed734bea9cbfc24409ed989".to_string()),
        ("fields1", "f1,f2,f3,f4,f5,f6".to_string()),
        (
            "fields2",
            "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61,f62,f63,f64".to_string(),
        ),
        ("klt", period.to_string()),
        ("fqt", adjust.to_string()),
        ("beg", start.to_string()),
        ("end", end.to_string()),
    ]
}

fn day_in_range(day: &str, start: &str, end: &str) -> bool {
    let day = day.replace('-', "");
    let start = start.replace('-', "");
    let end = end.replace('-', "");
    (start.is_empty() || day >= start) && (end.is_empty() || day <= end)
}

async fn eastmoney_list(fs: &str, fields: &str, page_size: usize) -> Result<Rows, String> {
    let mut output = Vec::new();
    let mut page = 1usize;
    loop {
        let query = [
            ("pn", page.to_string()),
            ("pz", page_size.to_string()),
            ("po", "1".to_string()),
            ("np", "1".to_string()),
            ("ut", "bd1d9ddb04089700cf9c27f6f7426281".to_string()),
            ("fltt", "2".to_string()),
            ("invt", "2".to_string()),
            ("fid", "f3".to_string()),
            ("fs", fs.to_string()),
            ("fields", fields.to_string()),
        ];
        let data = get_json(EM_CLIST, &query).await?;
        let body = data
            .get("data")
            .ok_or("Eastmoney response is missing data")?;
        let rows = body.get("diff").map(as_rows).unwrap_or_default();
        if rows.is_empty() {
            break;
        }
        let count = output.len() + rows.len();
        output.extend(rows);
        let total = body.get("total").and_then(Value::as_u64).unwrap_or(0) as usize;
        if total > 0 && count >= total || rows_len_is_short(count, page_size) {
            break;
        }
        page += 1;
    }
    Ok(output)
}

fn rows_len_is_short(current_count: usize, page_size: usize) -> bool {
    current_count == 0 || current_count % page_size != 0
}

fn index_code_market_map(rows: &[Value]) -> HashMap<String, String> {
    rows.iter()
        .filter_map(|row| Some((as_string(field(row, "f12"))?, as_string(field(row, "f13"))?)))
        .collect()
}

async fn get_index_code_market_map() -> Result<HashMap<String, String>, String> {
    let rows = eastmoney_list(
        "b:MK0010,m:1+t:1,m:0 t:5,m:1+s:3,m:0+t:5,m:2",
        "f3,f12,f13",
        100,
    )
    .await?;
    Ok(index_code_market_map(&rows))
}

fn code_candidates(
    symbol: &str,
    default_market: &str,
    mapping: Option<&HashMap<String, String>>,
) -> Vec<String> {
    if let Some(market) = mapping.and_then(|m| m.get(symbol)) {
        return vec![format!("{market}.{symbol}")];
    }
    if let Some((prefix, code)) = ["sz", "sh", "csi", "bj"]
        .iter()
        .find_map(|prefix| symbol.strip_prefix(prefix).map(|code| (*prefix, code)))
    {
        let market = match prefix {
            "sz" | "bj" => "0",
            "sh" => "1",
            "csi" => "2",
            _ => default_market,
        };
        return vec![format!("{market}.{code}")];
    }
    ["1", "0", "2", "47"]
        .iter()
        .map(|market| format!("{market}.{symbol}"))
        .collect()
}

async fn eastmoney_hist(
    symbol: &str,
    period: &str,
    start: &str,
    end: &str,
    mapping: Option<&HashMap<String, String>>,
) -> Result<(Value, Vec<Vec<String>>), String> {
    let secids = code_candidates(symbol, "1", mapping);
    let mut last_error = "no matching Eastmoney security".to_string();
    for secid in secids {
        let query = kline_query(&secid, period, start, end, "0");
        let data = get_json(EM_KLINE, &query).await?;
        if data.get("data").is_some_and(|d| !d.is_null()) {
            return Ok((data.clone(), em_rows_from_kline(&data)?));
        }
        last_error = format!("Eastmoney has no history for {symbol}");
    }
    Err(last_error)
}

fn value_for(row: &[String], index: usize) -> Value {
    row.get(index)
        .map(|v| number(&Value::String(v.clone())))
        .unwrap_or(Value::Null)
}

fn parse_daily_kline(rows: Vec<Vec<String>>, start: &str, end: &str) -> Rows {
    rows.into_iter()
        .filter(|r| r.len() >= 7 && day_in_range(&r[0], start, end))
        .map(|r| {
            json!({
                "日期": r[0],
                "开盘": value_for(&r, 1),
                "收盘": value_for(&r, 2),
                "最高": value_for(&r, 3),
                "最低": value_for(&r, 4),
                "成交量": value_for(&r, 5),
                "成交额": value_for(&r, 6),
                "振幅": value_for(&r, 7),
                "涨跌幅": value_for(&r, 8),
                "涨跌额": value_for(&r, 9),
                "换手率": value_for(&r, 10),
            })
        })
        .collect()
}

fn valid_period(period: &str, valid: &[&str]) -> Result<(), String> {
    if valid.contains(&period) {
        Ok(())
    } else {
        Err(format!(
            "invalid period {period:?}; expected one of {}",
            valid.join(", ")
        ))
    }
}

fn sina_history_unavailable(source: &str) -> Result<Rows, String> {
    Err(format!(
        "{source} history uses AkShare's custom JavaScript obfuscation decoder; it cannot be decoded faithfully with the available Rust dependencies"
    ))
}

/// 新浪财经 A 股指数实时行情。
pub async fn index_zh_spot_sina() -> Result<Rows, String> {
    let count_text = get_text(
        "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeStockCountSimple",
        &[("node", "hs_s".into())],
    )
    .await?;
    let count = count_text
        .chars()
        .filter(char::is_ascii_digit)
        .collect::<String>()
        .parse::<usize>()
        .map_err(|e| format!("invalid Sina index count: {e}"))?;
    let page_count = count.div_ceil(80);
    let mut output = Vec::new();
    for page in 1..=page_count {
        let text = get_text(
            "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData",
            &[
                ("page", page.to_string()),
                ("num", "80".to_string()),
                ("sort", "symbol".to_string()),
                ("asc", "1".to_string()),
                ("node", "hs_s".to_string()),
                ("_s_r_a", "page".to_string()),
            ],
        )
        .await?;
        let rows: Value =
            serde_json::from_str(&text).map_err(|e| format!("invalid Sina spot JSON: {e}"))?;
        for row in as_rows(&rows) {
            output.push(json!({
                "代码": field(&row, "symbol"),
                "名称": field(&row, "name"),
                "最新价": number(field(&row, "trade")),
                "涨跌额": number(field(&row, "pricechange")),
                "涨跌幅": number(field(&row, "changepercent")),
                "昨收": number(field(&row, "settlement")),
                "今开": number(field(&row, "open")),
                "最高": number(field(&row, "high")),
                "最低": number(field(&row, "low")),
                "成交量": number(field(&row, "volume")),
                "成交额": number(field(&row, "amount")),
            }));
        }
    }
    Ok(output)
}

/// 东方财富沪深京指数实时行情。
pub async fn index_zh_spot_em(symbol: &str) -> Result<Rows, String> {
    let fs = match symbol {
        "上证系列指数" => "m:1+t:1",
        "深证系列指数" => "m:0 t:5",
        "指数成份" => "m:1+s:3,m:0+t:5",
        "中证系列指数" => "m:2",
        "沪深重要指数" => "b:MK0010",
        other => return Err(format!("unsupported index_zh_spot_em symbol: {other}")),
    };
    let rows = eastmoney_list(
        fs,
        "f1,f2,f3,f4,f5,f6,f7,f10,f12,f13,f14,f15,f16,f17,f18",
        100,
    )
    .await?;
    Ok(rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            json!({
                "序号": i + 1,
                "代码": field(row, "f12"),
                "名称": field(row, "f14"),
                "最新价": number(field(row, "f2")),
                "涨跌幅": number(field(row, "f3")),
                "涨跌额": number(field(row, "f4")),
                "成交量": number(field(row, "f5")),
                "成交额": number(field(row, "f6")),
                "振幅": number(field(row, "f7")),
                "最高": number(field(row, "f15")),
                "最低": number(field(row, "f16")),
                "今开": number(field(row, "f17")),
                "昨收": number(field(row, "f18")),
                "量比": number(field(row, "f10")),
            })
        })
        .collect())
}

/// 新浪日线数据使用 AkShare 的混淆 JavaScript 数据协议。
pub async fn index_zh_daily_sina(_symbol: &str) -> Result<Rows, String> {
    sina_history_unavailable("index_zh_daily_sina")
}

/// 腾讯证券指数/股票日线前复权行情。
pub async fn index_zh_daily_tx(
    symbol: &str,
    start_date: &str,
    end_date: &str,
) -> Result<Rows, String> {
    validate_date_range(start_date, end_date, true)?;
    let start = if start_date.is_empty() {
        tencent_earliest_date(symbol).await?
    } else {
        start_date.to_string()
    };
    let end = if end_date.is_empty() {
        chrono::Utc::now().format("%Y%m%d").to_string()
    } else {
        end_date.to_string()
    };
    let start_year = start[..4]
        .parse::<i32>()
        .map_err(|_| "start_date must be YYYYMMDD".to_string())?;
    let end_year = end[..4]
        .parse::<i32>()
        .map_err(|_| "end_date must be YYYYMMDD".to_string())?;
    let mut output = Vec::new();
    for year in start_year..=end_year {
        let param = format!("{symbol},day,{}-01-01,{}-12-31,640,qfq", year, year + 1);
        let text = get_text(
            "https://proxy.finance.qq.com/ifzqgtimg/appstock/app/newfqkline/get",
            &[
                ("_var", "kline_dayqfq".to_string()),
                ("param", param),
                ("r", "0.8205512681390605".to_string()),
            ],
        )
        .await?;
        let payload = jsonp_payload(&text)?;
        let symbol_data = payload
            .get("data")
            .and_then(|v| v.get(symbol))
            .ok_or_else(|| format!("Tencent response has no data for {symbol}"))?;
        let rows = symbol_data
            .get("day")
            .or_else(|| symbol_data.get("qfqday"))
            .and_then(Value::as_array)
            .ok_or_else(|| "Tencent response has no daily kline array".to_string())?;
        for row in rows {
            let Some(values) = row.as_array() else {
                continue;
            };
            if values.len() <= 8 {
                return Err("Tencent daily kline omitted turnover/amount fields".into());
            }
            let date = values[0].as_str().unwrap_or_default();
            if !day_in_range(&date.replace('-', ""), &start, &end) {
                continue;
            }
            let volume = scaled_number(number(&values[5]), 100.0);
            let turnover = scaled_number(number(&values[7]), 0.01);
            let amount = scaled_number(number(&values[8]), 10000.0);
            output.push(json!({
                "date": date,
                "open": number(&values[1]),
                "close": number(&values[2]),
                "high": number(&values[3]),
                "low": number(&values[4]),
                "volume": volume,
                "turnover": turnover,
                "amount": amount,
            }));
        }
    }
    Ok(output)
}

async fn tencent_earliest_date(symbol: &str) -> Result<String, String> {
    let response = get_text(
        "https://web.ifzq.gtimg.cn/other/klineweb/klineWeb/weekTrends",
        &[
            ("code", symbol.to_string()),
            ("type", "qfq".to_string()),
            ("_var", "trend_qfq".to_string()),
            ("r", "0.3506048543943414".to_string()),
        ],
    )
    .await?;
    let payload = jsonp_payload(&response)?;
    if let Some(first_date) = payload
        .get("data")
        .and_then(Value::as_array)
        .and_then(|rows| rows.first())
        .and_then(Value::as_array)
        .and_then(|row| row.first())
        .and_then(Value::as_str)
    {
        return Ok(first_date.replace('-', ""));
    }

    let mut end_date = String::new();
    let mut earliest = String::new();
    for _ in 0..30 {
        let response = get_text(
            "https://proxy.finance.qq.com/ifzqgtimg/appstock/app/newfqkline/get",
            &[
                ("_var", "kline_day".to_string()),
                ("param", format!("{symbol},day,,{end_date},640,")),
                ("r", "0.751892490072597".to_string()),
            ],
        )
        .await?;
        let payload = jsonp_payload(&response)?;
        let rows = payload
            .get("data")
            .and_then(|v| v.get(symbol))
            .and_then(|v| {
                v.get("day")
                    .or_else(|| v.get("qfqday"))
                    .or_else(|| v.get("hfqday"))
            })
            .and_then(Value::as_array)
            .ok_or_else(|| format!("Tencent has no history for {symbol}"))?;
        if rows.is_empty() {
            break;
        }
        let page_first = rows[0]
            .as_array()
            .and_then(|row| row.first())
            .and_then(Value::as_str)
            .ok_or_else(|| "invalid Tencent daily row date".to_string())?;
        if page_first == earliest {
            break;
        }
        earliest = page_first.to_string();
        if rows.len() < 640 {
            break;
        }
        end_date = earliest.clone();
    }
    if earliest.is_empty() {
        Err(format!("Tencent has no historical data for {symbol}"))
    } else {
        Ok(earliest.replace('-', ""))
    }
}

/// 东方财富指定市场指数日线数据。
pub async fn index_zh_daily_em(
    symbol: &str,
    start_date: &str,
    end_date: &str,
) -> Result<Rows, String> {
    validate_date_range(start_date, end_date, true)?;
    let (data, rows) = eastmoney_hist(symbol, "101", start_date, end_date, None).await?;
    if data["data"].is_null() {
        return Ok(Vec::new());
    }
    Ok(rows
        .into_iter()
        .filter(|r| r.len() >= 7 && day_in_range(&r[0], start_date, end_date))
        .map(|r| {
            json!({
                "date": r[0],
                "open": value_for(&r, 1),
                "close": value_for(&r, 2),
                "high": value_for(&r, 3),
                "low": value_for(&r, 4),
                "volume": value_for(&r, 5),
                "amount": value_for(&r, 6),
            })
        })
        .collect())
}

/// 新浪港股指数实时行情。
pub async fn index_hk_spot_sina() -> Result<Rows, String> {
    const CODES: &str = "hkCES100,hkCES120,hkCES280,hkCES300,hkCESA80,hkCESG10,hkCESHKM,hkCSCMC,hkCSHK100,hkCSHKDIV,hkCSHKLC,hkCSHKLRE,hkCSHKMCS,hkCSHKME,hkCSHKPE,hkCSHKSE,hkCSI300,hkCSRHK50,hkGEM,hkHKL,hkHSCCI,hkHSCEI,hkHSI,hkHSMBI,hkHSMOGI,hkHSMPI,hkHSTECH,hkSSE180,hkSSE180GV,hkSSE380,hkSSE50,hkSSECEQT,hkSSECOMP,hkSSEDIV,hkSSEITOP,hkSSEMCAP,hkSSEMEGA,hkVHSI";
    let text = get_text(
        "https://hq.sinajs.cn/rn=mtf2t",
        &[("list", CODES.to_string())],
    )
    .await?;
    let mut output = Vec::new();
    for line in text.lines() {
        let Some(payload) = line
            .split_once('"')
            .and_then(|(_, tail)| tail.split_once('"').map(|x| x.0))
        else {
            continue;
        };
        let values: Vec<&str> = payload.split(',').collect();
        if values.len() < 9 {
            continue;
        }
        output.push(json!({
            "代码": values[0],
            "名称": values[1],
            "最新价": number(&json!(values[6])),
            "涨跌额": number(&json!(values[7])),
            "涨跌幅": number(&json!(values[8])),
            "昨收": number(&json!(values[3])),
            "今开": number(&json!(values[2])),
            "最高": number(&json!(values[4])),
            "最低": number(&json!(values[5])),
        }));
    }
    Ok(output)
}

/// 新浪港股指数历史数据使用 AkShare 的混淆 JavaScript 数据协议。
pub async fn index_hk_daily_sina(_symbol: &str) -> Result<Rows, String> {
    sina_history_unavailable("index_hk_daily_sina")
}

/// 东方财富港股指数实时行情。
pub async fn index_hk_spot_em() -> Result<Rows, String> {
    let rows = eastmoney_list(
        "m:124,m:125,m:305",
        "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f12,f13,f14,f15,f16,f17,f18",
        100,
    )
    .await?;
    Ok(rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            json!({
                "序号": i + 1,
                "内部编号": field(row, "f13"),
                "代码": field(row, "f12"),
                "名称": field(row, "f14"),
                "最新价": number(field(row, "f2")),
                "涨跌额": number(field(row, "f4")),
                "涨跌幅": number(field(row, "f3")),
                "今开": number(field(row, "f17")),
                "最高": number(field(row, "f15")),
                "最低": number(field(row, "f16")),
                "昨收": number(field(row, "f18")),
                "成交量": number(field(row, "f5")),
                "成交额": number(field(row, "f6")),
            })
        })
        .collect())
}

/// 东方财富港股指数日线数据。
pub async fn index_hk_daily_em(symbol: &str) -> Result<Rows, String> {
    let market = if symbol == "HSAHP" {
        "100".to_string()
    } else {
        let rows = index_hk_spot_em().await?;
        rows.iter()
            .find(|row| field(row, "代码").as_str() == Some(symbol))
            .and_then(|row| as_string(field(row, "内部编号")))
            .ok_or_else(|| format!("unknown Hong Kong index symbol: {symbol}"))?
    };
    let secid = format!("{market}.{symbol}");
    let query = [
        ("secid", secid),
        ("klt", "101".into()),
        ("fqt", "1".into()),
        ("lmt", "10000".into()),
        ("end", "20500000".into()),
        ("iscca", "1".into()),
        ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8".into()),
        (
            "fields2",
            "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61,f62,f63,f64".into(),
        ),
        ("ut", "f057cbcbce2a86e2866ab8877db1d059".into()),
        ("forcect", "1".into()),
    ];
    let data = get_json(EM_KLINE, &query).await?;
    Ok(em_rows_from_kline(&data)?
        .into_iter()
        .filter(|r| r.len() >= 5)
        .map(|r| {
            json!({
                "date": r[0],
                "open": value_for(&r, 1),
                "high": value_for(&r, 3),
                "low": value_for(&r, 4),
                "latest": value_for(&r, 2),
            })
        })
        .collect())
}

/// 新浪美股指数历史行情使用 AkShare 的混淆 JavaScript 数据协议。
pub async fn index_us_daily_sina(_symbol: &str) -> Result<Rows, String> {
    sina_history_unavailable("index_us_daily_sina")
}

/// 东方财富指数代码与市场编号对照表。
pub async fn index_code_id_map_em() -> Result<Rows, String> {
    let rows = eastmoney_list(
        "b:MK0010,m:1+t:1,m:0 t:5,m:1+s:3,m:0+t:5,m:2",
        "f3,f12,f13",
        100,
    )
    .await?;
    Ok(rows
        .iter()
        .map(|row| {
            json!({
                "代码": field(row, "f12"),
                "市场代码": field(row, "f13"),
            })
        })
        .collect())
}

/// 东方财富中国指数历史行情。
pub async fn index_zh_hist_em(
    symbol: &str,
    period: &str,
    start_date: &str,
    end_date: &str,
) -> Result<Rows, String> {
    let interval = match period {
        "daily" => "101",
        "weekly" => "102",
        "monthly" => "103",
        _ => return Err("period must be daily, weekly, or monthly".into()),
    };
    validate_date_range(start_date, end_date, true)?;
    let mapping = get_index_code_market_map().await?;
    let (data, rows) =
        eastmoney_hist(symbol, interval, start_date, end_date, Some(&mapping)).await?;
    if data["data"].is_null() {
        return Ok(Vec::new());
    }
    Ok(parse_daily_kline(rows, start_date, end_date))
}

/// 东方财富中国指数分钟/分时行情。
pub async fn index_zh_hist_min_em(
    symbol: &str,
    period: &str,
    start_date: &str,
    end_date: &str,
) -> Result<Rows, String> {
    valid_period(period, &["1", "5", "15", "30", "60"])?;
    validate_date_range(start_date, end_date, false)?;
    let mapping = get_index_code_market_map().await?;
    let candidates = code_candidates(symbol, "1", Some(&mapping));
    if period == "1" {
        let mut last_error = String::new();
        for secid in candidates {
            let query = [
                (
                    "fields1",
                    "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f11,f12,f13".into(),
                ),
                ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58".into()),
                ("iscr", "0".into()),
                ("ndays", "5".into()),
                ("secid", secid),
            ];
            let data = get_json(
                "https://push2his.eastmoney.com/api/qt/stock/trends2/get",
                &query,
            )
            .await?;
            if let Some(rows) = data
                .get("data")
                .and_then(|v| v.get("trends"))
                .and_then(Value::as_array)
            {
                return Ok(rows
                    .iter()
                    .filter_map(Value::as_str)
                    .filter_map(|line| {
                        let parts: Vec<&str> = line.split(',').collect();
                        if parts.len() < 8 || !datetime_in_range(parts[0], start_date, end_date) {
                            return None;
                        }
                        Some(json!({
                            "时间": parts[0],
                            "开盘": number(&json!(parts[1])),
                            "收盘": number(&json!(parts[2])),
                            "最高": number(&json!(parts[3])),
                            "最低": number(&json!(parts[4])),
                            "成交量": number(&json!(parts[5])),
                            "成交额": number(&json!(parts[6])),
                            "均价": number(&json!(parts[7])),
                        }))
                    })
                    .collect());
            }
            last_error = format!("no intraday data for {symbol}");
        }
        return Err(last_error);
    }
    let mut last_error = String::new();
    for secid in candidates {
        let query = kline_query(&secid, period, "0", "20500000", "1");
        let data = get_json(EM_KLINE, &query).await?;
        if data.get("data").is_some_and(|v| !v.is_null()) {
            let rows = em_rows_from_kline(&data)?;
            return Ok(rows
                .into_iter()
                .filter(|r| r.len() >= 11 && datetime_in_range(&r[0], start_date, end_date))
                .map(|r| {
                    json!({
                        "时间": r[0],
                        "开盘": value_for(&r, 1),
                        "收盘": value_for(&r, 2),
                        "最高": value_for(&r, 3),
                        "最低": value_for(&r, 4),
                        "成交量": value_for(&r, 5),
                        "成交额": value_for(&r, 6),
                        "振幅": value_for(&r, 7),
                        "涨跌幅": value_for(&r, 8),
                        "涨跌额": value_for(&r, 9),
                        "换手率": value_for(&r, 10),
                    })
                })
                .collect());
        }
        last_error = format!("no intraday data for {symbol}");
    }
    Err(last_error)
}

/// 东方财富全球指数实时行情。
pub async fn index_global_spot_em() -> Result<Rows, String> {
    let query = [
        ("np", "2".into()),
        ("fltt", "1".into()),
        ("invt", "2".into()),
        ("fs", "i:1.000001,i:0.399001,i:0.399005,i:0.399006,i:1.000300,i:100.HSI,i:100.HSCEI,i:124.HSCCI,i:100.TWII,i:100.N225,i:100.KOSPI200,i:100.KS11,i:100.STI,i:100.SENSEX,i:100.KLSE,i:100.SET,i:100.PSI,i:100.KSE100,i:100.VNINDEX,i:100.JKSE,i:100.CSEALL,i:100.SX5E,i:100.FTSE,i:100.MCX,i:100.AXX,i:100.FCHI,i:100.GDAXI,i:100.RTS,i:100.IBEX,i:100.PSI20,i:100.OMXC20,i:100.BFX,i:100.AEX,i:100.WIG,i:100.OMXSPI,i:100.SSMI,i:100.HEX,i:100.OSEBX,i:100.ATX,i:100.MIB,i:100.ASE,i:100.ICEXI,i:100.PX,i:100.ISEQ,i:100.DJIA,i:100.SPX,i:100.NDX,i:100.TSX,i:100.BVSP,i:100.MXX,i:100.AS51,i:100.AORD,i:100.NZ50,i:100.UDI,i:100.BDI,i:100.CRB".into()),
        ("fields", "f12,f13,f14,f292,f1,f2,f4,f3,f152,f17,f18,f15,f16,f7,f124".into()),
        ("fid", "f3".into()),
        ("pn", "1".into()),
        ("pz", "200".into()),
        ("po", "1".into()),
        ("dect", "1".into()),
        ("wbp2u", "|0|0|0|web".into()),
    ];
    let data = get_json("https://push2.eastmoney.com/api/qt/clist/get", &query).await?;
    let rows = data
        .get("data")
        .and_then(|v| v.get("diff"))
        .map(as_rows)
        .unwrap_or_default();
    Ok(rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let timestamp = field(row, "f124")
                .as_i64()
                .and_then(|seconds| chrono::DateTime::from_timestamp(seconds, 0))
                .map(|dt| {
                    dt.with_timezone(&chrono_tz::Asia::Shanghai)
                        .format("%Y-%m-%d %H:%M:%S")
                        .to_string()
                })
                .unwrap_or_default();
            json!({
                "序号": i + 1,
                "代码": field(row, "f12"),
                "名称": field(row, "f14"),
                "最新价": scaled_number(number(field(row, "f2")), 0.01),
                "涨跌额": scaled_number(number(field(row, "f4")), 0.01),
                "涨跌幅": scaled_number(number(field(row, "f3")), 0.01),
                "开盘价": scaled_number(number(field(row, "f17")), 0.01),
                "最高价": scaled_number(number(field(row, "f15")), 0.01),
                "最低价": scaled_number(number(field(row, "f16")), 0.01),
                "昨收价": scaled_number(number(field(row, "f18")), 0.01),
                "振幅": scaled_number(number(field(row, "f7")), 0.01),
                "最新行情时间": timestamp,
            })
        })
        .collect())
}

fn global_em_symbol(symbol: &str) -> Option<(&'static str, &'static str)> {
    Some(match symbol {
        "波罗的海BDI指数" => ("100", "BDI"),
        "葡萄牙PSI20" => ("100", "PSI20"),
        "菲律宾马尼拉" => ("100", "PSI"),
        "泰国SET" => ("100", "SET"),
        "俄罗斯RTS" => ("100", "RTS"),
        "巴基斯坦卡拉奇" => ("100", "KSE100"),
        "越南胡志明" => ("100", "VNINDEX"),
        "红筹指数" => ("124", "HSCCI"),
        "印尼雅加达综合" => ("100", "JKSE"),
        "希腊雅典ASE" => ("100", "ASE"),
        "墨西哥BOLSA" => ("100", "MXX"),
        "挪威OSEBX" => ("100", "OSEBX"),
        "巴西BOVESPA" => ("100", "BVSP"),
        "波兰WIG" => ("100", "WIG"),
        "印度孟买SENSEX" => ("100", "SENSEX"),
        "布拉格指数" => ("100", "PX"),
        "荷兰AEX" => ("100", "AEX"),
        "冰岛ICEX" => ("100", "ICEXI"),
        "斯里兰卡科伦坡" => ("100", "CSEALL"),
        "富时新加坡海峡时报" => ("100", "STI"),
        "富时意大利MIB" => ("100", "MIB"),
        "路透CRB商品指数" => ("100", "CRB"),
        "比利时BFX" => ("100", "BFX"),
        "富时AIM全股" => ("100", "AXX"),
        "新西兰50" => ("100", "NZ50"),
        "上证指数" => ("1", "000001"),
        "国企指数" => ("100", "HSCEI"),
        "沪深300" => ("1", "000300"),
        "英国富时100" => ("100", "FTSE"),
        "中小100" => ("0", "399005"),
        "瑞士SMI" => ("100", "SSMI"),
        "西班牙IBEX35" => ("100", "IBEX"),
        "瑞典OMXSPI" => ("100", "OMXSPI"),
        "爱尔兰综合" => ("100", "ISEQ"),
        "韩国KOSPI" => ("100", "KS11"),
        "深证成指" => ("0", "399001"),
        "韩国KOSPI200" => ("100", "KOSPI200"),
        "芬兰赫尔辛基" => ("100", "HEX"),
        "恒生指数" => ("100", "HSI"),
        "欧洲斯托克50" => ("100", "SX5E"),
        "美元指数" => ("100", "UDI"),
        "法国CAC40" => ("100", "FCHI"),
        "台湾加权" => ("100", "TWII"),
        "英国富时250" => ("100", "MCX"),
        "富时马来西亚KLCI" => ("100", "KLSE"),
        "OMX哥本哈根20" => ("100", "OMXC20"),
        "道琼斯" => ("100", "DJIA"),
        "奥地利ATX" => ("100", "ATX"),
        "加拿大S&P/TSX" => ("100", "TSX"),
        "德国DAX30" => ("100", "GDAXI"),
        "创业板指" => ("0", "399006"),
        "澳大利亚普通股" => ("100", "AORD"),
        "标普500" => ("100", "SPX"),
        "澳大利亚标普200" => ("100", "AS51"),
        "日经225" => ("100", "N225"),
        "纳斯达克" => ("100", "NDX"),
        _ => return None,
    })
}

/// 东方财富全球指数历史行情。
pub async fn index_global_hist_em(symbol: &str) -> Result<Rows, String> {
    let (market, code) = global_em_symbol(symbol)
        .ok_or_else(|| format!("unsupported global index name: {symbol}"))?;
    let query = [
        ("secid", format!("{market}.{code}")),
        ("klt", "101".into()),
        ("fqt", "1".into()),
        ("lmt", "50000".into()),
        ("end", "20500000".into()),
        ("iscca", "1".into()),
        ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8".into()),
        (
            "fields2",
            "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61,f62,f63,f64".into(),
        ),
        ("ut", "f057cbcbce2a86e2866ab8877db1d059".into()),
        ("forcect", "1".into()),
    ];
    let data = get_json(EM_KLINE, &query).await?;
    let rows = em_rows_from_kline(&data)?;
    let returned_code = field(&data["data"], "code").clone();
    let returned_name = field(&data["data"], "name").clone();
    Ok(rows
        .into_iter()
        .filter(|r| r.len() >= 8)
        .map(|r| {
            json!({
                "日期": r[0],
                "代码": returned_code.clone(),
                "名称": returned_name.clone(),
                "今开": value_for(&r, 1),
                "最新价": value_for(&r, 2),
                "最高": value_for(&r, 3),
                "最低": value_for(&r, 4),
                "振幅": value_for(&r, 7),
            })
        })
        .collect())
}

/// 新浪全球指数名称/代码映射。
pub async fn index_global_name_table() -> Result<Rows, String> {
    let pairs = [
        ("英国富时100指数", "UKX"),
        ("德国DAX 30种股价指数", "DAX"),
        ("俄罗斯MICEX指数", "INDEXCF"),
        ("法CAC40指数", "CAC"),
        ("瑞士股票指数", "SWI20"),
        ("富时意大利MIB指数", "FTSEMIB"),
        ("荷兰AEX综合指数", "AEX"),
        ("西班牙IBEX指数", "IBEX"),
        ("欧洲Stoxx50指数", "SX5E"),
        ("加拿大S&P/TSX综合指数", "GSPTSE"),
        ("墨西哥BOLSA指数", "MXX"),
        ("巴西BOVESPA股票指数", "IBOV"),
        ("中国台湾加权指数", "TWJQ"),
        ("日经225指数", "NKY"),
        ("首尔综合指数", "KOSPI"),
        ("印度尼西亚雅加达综合指数", "JCI"),
        ("印度孟买SENSEX指数", "SENSEX"),
        ("澳大利亚标准普尔200指数", "AS51"),
        ("新西兰NZSE 50指数", "NZ250"),
        ("埃及CASE 30指数", "CASE"),
    ];
    Ok(pairs
        .iter()
        .map(|(name, code)| json!({"指数名称": name, "代码": code}))
        .collect())
}

/// 新浪全球指数日线数据。
pub async fn index_global_hist_sina(symbol: &str) -> Result<Rows, String> {
    let code = match symbol {
        "英国富时100指数" => "UKX",
        "德国DAX 30种股价指数" => "DAX",
        "俄罗斯MICEX指数" => "INDEXCF",
        "法CAC40指数" => "CAC",
        "瑞士股票指数" => "SWI20",
        "富时意大利MIB指数" => "FTSEMIB",
        "荷兰AEX综合指数" => "AEX",
        "西班牙IBEX指数" => "IBEX",
        "欧洲Stoxx50指数" => "SX5E",
        "加拿大S&P/TSX综合指数" => "GSPTSE",
        "墨西哥BOLSA指数" => "MXX",
        "巴西BOVESPA股票指数" => "IBOV",
        "中国台湾加权指数" => "TWJQ",
        "日经225指数" => "NKY",
        "首尔综合指数" => "KOSPI",
        "印度尼西亚雅加达综合指数" => "JCI",
        "印度孟买SENSEX指数" => "SENSEX",
        "澳大利亚标准普尔200指数" => "AS51",
        "新西兰NZSE 50指数" => "NZ250",
        "埃及CASE 30指数" => "CASE",
        _ => {
            return Err(format!(
                "unsupported index_global_hist_sina symbol: {symbol}"
            ))
        }
    };
    let data = get_json(
        "https://gi.finance.sina.com.cn/hq/daily",
        &[("symbol", code.to_string()), ("num", "10000".to_string())],
    )
    .await?;
    let rows = data
        .get("result")
        .and_then(|v| v.get("data"))
        .map(as_rows)
        .unwrap_or_default();
    Ok(rows
        .iter()
        .map(|row| {
            json!({
                "date": field(row, "d"),
                "open": number(field(row, "o")),
                "high": number(field(row, "h")),
                "low": number(field(row, "l")),
                "close": number(field(row, "c")),
                "volume": number(field(row, "v")),
            })
        })
        .collect())
}

fn jsonp_payload(text: &str) -> Result<Value, String> {
    let payload = text
        .find("={")
        .map(|i| &text[i + 1..])
        .or_else(|| {
            text.find('(')
                .map(|i| &text[i + 1..text.rfind(')').unwrap_or(text.len())])
        })
        .unwrap_or(text)
        .trim_end_matches(';');
    serde_json::from_str(payload).map_err(|e| format!("invalid JSONP payload: {e}"))
}

fn validate_date_range(start: &str, end: &str, compact: bool) -> Result<(), String> {
    let valid = |d: &str| {
        d.is_empty()
            || (if compact {
                d.len() == 8 && d.chars().all(|c| c.is_ascii_digit())
            } else {
                chrono::NaiveDateTime::parse_from_str(d, "%Y-%m-%d %H:%M:%S").is_ok()
            })
    };
    if !valid(start) || !valid(end) {
        return Err(if compact {
            "dates must use YYYYMMDD".into()
        } else {
            "dates must use YYYY-MM-DD HH:MM:SS".into()
        });
    }
    if !start.is_empty() && !end.is_empty() && start > end {
        return Err("start_date must not be after end_date".into());
    }
    Ok(())
}

fn datetime_in_range(value: &str, start: &str, end: &str) -> bool {
    fn normalize(input: &str) -> Option<chrono::NaiveDateTime> {
        chrono::NaiveDateTime::parse_from_str(input, "%Y-%m-%d %H:%M:%S")
            .or_else(|_| chrono::NaiveDateTime::parse_from_str(input, "%Y-%m-%d %H:%M"))
            .or_else(|_| {
                chrono::NaiveDate::parse_from_str(input, "%Y-%m-%d")
                    .map(|date| date.and_hms_opt(0, 0, 0).unwrap())
            })
            .ok()
    }
    let value = normalize(value);
    let start = if start.is_empty() {
        None
    } else {
        normalize(start)
    };
    let end = if end.is_empty() { None } else { normalize(end) };
    value.is_some_and(|value| {
        start.is_none_or(|start| value >= start) && end.is_none_or(|end| value <= end)
    })
}

/// Dispatches the requested public AkShare index service.
pub async fn dispatch(function: &str, query: IndexQuery) -> Option<Result<Vec<Value>, String>> {
    let symbol = query.symbol.as_deref();
    Some(match function {
        "index_zh_spot_sina" => index_zh_spot_sina().await,
        "index_zh_spot_em" => index_zh_spot_em(symbol.unwrap_or("上证系列指数")).await,
        "index_zh_daily_sina" => index_zh_daily_sina(symbol.unwrap_or("sh000922")).await,
        "index_zh_daily_tx" => {
            index_zh_daily_tx(
                symbol.unwrap_or("sz980017"),
                query.start_date.as_deref().unwrap_or(""),
                query.end_date.as_deref().unwrap_or(""),
            )
            .await
        }
        "index_zh_daily_em" => {
            index_zh_daily_em(
                symbol.unwrap_or("csi931151"),
                query.start_date.as_deref().unwrap_or("19900101"),
                query.end_date.as_deref().unwrap_or("20500101"),
            )
            .await
        }
        "index_hk_spot_sina" => index_hk_spot_sina().await,
        "index_hk_daily_sina" => index_hk_daily_sina(symbol.unwrap_or("CES100")).await,
        "index_hk_spot_em" => index_hk_spot_em().await,
        "index_hk_daily_em" => index_hk_daily_em(symbol.unwrap_or("HSTECF2L")).await,
        "index_us_daily_sina" => index_us_daily_sina(symbol.unwrap_or(".INX")).await,
        "index_code_id_map_em" => index_code_id_map_em().await,
        "index_zh_hist_em" => {
            index_zh_hist_em(
                symbol.unwrap_or("000859"),
                query.period.as_deref().unwrap_or("daily"),
                query.start_date.as_deref().unwrap_or("19700101"),
                query.end_date.as_deref().unwrap_or("22220101"),
            )
            .await
        }
        "index_zh_hist_min_em" => {
            index_zh_hist_min_em(
                symbol.unwrap_or("399006"),
                query.period.as_deref().unwrap_or("1"),
                query.start_date.as_deref().unwrap_or("1979-09-01 09:32:00"),
                query.end_date.as_deref().unwrap_or("2222-01-01 09:32:00"),
            )
            .await
        }
        "index_global_spot_em" => index_global_spot_em().await,
        "index_global_hist_em" => index_global_hist_em(symbol.unwrap_or("美元指数")).await,
        "index_global_name_table" => index_global_name_table().await,
        "index_global_hist_sina" => index_global_hist_sina(symbol.unwrap_or("OMX")).await,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_parser_strips_thousands_and_null_markers() {
        assert_eq!(number(&json!("1,234.50")), json!(1234.5));
        assert_eq!(number(&json!("--")), Value::Null);
        assert_eq!(number(&json!("not numeric")), Value::Null);
    }

    #[test]
    fn eastmoney_kline_parser_requires_expected_container() {
        let parsed = em_rows_from_kline(&json!({"data":{"klines":["2025-01-02,1,2"]}})).unwrap();
        assert_eq!(parsed[0], vec!["2025-01-02", "1", "2"]);
        assert!(em_rows_from_kline(&json!({"data":null})).is_err());
    }

    #[test]
    fn validates_periods_and_compact_date_ranges() {
        assert!(valid_period("15", &["1", "5", "15"]).is_ok());
        assert!(valid_period("2", &["1", "5", "15"]).is_err());
        assert!(validate_date_range("20240101", "20241231", true).is_ok());
        assert!(validate_date_range("20241231", "20240101", true).is_err());
        assert!(validate_date_range("2024-01-01 09:30:00", "", false).is_ok());
        assert!(validate_date_range("2024-01-01", "", false).is_err());
        assert!(datetime_in_range(
            "2024-01-01 09:32",
            "2024-01-01 09:32:00",
            "2024-01-01 09:33:00"
        ));
        assert!(!datetime_in_range(
            "2024-01-01 09:34",
            "2024-01-01 09:32:00",
            "2024-01-01 09:33:00"
        ));
    }

    #[test]
    fn market_map_and_security_prefixes_are_parsed() {
        let rows = vec![json!({"f12":"000300","f13":"1"})];
        let map = index_code_market_map(&rows);
        assert_eq!(code_candidates("000300", "1", Some(&map)), vec!["1.000300"]);
        assert_eq!(code_candidates("sz399001", "1", None), vec!["0.399001"]);
        assert_eq!(global_em_symbol("美元指数"), Some(("100", "UDI")));
        assert_eq!(global_em_symbol("unsupported"), None);
    }

    #[test]
    fn parses_only_daily_rows_inside_requested_window() {
        let rows = vec![
            vec![
                "2024-01-01".into(),
                "1".into(),
                "2".into(),
                "3".into(),
                "0".into(),
                "10".into(),
                "20".into(),
            ],
            vec![
                "2024-02-01".into(),
                "4".into(),
                "5".into(),
                "6".into(),
                "3".into(),
                "30".into(),
                "40".into(),
            ],
        ];
        let parsed = parse_daily_kline(rows, "20240115", "20241231");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0]["开盘"], json!(4.0));
    }
}
