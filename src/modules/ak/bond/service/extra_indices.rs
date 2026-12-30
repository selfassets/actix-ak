//! Bond interfaces that are not exposed by the existing bond route modules.

use chrono::{TimeZone, Utc};
use chrono_tz::Asia::Shanghai;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct CbondQuery {
    pub index_category: Option<String>,
    pub indicator: Option<String>,
    pub period: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct ChinaCloseYieldQuery {
    pub symbol: Option<String>,
    pub period: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct SymbolQuery {
    pub symbol: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct StartDateQuery {
    pub start_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct CbondIndexItem {
    pub date: Option<String>,
    pub value: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct CbondAvailableItem {
    pub index: usize,
    pub value: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct ChinaCloseYieldMapItem {
    pub cn_label: Option<String>,
    pub value: Option<String>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct ChinaCloseYieldItem {
    pub date: Option<String>,
    pub term: Option<f64>,
    pub maturity_yield: Option<f64>,
    pub current_yield: Option<f64>,
    pub forward_yield: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct ZhUsYieldItem {
    pub date: Option<String>,
    pub cn_2y: Option<f64>,
    pub cn_5y: Option<f64>,
    pub cn_10y: Option<f64>,
    pub cn_30y: Option<f64>,
    pub cn_10y_2y: Option<f64>,
    pub cn_gdp_growth: Option<f64>,
    pub us_2y: Option<f64>,
    pub us_5y: Option<f64>,
    pub us_10y: Option<f64>,
    pub us_30y: Option<f64>,
    pub us_10y_2y: Option<f64>,
    pub us_gdp_growth: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct GbSinaKlineItem {
    pub date: Option<String>,
    pub open: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub close: Option<f64>,
    pub volume: Option<f64>,
}

fn json_f64(v: Option<&serde_json::Value>) -> Option<f64> {
    v.and_then(|v| {
        v.as_f64()
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
    })
}

fn json_string(v: Option<&serde_json::Value>) -> Option<String> {
    v.and_then(|v| {
        v.as_str()
            .map(str::to_string)
            .or_else(|| v.as_i64().map(|n| n.to_string()))
            .or_else(|| v.as_f64().map(|n| n.to_string()))
    })
}

fn ms_to_shanghai_date(ms: i64) -> Option<String> {
    Utc.timestamp_millis_opt(ms)
        .earliest()
        .map(|dt| dt.with_timezone(&Shanghai).format("%Y-%m-%d").to_string())
}

fn parse_date_millis_map(obj: &serde_json::Map<String, serde_json::Value>) -> Vec<CbondIndexItem> {
    let mut out: Vec<CbondIndexItem> = obj
        .iter()
        .filter_map(|(k, v)| {
            k.parse::<i64>().ok().map(|ms| CbondIndexItem {
                date: ms_to_shanghai_date(ms),
                value: json_f64(Some(v)),
            })
        })
        .collect();
    out.sort_by(|a, b| a.date.cmp(&b.date));
    out
}

fn indicator_code(s: &str) -> Option<&'static str> {
    match s {
        "全价" => Some("QJZS"),
        "净价" => Some("JJZS"),
        "财富" => Some("CFZS"),
        "平均市值法久期" => Some("PJSZFJQ"),
        "平均现金流法久期" => Some("PJXJLFJQ"),
        "平均市值法凸性" => Some("PJSZFTX"),
        "平均现金流法凸性" => Some("PJXJLFTX"),
        "平均市值法到期收益率" => Some("PJSZFDQSYL"),
        "平均现金流法到期收益率" => Some("PJDQSYL"),
        "平均基点价值" => Some("PJJDJZ"),
        "平均待偿期" => Some("PJDCQ"),
        "平均派息率" => Some("PJPXL"),
        "指数上日总市值" => Some("ZSZSZ"),
        "财富指数涨跌幅" => Some("CFZSZDF"),
        "全价指数涨跌幅" => Some("QJZSZDF"),
        "净价指数涨跌幅" => Some("JJZSZDF"),
        "现券结算量" => Some("XQJSL"),
        _ => None,
    }
}

fn period_code(s: &str) -> Option<&'static str> {
    match s {
        "总值" => Some("00"),
        "1年以下" => Some("01"),
        "1-3年" => Some("02"),
        "3-5年" => Some("03"),
        "5-7年" => Some("04"),
        "7-10年" => Some("05"),
        "10年以上" => Some("06"),
        "0-3个月" => Some("07"),
        "3-6个月" => Some("08"),
        "6-9个月" => Some("09"),
        "9-12个月" => Some("10"),
        "0-6个月" => Some("11"),
        "6-12个月" => Some("12"),
        _ => None,
    }
}

async fn post_json(
    url: &str,
    params: &[(&str, &str)],
    context: &str,
) -> Result<serde_json::Value, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {e}"))?;
    let response = client
        .post(url)
        .query(params)
        .send()
        .await
        .map_err(|e| format!("{context}: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("{context}，状态码: {}", response.status()));
    }
    response
        .json()
        .await
        .map_err(|e| format!("解析 {context} JSON 响应失败: {e}"))
}

pub fn parse_cbond_index_json(
    json: &serde_json::Value,
    key: &str,
) -> Result<Vec<CbondIndexItem>, String> {
    let data = json.get(key).and_then(|v| v.as_object()).ok_or_else(|| {
        format!(
            "上游没有返回指标序列 {key}；上游提示: {}",
            json.get("emsg").and_then(|v| v.as_str()).unwrap_or("无")
        )
    })?;
    Ok(parse_date_millis_map(data))
}

pub async fn bond_available_index_cbond() -> Result<Vec<CbondAvailableItem>, String> {
    let names = [
        "新综合指数",
        "中债-国债指数",
        "金融债指数",
        "企业债指数",
        "央行票据指数",
        "短融指数",
        "中期票据指数",
        "综合指数",
        "高信用等级债券指数",
        "中高信用等级债券指数",
    ];
    Ok(names
        .iter()
        .enumerate()
        .map(|(i, v)| CbondAvailableItem {
            index: i + 1,
            value: v.to_string(),
        })
        .collect())
}

pub async fn bond_index_general_cbond(query: CbondQuery) -> Result<Vec<CbondIndexItem>, String> {
    let category = query
        .index_category
        .unwrap_or_else(|| "新综合指数".to_string());
    let indicator = query.indicator.unwrap_or_else(|| "全价".to_string());
    let period = query.period.unwrap_or_else(|| "总值".to_string());
    let index_id = match category.as_str() {
        "新综合指数" => "8a8b2ca0332abed20134ea76d8885831",
        "中债-国债指数" => "8a8b2ca03a3feea1013a44b98fc533f5",
        "金融债指数" => "8a8b2ca03a3feea1013a44baea5d33ff",
        "企业债指数" => "8a8b2c253818e31a013824ca0cc401eb",
        "央行票据指数" => "8a8b2ca03a3feea1013a44b0f0a533da",
        "短融指数" => "8a8b2c253818e31a013824beba370183",
        "中期票据指数" => "8a8b2ca03a3feea1013a44b61ec033eb",
        "综合指数" => "2c90818811afed8d0111c0c672b31578",
        "高信用等级债券指数" => "2c9081e91da03927011dcc4fae9f6171",
        _ => return Err(format!("不支持的 index_category: {category}")),
    };
    let indicator_code =
        indicator_code(&indicator).ok_or_else(|| format!("不支持的 indicator: {indicator}"))?;
    let period_code = period_code(&period).ok_or_else(|| format!("不支持的 period: {period}"))?;
    let json = post_json(
        "https://yield.chinabond.com.cn/cbweb-mn/indices/singleIndexQueryResult",
        &[
            ("indexid", index_id),
            ("qxlxt", period_code),
            ("ltcslx", ""),
            ("zslxt", indicator_code),
            ("zslxt1", indicator_code),
            ("lx", "1"),
            ("locale", "zh_CN"),
        ],
        "请求中债通用指数失败",
    )
    .await?;
    parse_cbond_index_json(&json, &format!("{indicator_code}_{period_code}"))
}

pub async fn bond_treasury_index_cbond(query: CbondQuery) -> Result<Vec<CbondIndexItem>, String> {
    let indicator = query.indicator.unwrap_or_else(|| "财富".to_string());
    let period = query.period.unwrap_or_else(|| "5Y".to_string());
    let index_id = match period.as_str() {
        "0-1Y" => "8a8b2cef70bc61380170be069828032b",
        "0-3Y" => "61f69682dc3ec18fe9664ff59308314a",
        "0-5Y" => "0beafb51867009998c2f4932bf22ede3",
        "0-10Y" => "8a8b2cef7832f8920178350801470014",
        "1-3Y" => "cc1cfe89b0cbd0800420a0e037026407",
        "1-5Y" => "7c3110e5305f9301482517066427a554",
        "1-10Y" => "a5d90802e3259978a027267de651106d",
        "3-5Y" => "8a8b2ca04bf69582014c10b60f376c77",
        "5Y" => "8a8b2ca03a3feea1013a44b98fc533f5",
        "7Y" => "2c9081e50e8767dc010e87b6e26c0080",
        "7-10Y" => "8a8b2c8f5a492a01015a4ac986480043",
        "10Y" => "8a8b2ca04b666362014b723482bc4f49",
        "30Y" => "8a8b2cef77b239980177b485d20a6379",
        _ => return Err(format!("不支持的 period: {period}")),
    };
    let indicator_code = match indicator.as_str() {
        "全价" => "QJZS",
        "净价" => "JJZS",
        "财富" => "CFZS",
        _ => return Err(format!("不支持的 indicator: {indicator}")),
    };
    let json = post_json(
        "https://yield.chinabond.com.cn/cbweb-mn/indices/singleIndexQueryResult",
        &[
            ("indexid", index_id),
            ("qxlxt", "00"),
            ("ltcslx", ""),
            ("zslxt", indicator_code),
            ("zslxt1", indicator_code),
            ("lx", "1"),
            ("locale", "zh_CN"),
        ],
        "请求中债国债指数失败",
    )
    .await?;
    parse_cbond_index_json(&json, &format!("{indicator_code}_00"))
}

async fn bond_composite_named(
    index_id: &str,
    query: CbondQuery,
    name: &str,
) -> Result<Vec<CbondIndexItem>, String> {
    let indicator = query.indicator.unwrap_or_else(|| "财富".to_string());
    let period = query.period.unwrap_or_else(|| "总值".to_string());
    let indicator_code =
        indicator_code(&indicator).ok_or_else(|| format!("不支持的 indicator: {indicator}"))?;
    let period_code = period_code(&period).ok_or_else(|| format!("不支持的 period: {period}"))?;
    let json = post_json(
        "https://yield.chinabond.com.cn/cbweb-mn/indices/singleIndexQuery",
        &[
            ("indexid", index_id),
            ("qxlxt", period_code),
            ("ltcslx", ""),
            ("zslxt", indicator_code),
            ("zslxt1", indicator_code),
            ("lx", "1"),
            ("locale", ""),
        ],
        &format!("请求{name}失败"),
    )
    .await?;
    parse_cbond_index_json(&json, &format!("{indicator_code}_{period_code}"))
}

pub async fn bond_new_composite_index_cbond(
    query: CbondQuery,
) -> Result<Vec<CbondIndexItem>, String> {
    bond_composite_named("8a8b2ca0332abed20134ea76d8885831", query, "中债新综合指数").await
}

pub async fn bond_composite_index_cbond(query: CbondQuery) -> Result<Vec<CbondIndexItem>, String> {
    bond_composite_named("2c90818811afed8d0111c0c672b31578", query, "中债综合指数").await
}

pub async fn parse_china_close_yield_map_json(
    json: &serde_json::Value,
) -> Result<Vec<ChinaCloseYieldMapItem>, String> {
    let records = json
        .get("records")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "ChinaMoney 收益率映射响应缺失 records 字段".to_string())?;
    Ok(records
        .iter()
        .filter_map(|row| {
            row.as_object().map(|obj| ChinaCloseYieldMapItem {
                cn_label: obj
                    .get("cnLabel")
                    .and_then(|v| v.as_str())
                    .map(str::to_string),
                value: json_string(obj.get("value")),
                extra: obj.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            })
        })
        .collect())
}

pub async fn bond_zh_close_yield_map_cm() -> Result<Vec<ChinaCloseYieldMapItem>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {e}"))?;
    let res = client
        .get("https://www.chinamoney.com.cn/ags/ms/cm-u-bk-currency/ClsYldCurvCurvGO")
        .header(
            "Referer",
            "https://www.chinamoney.com.cn/chinese/bkcurvclosedyhis/?bondType=CYCC000&reference=1",
        )
        .header("X-Requested-With", "XMLHttpRequest")
        .send()
        .await
        .map_err(|e| format!("请求 ChinaMoney 收益率映射失败: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("ChinaMoney 映射接口状态码: {}", res.status()));
    }
    let json: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 ChinaMoney 收益率映射失败: {e}"))?;
    parse_china_close_yield_map_json(&json).await
}

pub fn parse_china_close_yield_records(
    json: &serde_json::Value,
) -> Result<(Vec<ChinaCloseYieldItem>, usize), String> {
    let records = json
        .get("records")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "ChinaMoney 收盘收益率响应缺失 records 字段".to_string())?;
    let page_total = json
        .pointer("/data/pageTotal")
        .and_then(|v| v.as_u64())
        .or_else(|| json.get("pageTotal").and_then(|v| v.as_u64()))
        .unwrap_or(1) as usize;
    let out = records
        .iter()
        .filter_map(|row| {
            row.as_object().map(|obj| ChinaCloseYieldItem {
                date: obj
                    .get("newDateValueCN")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .or_else(|| obj.get("date").and_then(|v| v.as_str()).map(str::to_string)),
                term: json_f64(obj.get("yearTermStr")).or_else(|| json_f64(obj.get("term"))),
                maturity_yield: json_f64(obj.get("maturityYieldStr"))
                    .or_else(|| json_f64(obj.get("maturityYield"))),
                current_yield: json_f64(obj.get("currentYieldStr"))
                    .or_else(|| json_f64(obj.get("currentYield"))),
                forward_yield: json_f64(obj.get("futureYieldStr"))
                    .or_else(|| json_f64(obj.get("forwardYield"))),
            })
        })
        .collect();
    Ok((out, page_total))
}

pub async fn bond_zh_close_yield_cm(
    query: ChinaCloseYieldQuery,
) -> Result<Vec<ChinaCloseYieldItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "国债".to_string());
    let period = query.period.unwrap_or_else(|| "1".to_string());
    let start_date = query.start_date.unwrap_or_else(|| "20231101".to_string());
    let end_date = query.end_date.unwrap_or_else(|| "20231101".to_string());
    if !matches!(period.as_str(), "0.1" | "0.5" | "1") {
        return Err(format!("不支持的 period: {period}"));
    }
    if start_date.len() != 8 || end_date.len() != 8 {
        return Err("start_date 和 end_date 必须为 YYYYMMDD 格式".to_string());
    }
    let map = bond_zh_close_yield_map_cm().await?;
    let symbol_code = map
        .iter()
        .find(|r| r.cn_label.as_deref() == Some(symbol.as_str()))
        .and_then(|r| r.value.clone())
        .ok_or_else(|| format!("不支持的 symbol: {symbol}"))?;
    let start_fmt = format!(
        "{}-{}-{}",
        &start_date[0..4],
        &start_date[4..6],
        &start_date[6..8]
    );
    let end_fmt = format!(
        "{}-{}-{}",
        &end_date[0..4],
        &end_date[4..6],
        &end_date[6..8]
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {e}"))?;
    let mut all = Vec::new();
    let mut page = 1usize;
    loop {
        let res = client
            .get("https://www.chinamoney.com.cn/ags/ms/cm-u-bk-currency/ClsYldCurvHis")
            .query(&[
                ("lang", "CN"),
                ("reference", "1,2,3"),
                ("bondType", symbol_code.as_str()),
                ("startDate", start_fmt.as_str()),
                ("endDate", end_fmt.as_str()),
                ("termId", period.as_str()),
                ("pageNum", &page.to_string()),
                ("pageSize", "50"),
            ])
            .send()
            .await
            .map_err(|e| format!("请求 ChinaMoney 收盘收益率失败: {e}"))?;
        if !res.status().is_success() {
            return Err(format!("ChinaMoney 收盘收益率状态码: {}", res.status()));
        }
        let json: serde_json::Value = res
            .json()
            .await
            .map_err(|e| format!("解析 ChinaMoney 收盘收益率失败: {e}"))?;
        let (mut records, page_total) = parse_china_close_yield_records(&json)?;
        all.append(&mut records);
        if page >= page_total {
            break;
        }
        page += 1;
    }
    for item in &mut all {
        if let Some(date) = item.date.as_ref() {
            let normalized = date
                .get(..10)
                .and_then(|prefix| chrono::NaiveDate::parse_from_str(prefix, "%Y-%m-%d").ok())
                .map(|d| d.format("%Y-%m-%d").to_string());
            if let Some(normalized) = normalized {
                item.date = Some(normalized);
            }
        }
    }
    Ok(all)
}

pub async fn bond_gb_zh_sina(query: SymbolQuery) -> Result<Vec<GbSinaKlineItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "中国10年期国债".to_string());
    let code = match symbol.as_str() {
        "中国1年期国债" => "CN1YT",
        "中国2年期国债" => "CN2YT",
        "中国3年期国债" => "CN3YT",
        "中国5年期国债" => "CN5YT",
        "中国7年期国债" => "CN7YT",
        "中国10年期国债" => "CN10YT",
        "中国15年期国债" => "CN15YT",
        "中国20年期国债" => "CN20YT",
        "中国30年期国债" => "CN30YT",
        _ => return Err(format!("不支持的 symbol: {symbol}")),
    };
    fetch_sina_kline(code).await
}

pub async fn bond_gb_us_sina(query: SymbolQuery) -> Result<Vec<GbSinaKlineItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "美国10年期国债".to_string());
    let code = match symbol.as_str() {
        "美国1月期国债" => "US1MT",
        "美国2月期国债" => "US2MT",
        "美国3月期国债" => "US3MT",
        "美国4月期国债" => "US4MT",
        "美国6月期国债" => "US6MT",
        "美国1年期国债" => "US1YT",
        "美国2年期国债" => "US2YT",
        "美国3年期国债" => "US3YT",
        "美国5年期国债" => "US5YT",
        "美国7年期国债" => "US7YT",
        "美国10年期国债" => "US10YT",
        "美国20年期国债" => "US20YT",
        "美国30年期国债" => "US30YT",
        _ => return Err(format!("不支持的 symbol: {symbol}")),
    };
    fetch_sina_kline(code).await
}

