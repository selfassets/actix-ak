//! AkShare utility helpers mirrored in Rust.
#![allow(dead_code)]

use chrono::{Datelike, NaiveDate};
use regex::Regex;
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, RwLock};
use std::time::Duration;

const DEFAULT_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/114.0.0.0 Safari/537.36";
const DCE_BLOCKED_MESSAGE: &str =
    "大连商品交易所网站（dce.com.cn）对程序访问启用了反爬虫验证，请求被拒绝（HTTP 412）";
const PUSH2_BAN_MESSAGE: &str =
    "东方财富 push2 行情服务器断开了连接，当前 IP 被临时限流，请稍后再试";

#[derive(Debug, Clone)]
pub struct AkshareConfigState {
    pub proxies: Option<HashMap<String, String>>,
    pub timeout: Option<(u64, u64)>,
}

impl Default for AkshareConfigState {
    fn default() -> Self {
        Self {
            proxies: None,
            timeout: Some((10, 60)),
        }
    }
}

static CONFIG: std::sync::OnceLock<Arc<RwLock<AkshareConfigState>>> = std::sync::OnceLock::new();

fn config() -> &'static Arc<RwLock<AkshareConfigState>> {
    CONFIG.get_or_init(|| Arc::new(RwLock::new(AkshareConfigState::default())))
}

pub fn set_proxies(proxies: Option<HashMap<String, String>>) {
    config().write().expect("AkShare config lock").proxies = proxies;
}

pub fn get_proxies() -> Option<HashMap<String, String>> {
    config()
        .read()
        .expect("AkShare config lock")
        .proxies
        .clone()
}

pub fn set_timeout(timeout: Option<(u64, u64)>) {
    config().write().expect("AkShare config lock").timeout = timeout;
}

pub fn get_timeout() -> Option<(u64, u64)> {
    config().read().expect("AkShare config lock").timeout
}

pub fn to_int(value: &str, name: &str) -> Result<i64, String> {
    let text = value.trim();
    if text.is_empty() {
        return Err(format!("参数 {name} 应为整数，收到 {value:?}"));
    }
    let number: f64 = text
        .parse()
        .map_err(|_| format!("参数 {name} 应为整数，收到 {value:?}"))?;
    if !number.is_finite() || number.fract() != 0.0 {
        return Err(format!("参数 {name} 应为整数，收到 {value:?}"));
    }
    if number < i64::MIN as f64 || number > i64::MAX as f64 {
        return Err(format!("参数 {name} 应为整数，收到 {value:?}"));
    }
    Ok(number as i64)
}

pub fn to_bool(value: &str, name: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "y" | "on" => Ok(true),
        "false" | "0" | "no" | "n" | "off" => Ok(false),
        _ => Err(format!("参数 {name} 应为 true 或 false，收到 {value:?}")),
    }
}

pub fn reject_old_symbol_usage(
    symbol: &str,
    choices: &[&str],
    name: &str,
    example: &str,
) -> Result<(), String> {
    if choices.contains(&symbol) {
        Err(format!(
            "{name} 的参数自 1.20.52 起调整：symbol 为代码，{symbol} 这类取值改用 indicator 传入，如 {example}"
        ))
    } else {
        Ok(())
    }
}

