mod eastmoney;
mod exchange;
mod sina;

use crate::modules::ak::option::dto::OptionQuery;
use serde_json::{Map, Value};

const FUNCTIONS: &[&str] = &[
    "option_fee_symbol_9qihuo",
    "option_fee_9qihuo",
    "option_hist_dce",
    "option_hist_czce",
    "option_hist_shfe",
    "option_vol_shfe",
    "option_hist_gfex",
    "option_vol_gfex",
    "option_commodity_contract_sina",
    "option_commodity_contract_table_sina",
    "option_commodity_hist_sina",
    "option_contract_info_ctp",
    "option_current_day_sse",
    "option_current_day_szse",
    "option_hist_yearly_czce",
    "option_daily_stats_sse",
    "option_daily_stats_szse",
    "option_realtime_em",
    "option_current_cffex_em",
    "option_finance_underlying_sse",
    "option_finance_board",
    "option_cffex_sz50_list_sina",
    "option_cffex_hs300_list_sina",
    "option_cffex_zz1000_list_sina",
    "option_cffex_sz50_realtime_sina",
    "option_cffex_hs300_realtime_sina",
    "option_cffex_zz1000_realtime_sina",
    "option_cffex_sz50_daily_sina",
    "option_cffex_hs300_daily_sina",
    "option_cffex_zz1000_daily_sina",
    "option_sse_list_sina",
    "option_sse_expire_day_sina",
    "option_sse_codes_sina",
    "option_sse_realtime_sina",
    "option_sse_underlying_realtime_sina",
    "option_sse_greeks_sina",
    "option_sse_min_sina",
    "option_sse_daily_sina",
    "option_finance_min_sina",
    "option_min_em",
    "option_lhb_em",
    "option_margin_symbol",
    "option_margin",
    "option_premium_analysis_em",
    "option_risk_analysis_em",
    "option_risk_indicator_sse",
    "option_value_analysis_em",
];

pub fn is_supported(function: &str) -> bool {
    FUNCTIONS.contains(&function)
}

pub async fn dispatch(function: &str, query: OptionQuery) -> Result<Vec<Value>, String> {
    match function {
        "option_realtime_em"
        | "option_current_cffex_em"
        | "option_min_em"
        | "option_lhb_em"
        | "option_premium_analysis_em"
        | "option_risk_analysis_em"
        | "option_value_analysis_em" => eastmoney::dispatch(function, query).await,
        "option_hist_dce"
        | "option_hist_czce"
        | "option_hist_shfe"
        | "option_vol_shfe"
        | "option_hist_gfex"
        | "option_vol_gfex"
        | "option_hist_yearly_czce"
        | "option_contract_info_ctp"
        | "option_finance_underlying_sse"
        | "option_finance_board"
        | "option_current_day_sse"
        | "option_current_day_szse"
        | "option_daily_stats_sse"
        | "option_daily_stats_szse"
        | "option_risk_indicator_sse"
        | "option_fee_symbol_9qihuo"
        | "option_fee_9qihuo"
        | "option_margin_symbol"
        | "option_margin" => exchange::dispatch(function, query).await,
        _ => sina::dispatch(function, query).await,
    }
}

pub(crate) fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/124.0 Safari/537.36")
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| format!("创建期权数据 HTTP 客户端失败: {error}"))
}

pub(crate) async fn get_json(url: &str, params: &[(&str, String)]) -> Result<Value, String> {
    let response = client()?
        .get(url)
        .query(params)
        .header("Referer", "https://www.sse.com.cn/")
        .send()
        .await
        .map_err(|error| format!("请求 {url} 失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("上游 {url} 返回错误状态: {error}"))?;
    response
        .json::<Value>()
        .await
        .map_err(|error| format!("解析 {url} JSON 响应失败: {error}"))
}

pub(crate) async fn get_text(url: &str, params: &[(&str, String)]) -> Result<String, String> {
    get_text_with_referer(url, params, "https://stock.finance.sina.com.cn/").await
}

pub(crate) async fn get_text_with_referer(
    url: &str,
    params: &[(&str, String)],
    referer: &str,
) -> Result<String, String> {
    let response = client()?
        .get(url)
        .query(params)
        .header("Referer", referer)
        .header(
            "Accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        )
        .send()
        .await
        .map_err(|error| format!("请求 {url} 失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("上游 {url} 返回错误状态: {error}"))?;
    response
        .text()
        .await
        .map_err(|error| format!("读取 {url} 响应失败: {error}"))
}

pub(crate) async fn post_json(url: &str, body: &Value) -> Result<Value, String> {
    let response = client()?
        .post(url)
        .json(body)
        .send()
        .await
        .map_err(|error| format!("请求 {url} 失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("上游 {url} 返回错误状态: {error}"))?;
    response
        .json::<Value>()
        .await
        .map_err(|error| format!("解析 {url} JSON 响应失败: {error}"))
}

pub(crate) async fn post_form(url: &str, body: &[(&str, String)]) -> Result<Value, String> {
    let response = client()?
        .post(url)
        .form(body)
        .header("X-Requested-With", "XMLHttpRequest")
        .send()
        .await
        .map_err(|error| format!("请求 {url} 失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("上游 {url} 返回错误状态: {error}"))?;
    response
        .json::<Value>()
        .await
        .map_err(|error| format!("解析 {url} JSON 响应失败: {error}"))
}

pub(crate) async fn get_bytes(url: &str, params: &[(&str, String)]) -> Result<Vec<u8>, String> {
    let response = client()?
        .get(url)
        .query(params)
        .send()
        .await
        .map_err(|error| format!("请求 {url} 失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("上游 {url} 返回错误状态: {error}"))?;
    response
        .bytes()
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|error| format!("读取 {url} 二进制响应失败: {error}"))
}

pub(crate) fn query_value(value: Option<&String>, default: &str) -> String {
    value.map(String::as_str).unwrap_or(default).to_string()
}

pub(crate) fn json_rows(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_else(|| {
        value
            .as_object()
            .map(|map| map.values().cloned().collect())
            .unwrap_or_default()
    })
}

pub(crate) fn named_row(row: &Value, mapping: &[(&str, &str)]) -> Value {
    let mut result = Map::new();
    for (source, target) in mapping {
        if let Some(value) = row.get(*source) {
            result.insert((*target).to_string(), value.clone());
        }
    }
    Value::Object(result)
}

pub(crate) fn jsonp_value(text: &str) -> Result<Value, String> {
    let start = text
        .find(['{', '['])
        .ok_or_else(|| "上游返回内容不包含 JSON 数据".to_string())?;
    let end = text
        .rfind(['}', ']'])
        .ok_or_else(|| "上游返回内容中的 JSON 数据不完整".to_string())?;
    serde_json::from_str(&text[start..=end])
        .map_err(|error| format!("解析 JSONP 响应失败: {error}"))
}

pub(crate) fn string_value(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| value.to_string())
}