async fn fetch_sina_kline(code: &str) -> Result<Vec<GbSinaKlineItem>, String> {
    let url = format!("https://bond.finance.sina.com.cn/hq/gb/daily?symbol={code}");
    let res = reqwest::Client::new()
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求新浪国债行情失败: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("新浪国债行情状态码: {}", res.status()));
    }
    let json: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析新浪国债行情失败: {e}"))?;
    let rows = json
        .pointer("/result/data")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "新浪国债行情响应缺失 result.data 字段".to_string())?;
    Ok(rows
        .iter()
        .filter_map(|r| {
            r.as_array().map(|a| GbSinaKlineItem {
                date: a.first().and_then(|v| json_string(Some(v))),
                open: a.get(1).and_then(|v| json_f64(Some(v))),
                high: a.get(2).and_then(|v| json_f64(Some(v))),
                low: a.get(3).and_then(|v| json_f64(Some(v))),
                close: a.get(4).and_then(|v| json_f64(Some(v))),
                volume: a.get(5).and_then(|v| json_f64(Some(v))),
            })
        })
        .collect())
}

pub fn parse_zh_us_yield_json(
    json: &serde_json::Value,
    start_date: &str,
) -> Result<Vec<ZhUsYieldItem>, String> {
    let rows = json
        .pointer("/result/data")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "东方财富中美国债收益率响应缺失 result.data 字段".to_string())?;
    let start = chrono::NaiveDate::parse_from_str(start_date, "%Y%m%d").ok();
    let mut out: Vec<ZhUsYieldItem> = rows
        .iter()
        .filter_map(|row| {
            let obj = row.as_object()?;
            let date = obj
                .get("SOLAR_DATE")
                .and_then(|v| v.as_str())
                .map(|s| s[..10.min(s.len())].to_string());
            if let (Some(start), Some(date)) = (start, date.as_deref()) {
                if chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
                    .ok()
                    .is_some_and(|d| d < start)
                {
                    return None;
                }
            }
            Some(ZhUsYieldItem {
                date,
                cn_2y: json_f64(obj.get("EMM00588704")),
                cn_5y: json_f64(obj.get("EMM00166462")),
                cn_10y: json_f64(obj.get("EMM00166466")),
                cn_30y: json_f64(obj.get("EMM00166469")),
                cn_10y_2y: json_f64(obj.get("EMM01276014")),
                cn_gdp_growth: json_f64(obj.get("EMM00000024")),
                us_2y: json_f64(obj.get("EMG00001306")),
                us_5y: json_f64(obj.get("EMG00001308")),
                us_10y: json_f64(obj.get("EMG00001310")),
                us_30y: json_f64(obj.get("EMG00001312")),
                us_10y_2y: json_f64(obj.get("EMG01339436")),
                us_gdp_growth: json_f64(obj.get("EMG00159635")),
            })
        })
        .collect();
    out.sort_by(|a, b| a.date.cmp(&b.date));
    Ok(out)
}