fn quote_js_strings(text: &str) -> String {
    let quote = Regex::new(r#"(?s)'(?:[^'\\]|\\.)*'"#).expect("valid regex");
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for m in quote.find_iter(text) {
        out.push_str(&text[last..m.start()]);
        let inner = &m.as_str()[1..m.as_str().len() - 1];
        let escaped = inner.replace('\\', "\\\\").replace('"', "\\\"");
        out.push('"');
        out.push_str(&escaped);
        out.push('"');
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

fn key_bare_words(text: &str) -> String {
    let key = Regex::new(r#"(?m)(^|[{,]\s*)([A-Za-z_$][\w$]*)(\s*:)"#).expect("valid regex");
    key.replace_all(text, |caps: &regex::Captures| {
        format!("{}\"{}\"{}", &caps[1], &caps[2], &caps[3])
    })
    .into_owned()
}

fn normalize_js_literal(text: &str) -> String {
    let mut converted = quote_js_strings(text);
    converted = key_bare_words(&converted);
    let comment = Regex::new(r#"(?s)//[^\n]*|/\*.*?\*/"#).expect("valid regex");
    converted = comment.replace_all(&converted, "").into_owned();
    let trailing = Regex::new(r#",\s*([}\]])"#).expect("valid regex");
    converted = trailing.replace_all(&converted, "$1").into_owned();
    let leading_hole = Regex::new(r#"\[\s*,\s*"#).expect("valid regex");
    converted = leading_hole.replace_all(&converted, "[null,").into_owned();
    let middle_hole = Regex::new(r#",\s*,\s*"#).expect("valid regex");
    converted = middle_hole.replace_all(&converted, ",null,").into_owned();
    converted = converted.replace("undefined", "null");
    let hex = Regex::new(r"(?i)[+-]?0x[0-9a-f]+").expect("valid regex");
    let mut result = String::with_capacity(converted.len());
    let mut last = 0;
    for m in hex.find_iter(&converted) {
        let bytes = converted.as_bytes();
        let prev_ok = m.start() == 0
            || (!bytes[m.start() - 1].is_ascii_alphanumeric()
                && bytes[m.start() - 1] != b'.'
                && bytes[m.start() - 1] != b'$');
        let next_ok = m.end() == converted.len()
            || (!bytes[m.end()].is_ascii_alphanumeric() && bytes[m.end()] != b'$');
        result.push_str(&converted[last..m.start()]);
        if prev_ok && next_ok {
            let token = m.as_str();
            let negative = token.starts_with('-');
            let digits = token
                .trim_start_matches('+')
                .trim_start_matches('-')
                .get(2..)
                .unwrap_or("");
            let number = i128::from_str_radix(digits, 16).unwrap_or(0);
            result.push_str(&(if negative { -number } else { number }).to_string());
        } else {
            result.push_str(m.as_str());
        }
        last = m.end();
    }
    result.push_str(&converted[last..]);
    result
}

pub fn jsonish_loads(text: &str) -> Result<Value, String> {
    if let Ok(value) = serde_json::from_str(text) {
        return Ok(value);
    }
    let mut trimmed = text.trim();
    if trimmed.starts_with('(') && trimmed.ends_with(')') {
        trimmed = &trimmed[1..trimmed.len() - 1];
    }
    let converted = normalize_js_literal(trimmed);
    serde_json::from_str(&converted).map_err(|error| {
        let position = error.column().saturating_sub(1);
        let start = position.saturating_sub(40);
        let end = (position + 40).min(converted.len());
        format!(
            "无法解析上游返回的数据：{error}；附近内容：{:?}",
            &converted[start..end]
        )
    })
}

pub fn check_kline_period(period: &str, adjust: &str) -> Result<(), String> {
    if !["daily", "weekly", "monthly"].contains(&period) {
        return Err(format!(
            "period 不能是 {period}，可选值：daily、weekly、monthly"
        ));
    }
    if period != "daily" && adjust.ends_with("-factor") {
        return Err(format!(
            "adjust=\"{adjust}\" 返回的是复权因子，只能与 period=\"daily\" 一起使用"
        ));
    }
    Ok(())
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.parse::<f64>().ok(),
        _ => None,
    }
}

pub fn resample_kline(
    rows: &[Value],
    period: &str,
    start_date: &str,
    end_date: &str,
) -> Result<Vec<Value>, String> {
    check_kline_period(period, "")?;
    if period == "daily" {
        return Ok(rows.to_vec());
    }

    let frequency = match period {
        "weekly" => "week",
        "monthly" => "month",
        _ => "day",
    };
    let mut sorted = rows.to_vec();
    sorted.sort_by_key(|row| {
        row.get("date")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    });

    let mut groups: HashMap<String, Vec<Value>> = HashMap::new();
    let mut order = Vec::new();
    for row in sorted {
        let date = row
            .get("date")
            .and_then(Value::as_str)
            .ok_or_else(|| "K线数据缺少 date 字段".to_string())?;
        let parsed = NaiveDate::parse_from_str(date, "%Y-%m-%d")
            .map_err(|_| "K线日期格式无效".to_string())?;
        let key = if frequency == "week" {
            parsed
                .checked_sub_signed(chrono::Duration::days(
                    parsed.weekday().num_days_from_monday() as i64,
                ))
                .unwrap_or(parsed)
                .format("%Y-%m-%d")
                .to_string()
        } else {
            format!("{:04}-{:02}-01", parsed.year(), parsed.month())
        };
        if !groups.contains_key(&key) {
            order.push(key.clone());
        }
        groups.entry(key).or_default().push(row);
    }

    let mut result = Vec::new();
    for key in order {
        let group = groups.remove(&key).unwrap_or_default();
        let first = &group[0];
        let last = &group[group.len() - 1];
        let last_date = last
            .get("date")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if (!start_date.is_empty() && last_date.as_str() < start_date)
            || (!end_date.is_empty() && last_date.as_str() > end_date)
        {
            continue;
        }

        let mut row = Map::new();
        for (column, value) in first
            .as_object()
            .into_iter()
            .flat_map(|object| object.iter())
        {
            let selected = match column.as_str() {
                "open" | "prevclose" => value.clone(),
                "high" => group
                    .iter()
                    .filter_map(|item| number(item.get(column).unwrap_or(&Value::Null)))
                    .fold(None::<f64>, |best, value| {
                        Some(best.map_or(value, |best| best.max(value)))
                    })
                    .map_or(Value::Null, |value| Value::from(value)),
                "low" => group
                    .iter()
                    .filter_map(|item| number(item.get(column).unwrap_or(&Value::Null)))
                    .fold(None::<f64>, |best, value| {
                        Some(best.map_or(value, |best| best.min(value)))
                    })
                    .map_or(Value::Null, |value| Value::from(value)),
                "volume" | "amount" | "turnover" => {
                    let sum: f64 = group
                        .iter()
                        .filter_map(|item| number(item.get(column).unwrap_or(&Value::Null)))
                        .sum();
                    if sum == 0.0
                        && group
                            .iter()
                            .all(|item| item.get(column).unwrap_or(&Value::Null).is_null())
                    {
                        Value::Null
                    } else {
                        Value::from(sum)
                    }
                }
                "date" => Value::String(last_date.clone()),
                _ => last.get(column).cloned().unwrap_or(Value::Null),
            };
            row.insert(column.clone(), selected);
        }
        result.push(Value::Object(row));
    }
    Ok(result)
}

fn apply_timeout(mut builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    if let Some((connect, read)) = get_timeout() {
        builder = builder
            .connect_timeout(Duration::from_secs(connect))
            .timeout(Duration::from_secs(read));
    }
    builder
}

pub fn build_client() -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder()
        .user_agent(DEFAULT_USER_AGENT)
        .cookie_store(true);
    if let Some(proxies) = get_proxies() {
        for (scheme, url) in proxies {
            let proxy =
                reqwest::Proxy::all(&url).map_err(|error| format!("代理配置无效: {error}"))?;
            builder = match scheme.as_str() {
                "http" => builder.proxy(proxy),
                "https" => builder.proxy(proxy),
                "all" => builder.proxy(proxy),
                _ => builder,
            };
        }
    }
    apply_timeout(builder)
        .build()
        .map_err(|error| format!("构建 HTTP 客户端失败: {error}"))
}

pub fn check_response(url: &str, status: reqwest::StatusCode) -> Result<(), String> {
    if let Ok(url) = reqwest::Url::parse(url) {
        let host = url.host_str().unwrap_or("");
        if status.as_u16() == 412 && (host == "dce.com.cn" || host.ends_with(".dce.com.cn")) {
            return Err(DCE_BLOCKED_MESSAGE.to_string());
        }
    }
    Ok(())
}

pub async fn request_with_retry(
    method: reqwest::Method,
    url: &str,
    params: Option<&[(&str, &str)]>,
    max_retries: usize,
    base_delay: Duration,
) -> Result<reqwest::Response, String> {
    let max_retries = max_retries.max(1);
    let mut last_error = None;
    for attempt in 0..max_retries {
        let client = build_client()?;
        let mut request = client.request(method.clone(), url);
        if let Some(params) = params {
            request = request.query(params);
        }
        match request.send().await {
            Ok(response) => {
                check_response(url, response.status())?;
                let retry_status =
                    matches!(response.status().as_u16(), 429 | 500 | 502 | 503 | 504);
                if !retry_status || attempt + 1 == max_retries {
                    return Ok(response);
                }
            }
            Err(error) => {
                let push2 = reqwest::Url::parse(url)
                    .ok()
                    .and_then(|url| url.host_str().map(str::to_string))
                    .map(|host| {
                        host.starts_with("push2.")
                            || host.starts_with("push2his.")
                            || host.starts_with("push2ex.")
                            || host.starts_with("push2delay.")
                            || host.contains(".push2.")
                    })
                    .unwrap_or(false);
                if push2 && error.is_connect() {
                    return Err(PUSH2_BAN_MESSAGE.to_string());
                }
                last_error = Some(error.to_string());
            }
        }
        if attempt + 1 < max_retries {
            tokio::time::sleep(base_delay * (attempt as u32 + 1)).await;
        }
    }
    Err(last_error.unwrap_or_else(|| "HTTP 请求重试失败".to_string()))
}

pub async fn fetch_eastmoney_paginated(
    url: &str,
    base_params: &[(String, String)],
) -> Result<Vec<Value>, String> {
    let mut params = base_params.to_vec();
    params.push(("pn".to_string(), "1".to_string()));
    let mut rows = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut page = 1usize;
    loop {
        params
            .iter_mut()
            .find(|(key, _)| key == "pn")
            .map(|(_, value)| *value = page.to_string());
        let query = params
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect::<Vec<_>>();
        let response = request_with_retry(
            reqwest::Method::GET,
            url,
            Some(&query),
            3,
            Duration::from_secs(1),
        )
        .await?;
        let payload: Value = response
            .json()
            .await
            .map_err(|error| format!("东方财富分页响应不是 JSON: {error}"))?;
        let data = payload.pointer("/data/diff").and_then(Value::as_array);
        let page_rows = data.ok_or_else(|| "东方财富分页响应缺少 data.diff".to_string())?;
        if page_rows.is_empty() {
            break;
        }
        for row in page_rows {
            let identity = row
                .get("f12")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            if !identity.is_empty() {
                seen.insert(identity);
            }
            rows.push(row.clone());
        }
        let total = payload.pointer("/data/total").and_then(Value::as_u64);
        if let Some(total) = total {
            if rows.len() >= total as usize {
                break;
            }
        } else {
            break;
        }
        page += 1;
    }
    let _ = seen.len();
    Ok(rows)
}

pub fn set_empty_columns(rows: &[Value], columns: &[&str]) -> Vec<Value> {
    if rows.is_empty() {
        vec![Value::Object(
            columns
                .iter()
                .map(|column| ((*column).to_string(), Value::Null))
                .collect(),
        )]
    } else {
        rows.to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_integer_and_boolean_parameters() {
        assert_eq!(to_int("42", "page").unwrap(), 42);
        assert!(to_int("1.5", "page").is_err());
        assert!(to_bool("yes", "enabled").unwrap());
        assert!(!to_bool("off", "enabled").unwrap());
    }

    #[test]
    fn loads_jsonish_values() {
        assert_eq!(
            jsonish_loads(r#"({name:'上海', value:0x10, items:[1,,2], ok:undefined,})"#).unwrap(),
            serde_json::json!({"name":"上海","value":16,"items":[1,null,2],"ok":null})
        );
    }

    #[test]
    fn validates_kline_period() {
        assert!(check_kline_period("daily", "").is_ok());
        assert!(check_kline_period("weekly", "qfq-factor").is_err());
    }

    #[test]
    fn resamples_monthly_rows() {
        let rows = vec![
            serde_json::json!({"date":"2026-01-02","open":1,"high":3,"low":0,"close":2,"volume":10}),
            serde_json::json!({"date":"2026-01-15","open":2,"high":4,"low":1,"close":3,"volume":20}),
        ];
        let result = resample_kline(&rows, "monthly", "", "").unwrap();
        assert_eq!(result[0]["open"], 1);
        assert_eq!(result[0]["high"].as_f64(), Some(4.0));
        assert_eq!(result[0]["low"].as_f64(), Some(0.0));
        assert_eq!(result[0]["close"], 3);
        assert_eq!(result[0]["volume"].as_f64(), Some(30.0));
    }
}