pub async fn bond_zh_us_yield_em(query: StartDateQuery) -> Result<Vec<ZhUsYieldItem>, String> {
    let start_date = query.start_date.unwrap_or_else(|| "19901219".to_string());
    if chrono::NaiveDate::parse_from_str(&start_date, "%Y%m%d").is_err() {
        return Err("start_date 必须为 YYYYMMDD 格式".to_string());
    }
    let url = "https://datacenter.eastmoney.com/api/data/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {e}"))?;
    let mut all = Vec::new();
    let mut page = 1usize;
    loop {
        let page_text = page.to_string();
        let res = client
            .get(url)
            .query(&[
                ("type", "RPTA_WEB_TREASURYYIELD"),
                ("sty", "ALL"),
                ("st", "SOLAR_DATE"),
                ("sr", "-1"),
                ("token", "894050c76af8597a853f5b408b759f5d"),
                ("p", page_text.as_str()),
                ("ps", "500"),
                ("pageNo", page_text.as_str()),
                ("pageNum", page_text.as_str()),
            ])
            .send()
            .await
            .map_err(|e| format!("请求东方财富中美国债收益率失败: {e}"))?;
        if !res.status().is_success() {
            return Err(format!("东方财富中美国债收益率状态码: {}", res.status()));
        }
        let json: serde_json::Value = res
            .json()
            .await
            .map_err(|e| format!("解析东方财富中美国债收益率失败: {e}"))?;
        let mut chunk = parse_zh_us_yield_json(&json, &start_date)?;
        all.append(&mut chunk);
        let total_pages = json
            .pointer("/result/pages")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as usize;
        if page >= total_pages {
            break;
        }
        page += 1;
    }
    all.sort_by(|a, b| a.date.cmp(&b.date));
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cbond_millis_map_and_numeric_values() {
        let json = serde_json::json!({"CFZS_00":{"1704067200000":"100.25","1703980800000":"99.5"}});
        let out = parse_cbond_index_json(&json, "CFZS_00").unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].value, Some(99.5));
        assert_eq!(out[0].date.as_deref(), Some("2023-12-31"));
    }

    #[test]
    fn parses_chinamoney_close_columns() {
        let json = serde_json::json!({"records":[{"newDateValueCN":"2024-01-02","yearTermStr":"1","maturityYieldStr":"2.1","currentYieldStr":"2.0","futureYieldStr":"2.2"}],"data":{"pageTotal":1}});
        let (out, pages) = parse_china_close_yield_records(&json).unwrap();
        assert_eq!(pages, 1);
        assert_eq!(out[0].term, Some(1.0));
        assert_eq!(out[0].maturity_yield, Some(2.1));
    }

    #[test]
    fn parses_eastmoney_exact_columns_and_start_filter() {
        let json = serde_json::json!({"result":{"data":[
            {"SOLAR_DATE":"2024-01-02","EMM00588704":1.1,"EMM00166462":2.2,"EMM00166466":3.3,"EMM00166469":4.4,"EMM01276014":1.1,"EMM00000024":5.5,"EMG00001306":6.6,"EMG00001308":7.7,"EMG00001310":8.8,"EMG00001312":9.9,"EMG01339436":2.2,"EMG00159635":3.3}
        ]}});
        let out = parse_zh_us_yield_json(&json, "20240101").unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].cn_10y, Some(3.3));
        assert_eq!(out[0].us_gdp_growth, Some(3.3));
    }
}
