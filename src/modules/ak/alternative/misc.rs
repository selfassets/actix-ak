//! Standalone APIs for alternative data sources.

use actix_web::{web, HttpResponse, Result};
use chrono::{NaiveDate, TimeZone, Utc};
use regex::Regex;
use serde::Deserialize;
use serde_json::{Map, Number, Value};
use std::time::{SystemTime, UNIX_EPOCH};

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";
const TAPTAP_X_UA: &str = "V=1&PN=WebM&LANG=zh_CN&VN_CODE=102&LOC=CN&PLT=iOS&DS=Android&UID=12f0a48b-bd25-4dce-9d50-27924e83da1d&OS=iOS&OSV=18.5";

fn error_response(status: actix_web::http::StatusCode, message: impl Into<String>) -> HttpResponse {
    HttpResponse::build(status).json(crate::shared::dto::ApiResponse::<()>::error(message.into()))
}

fn ok<T: serde::Serialize>(data: T) -> HttpResponse {
    HttpResponse::Ok().json(crate::shared::dto::ApiResponse::success(data))
}

fn upstream_error(message: impl Into<String>) -> String {
    message.into()
}

fn upstream_response(message: String) -> HttpResponse {
    let status = if message.contains("Cloudflare 人机验证") {
        actix_web::http::StatusCode::FORBIDDEN
    } else {
        actix_web::http::StatusCode::BAD_GATEWAY
    };
    error_response(status, message)
}

async fn get_text(client: &reqwest::Client, url: &str, context: &str) -> Result<String, String> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|err| format!("{context}: 请求失败: {err}"))?;
    if !response.status().is_success() {
        return Err(format!("{context}: 上游返回 HTTP {}", response.status()));
    }
    response
        .text()
        .await
        .map_err(|err| format!("{context}: 读取响应失败: {err}"))
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|err| format!("构建 HTTP 客户端失败: {err}"))
}

/// GET /alternative/alternative_weibo_stock_time_js
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_weibo_stock_time_js",
        tag = "ak",
        responses((status = 200, description = "微博舆情可选时间段"))
    )
)]
pub async fn alternative_weibo_stock_time_js() -> Result<HttpResponse> {
    let client = match client() {
        Ok(client) => client,
        Err(err) => {
            return Ok(error_response(
                actix_web::http::StatusCode::BAD_GATEWAY,
                err,
            ))
        }
    };
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .to_string();
    let response = client
        .get("https://datacenter-api.jin10.com/weibo/config")
        .query(&[("_", millis.as_str())])
        .header("x-app-id", "rU6QIu7JHe2gOUeR")
        .header("x-version", "1.0.0")
        .header("referer", "https://datacenter.jin10.com/market")
        .header("origin", "https://datacenter.jin10.com")
        .send()
        .await;
    let result = async {
        let response = response.map_err(|err| format!("请求微博舆情时间范围失败: {err}"))?;
        if !response.status().is_success() {
            return Err(format!(
                "微博舆情时间范围接口返回 HTTP {}",
                response.status()
            ));
        }
        let payload: Value = response
            .json()
            .await
            .map_err(|err| format!("解析微博舆情时间范围响应失败: {err}"))?;
        let timescale = payload["data"]["timescale"]
            .as_object()
            .ok_or_else(|| "微博舆情时间范围响应缺少 data.timescale 对象".to_string())?;
        Ok::<_, String>(
            timescale
                .iter()
                .map(|(code, name)| {
                    serde_json::json!({
                        "代码": code,
                        "名称": name
                    })
                })
                .collect::<Vec<_>>(),
        )
    }
    .await;
    match result {
        Ok(data) => Ok(ok(data)),
        Err(err) => Ok(error_response(
            actix_web::http::StatusCode::BAD_GATEWAY,
            err,
        )),
    }
}

#[derive(Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct WeiboReportQuery {
    time_period: Option<String>,
}

/// GET /alternative/alternative_weibo_stock_report_js
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_weibo_stock_report_js",
        tag = "ak",
        params(WeiboReportQuery),
        responses((status = 200, description = "微博舆情报告"))
    )
)]
pub async fn alternative_weibo_stock_report_js(
    query: web::Query<WeiboReportQuery>,
) -> Result<HttpResponse> {
    let time_period = query
        .time_period
        .as_deref()
        .unwrap_or("CNHOUR12")
        .to_string();
    let client = match client() {
        Ok(client) => client,
        Err(err) => {
            return Ok(error_response(
                actix_web::http::StatusCode::BAD_GATEWAY,
                err,
            ))
        }
    };
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .to_string();
    let result = async {
        let response = client
            .get("https://datacenter-api.jin10.com/weibo/list")
            .query(&[("timescale", time_period.as_str()), ("_", millis.as_str())])
            .header("x-app-id", "rU6QIu7JHe2gOUeR")
            .header("x-version", "1.0.0")
            .header("referer", "https://datacenter.jin10.com/market")
            .header("origin", "https://datacenter.jin10.com")
            .send()
            .await
            .map_err(|err| format!("请求微博舆情报告失败: {err}"))?;
        if !response.status().is_success() {
            return Err(format!("微博舆情报告接口返回 HTTP {}", response.status()));
        }
        let payload: Value = response
            .json()
            .await
            .map_err(|err| format!("解析微博舆情报告响应失败: {err}"))?;
        let rows = payload["data"]
            .as_array()
            .ok_or_else(|| "微博舆情报告响应缺少 data 数组".to_string())?;
        rows.iter()
            .map(|row| {
                let mut object = row
                    .as_object()
                    .cloned()
                    .ok_or_else(|| "微博舆情报告包含非对象行".to_string())?;
                let raw_rate = object
                    .get("rate")
                    .ok_or_else(|| "微博舆情报告数据缺少 rate 字段".to_string())?;
                let rate = raw_rate
                    .as_f64()
                    .or_else(|| raw_rate.as_str().and_then(|value| value.parse().ok()))
                    .ok_or_else(|| format!("微博舆情报告 rate 不是有效数字: {raw_rate}"))?;
                object.insert(
                    "rate".to_string(),
                    Number::from_f64(rate)
                        .map(Value::Number)
                        .ok_or_else(|| "微博舆情报告 rate 不是有限数字".to_string())?,
                );
                Ok(Value::Object(object))
            })
            .collect::<std::result::Result<Vec<_>, String>>()
    }
    .await;
    match result {
        Ok(data) => Ok(ok(data)),
        Err(err) => Ok(error_response(
            actix_web::http::StatusCode::BAD_GATEWAY,
            err,
        )),
    }
}

#[derive(Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct NlpAnswerQuery {
    question: Option<String>,
}

/// GET /alternative/alternative_nlp_answer
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_nlp_answer",
        tag = "ak",
        params(NlpAnswerQuery),
        responses((status = 200, description = "思知智能问答"))
    )
)]
pub async fn alternative_nlp_answer(query: web::Query<NlpAnswerQuery>) -> Result<HttpResponse> {
    let question = query.question.as_deref().unwrap_or("人工智能");
    let client = match client() {
        Ok(client) => client,
        Err(err) => {
            return Ok(error_response(
                actix_web::http::StatusCode::BAD_GATEWAY,
                err,
            ))
        }
    };
    let result = async {
        let response = client
            .get("https://api.ownthink.com/bot")
            .query(&[("spoken", question)])
            .send()
            .await
            .map_err(|err| format!("请求思知智能问答失败: {err}"))?;
        if !response.status().is_success() {
            return Err(format!("思知智能问答接口返回 HTTP {}", response.status()));
        }
        let payload: Value = response
            .json()
            .await
            .map_err(|err| format!("解析思知智能问答响应失败: {err}"))?;
        let answer = payload["data"]["info"]["text"]
            .as_str()
            .ok_or_else(|| "思知智能问答响应缺少 data.info.text".to_string())?;
        Ok::<_, String>(vec![serde_json::json!({
            "问题": question,
            "回答": answer
        })])
    }
    .await;
    match result {
        Ok(data) => Ok(ok(data)),
        Err(err) => Ok(error_response(
            actix_web::http::StatusCode::BAD_GATEWAY,
            err,
        )),
    }
}

fn clean_markup(text: &str) -> String {
    let with_line_breaks = Regex::new(r"(?i)<br[^>]*/?>")
        .unwrap()
        .replace_all(text, "\n");
    let without_tags = Regex::new(r"<[^>]+>")
        .unwrap()
        .replace_all(&with_line_breaks, "");
    let decoded = without_tags
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&#34;", "\"")
        .replace("&#39;", "'")
        .replace("&quot;", "\"")
        .replace("&nbsp;", " ");
    Regex::new(r"\n{3,}")
        .unwrap()
        .replace_all(decoded.trim(), "\n\n")
        .trim()
        .to_string()
}

fn nested<'a>(value: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter()
        .try_fold(value, |current, key| current.get(*key))
}

fn json_numeric(value: Option<&Value>, integer: bool) -> Value {
    let Some(value) = value else {
        return Value::Null;
    };
    let raw = value
        .as_str()
        .map(str::to_string)
        .or_else(|| value.as_number().map(ToString::to_string));
    let Some(raw) = raw else {
        return Value::Null;
    };
    if integer {
        raw.parse::<i64>()
            .map(|number| Value::Number(number.into()))
            .unwrap_or(Value::Null)
    } else {
        raw.parse::<f64>()
            .ok()
            .and_then(Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null)
    }
}

fn json_text(value: Option<&Value>) -> Option<String> {
    value.and_then(|value| match value {
        Value::String(text) => Some(text.trim().to_string()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    })
}

fn taptap_game_row(game: &Value, rank: usize) -> Value {
    let app = game.get("app").unwrap_or(&Value::Null);
    let mut row = Map::new();
    row.insert("排名".to_string(), Value::Number((rank as u64).into()));
    let fields: [(&str, &[&str], bool); 10] = [
        ("游戏名称", &["title"], false),
        ("评分", &["stat", "rating", "score"], false),
        ("总点击量", &["stat", "hits_total"], true),
        ("游玩次数", &["stat", "play_total"], true),
        ("评论数", &["stat", "review_count"], true),
        ("粉丝数", &["stat", "fans_count"], true),
        ("推荐语", &["rec_text"], false),
        ("游戏ID", &["id"], false),
        ("图标链接", &["icon", "url"], false),
        ("简介", &["description", "text"], false),
    ];
    for (name, path, integer) in fields {
        let value = nested(app, path);
        let value = if name == "评分" || integer {
            json_numeric(value, integer)
        } else if let Some(text) = json_text(value) {
            Value::String(if name == "简介" {
                clean_markup(&text)
            } else {
                text
            })
        } else {
            value.cloned().unwrap_or(Value::Null)
        };
        row.insert(name.to_string(), value);
    }
    let tags = app
        .get("tags")
        .and_then(Value::as_array)
        .map(|tags| {
            tags.iter()
                .filter_map(|tag| tag.get("value").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    row.insert("标签".to_string(), Value::String(tags));
    let release_time = nested(app, &["released_time"])
        .and_then(|value| value.as_i64().or_else(|| value.as_str()?.parse().ok()))
        .and_then(|timestamp| Utc.timestamp_opt(timestamp, 0).single())
        .map(|date| Value::String(date.format("%Y-%m-%dT%H:%M:%S").to_string()))
        .unwrap_or(Value::Null);
    row.insert("发布时间".to_string(), release_time);
    Value::Object(row)
}

#[derive(Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct TapTapRankQuery {
    symbol: Option<String>,
}

/// GET /alternative/alternative_game_hot_rank_taptap
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_game_hot_rank_taptap",
        tag = "ak",
        params(TapTapRankQuery),
        responses((status = 200, description = "TapTap 游戏榜单"))
    )
)]
pub async fn alternative_game_hot_rank_taptap(
    query: web::Query<TapTapRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.as_deref().unwrap_or("热玩榜");
    let rank_type = match symbol {
        "热玩榜" => "pop",
        "热门榜" => "hot",
        "新品榜" => "new",
        "预约榜" => "reserve",
        "热卖榜" => "sell",
        _ => {
            return Ok(error_response(
                actix_web::http::StatusCode::BAD_REQUEST,
                format!(
                    "symbol 仅支持 [\"热玩榜\", \"热门榜\", \"新品榜\", \"预约榜\", \"热卖榜\"], 当前传入: {symbol}"
                ),
            ))
        }
    };
    let client = match reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1")
        .default_headers({
            let mut headers = reqwest::header::HeaderMap::new();
            headers.insert(
                reqwest::header::REFERER,
                reqwest::header::HeaderValue::from_static("https://www.taptap.cn/"),
            );
            headers.insert(
                reqwest::header::ACCEPT,
                reqwest::header::HeaderValue::from_static("application/json, text/plain, */*"),
            );
            headers
        })
        .build()
    {
        Ok(client) => client,
        Err(err) => {
            return Ok(error_response(
                actix_web::http::StatusCode::BAD_GATEWAY,
                format!("构建 TapTap HTTP 客户端失败: {err}"),
            ))
        }
    };
    let result = async {
        let mut all_games = Vec::new();
        let mut expected_total = None;
        for page in 0..200 {
            let offset = page * 10;
            let response = client
                .get("https://www.taptap.cn/webapiv2/app-top/v2/hits")
                .query(&[
                    ("from", offset.to_string()),
                    ("limit", "10".to_string()),
                    ("type_name", rank_type.to_string()),
                    ("X-UA", TAPTAP_X_UA.to_string()),
                ])
                .send()
                .await
                .map_err(|err| format!("请求 TapTap 榜单失败: {err}"))?;
            if !response.status().is_success() {
                return Err(format!("TapTap 榜单接口返回 HTTP {}", response.status()));
            }
            let payload: Value = response
                .json()
                .await
                .map_err(|err| format!("解析 TapTap 榜单响应失败: {err}"))?;
            if payload["success"] != Value::Bool(true) {
                return Err(format!("TapTap 接口返回失败: {payload}"));
            }
            let data = &payload["data"];
            let page_rows = data["list"].as_array().cloned().unwrap_or_default();
            if expected_total.is_none() {
                expected_total = data["total"].as_u64().map(|value| value as usize);
            }
            if page_rows.is_empty() {
                break;
            }
            all_games.extend(page_rows);
            if expected_total.is_some_and(|total| all_games.len() >= total) {
                break;
            }
            if page < 199 {
                tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            }
        }
        let mut seen = std::collections::HashSet::new();
        let mut rows = Vec::new();
        for game in all_games {
            let id = nested(&game, &["app", "id"])
                .map(Value::to_string)
                .unwrap_or_default();
            if !seen.insert(id) {
                continue;
            }
            rows.push(taptap_game_row(&game, rows.len() + 1));
        }
        Ok::<_, String>(rows)
    }
    .await;
    match result {
        Ok(data) => Ok(ok(data)),
        Err(err) => Ok(error_response(
            actix_web::http::StatusCode::BAD_GATEWAY,
            err,
        )),
    }
}

fn table_rows(table: scraper::ElementRef<'_>) -> Vec<Vec<String>> {
    let row_selector = scraper::Selector::parse("tr").expect("valid tr selector");
    let cell_selector = scraper::Selector::parse("th, td").expect("valid cell selector");
    table
        .select(&row_selector)
        .map(|row| {
            row.select(&cell_selector)
                .flat_map(|cell| {
                    let text = cell.text().collect::<Vec<_>>().join(" ");
                    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    let colspan = cell
                        .value()
                        .attr("colspan")
                        .and_then(|value| value.parse::<usize>().ok())
                        .unwrap_or(1)
                        .min(20);
                    std::iter::repeat(text).take(colspan)
                })
                .collect()
        })
        .collect()
}

fn html_tables(html: &str) -> Vec<Vec<Vec<String>>> {
    let document = scraper::Html::parse_document(html);
    let selector = scraper::Selector::parse("table").expect("valid table selector");
    document.select(&selector).map(table_rows).collect()
}

fn parse_sunrise_city_list(html: &str) -> Result<Vec<String>, String> {
    let tables = html_tables(html);
    let first = tables
        .get(1)
        .ok_or_else(|| "timeanddate.com 城市页面缺少第二个表格".to_string())?;
    let second = tables
        .get(2)
        .ok_or_else(|| "timeanddate.com 城市页面缺少第三个表格".to_string())?;
    let mut cities = Vec::new();
    for (table, columns) in [(first, vec![0, 3, 6]), (second, vec![0, 1, 2, 3, 4])] {
        for row in table {
            for column in &columns {
                if let Some(city) = row.get(*column) {
                    let city = city.trim();
                    if !city.is_empty() && city != "-" && city.to_lowercase() != "city" {
                        cities.push(city.to_lowercase());
                    }
                }
            }
        }
    }
    Ok(cities)
}

async fn fetch_sunrise_city_list() -> Result<Vec<String>, String> {
    let client = client()?;
    let response = client
        .get("https://www.timeanddate.com/astronomy/china")
        .send()
        .await
        .map_err(|err| format!("请求 timeanddate.com 城市列表失败: {err}"))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|err| format!("读取 timeanddate.com 城市列表失败: {err}"))?;
    if status == reqwest::StatusCode::FORBIDDEN && text.contains("Just a moment") {
        return Err("timeanddate.com 启用了 Cloudflare 人机验证，拒绝了本次程序访问，日出日落数据暂时无法获取；可更换网络或通过代理后重试".to_string());
    }
    if !status.is_success() {
        return Err(format!("timeanddate.com 城市列表返回 HTTP {status}"));
    }
    parse_sunrise_city_list(&text)
}

/// GET /alternative/sunrise_city_list
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/sunrise_city_list",
        tag = "ak",
        responses(
            (status = 200, description = "支持查询日出日落数据的城市", body = crate::shared::dto::ApiResponse<Vec<String>>)
        )
    )
)]
pub async fn sunrise_city_list() -> Result<HttpResponse> {
    match fetch_sunrise_city_list().await {
        Ok(cities) => Ok(ok(cities)),
        Err(err) => Ok(upstream_response(err)),
    }
}

fn extract_month_data(html: &str) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let tables = html_tables(html);
    let table = tables
        .get(1)
        .ok_or_else(|| "timeanddate.com 日出日落页面缺少数据表".to_string())?;
    if table.len() < 4 {
        return Err("timeanddate.com 日出日落数据表结构不完整".to_string());
    }
    // The Python API reads this table with header=2.
    let headers = table[2].clone();
    if headers.is_empty() {
        return Err("timeanddate.com 日出日落数据表缺少列名".to_string());
    }
    let rows = table[3..table.len() - 1]
        .iter()
        .filter(|row| !row.is_empty())
        .cloned()
        .collect();
    Ok((headers, rows))
}

fn date_rows(
    headers: &[String],
    rows: &[Vec<String>],
    date: &str,
    daily: bool,
) -> Result<Vec<Value>, String> {
    let selected: Vec<&Vec<String>> = if daily {
        let day = &date[6..];
        rows.iter()
            .filter(|row| {
                row.first()
                    .map(|value| {
                        value.trim().trim_start_matches('0') == day.trim_start_matches('0')
                    })
                    .unwrap_or(false)
            })
            .collect()
    } else {
        rows.iter().collect()
    };
    Ok(selected
        .iter()
        .map(|row| {
            let mut object = Map::new();
            object.insert(
                "date".to_string(),
                Value::String(if daily {
                    format!("{}-{}-{}", &date[0..4], &date[4..6], &date[6..8])
                } else {
                    format!("{}-{}", &date[0..4], &date[4..6])
                }),
            );
            for (index, header) in headers.iter().enumerate() {
                if let Some(value) = row.get(index) {
                    let value = if index == 0 {
                        value
                            .parse::<i64>()
                            .map(|number| Value::Number(number.into()))
                            .unwrap_or_else(|_| Value::String(value.clone()))
                    } else {
                        Value::String(value.clone())
                    };
                    object.insert(header.clone(), value);
                }
            }
            Value::Object(object)
        })
        .collect())
}

async fn sunrise_for_city(date: &str, city: &str, daily: bool) -> Result<Vec<Value>, String> {
    // Validate the calendar date while accepting the Python API's YYYYMMDD input.
    NaiveDate::parse_from_str(date, "%Y%m%d")
        .map_err(|_| format!("date 应为有效的 YYYYMMDD 格式日期，收到 {date:?}"))?;
    let cities = fetch_sunrise_city_list().await?;
    if !cities.iter().any(|known| known == city) {
        return Err(format!(
            "没有城市 {city} 的日出日落数据，city 需为 timeanddate.com 上的英文小写城市名，如 \"beijing\"、\"shanghai\""
        ));
    }
    let url = format!(
        "https://www.timeanddate.com/sun/china/{city}?month={}&year={}",
        &date[4..6],
        &date[0..4]
    );
    let client = client()?;
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|err| format!("请求 timeanddate.com 日出日落数据失败: {err}"))?;
    let status = response.status();
    let html = response
        .text()
        .await
        .map_err(|err| format!("读取 timeanddate.com 日出日落响应失败: {err}"))?;
    if status == reqwest::StatusCode::FORBIDDEN && html.contains("Just a moment") {
        return Err("timeanddate.com 启用了 Cloudflare 人机验证，拒绝了本次程序访问，日出日落数据暂时无法获取；可更换网络或通过代理后重试".to_string());
    }
    if !status.is_success() {
        return Err(format!("timeanddate.com 日出日落接口返回 HTTP {status}"));
    }
    let (headers, rows) = extract_month_data(&html)?;
    date_rows(&headers, &rows, date, daily)
}

#[derive(Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct SunriseQuery {
    date: Option<String>,
    city: Option<String>,
}

fn sunrise_params(query: &SunriseQuery) -> Result<(String, String), HttpResponse> {
    let date = query.date.as_deref().unwrap_or("20240428");
    if date.len() != 8 || !date.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(error_response(
            actix_web::http::StatusCode::BAD_REQUEST,
            format!("date 应为 YYYYMMDD 格式的日期，如 '20240428'，收到 {date:?}"),
        ));
    }
    let city = query.city.as_deref().unwrap_or("beijing");
    Ok((date.to_string(), city.to_string()))
}

/// GET /alternative/alternative_sunrise_daily_tad
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_sunrise_daily_tad",
        tag = "ak",
        params(SunriseQuery),
        responses((status = 200, description = "指定日期的日出日落数据"))
    )
)]
pub async fn alternative_sunrise_daily_tad(
    query: web::Query<SunriseQuery>,
) -> Result<HttpResponse> {
    let (date, city) = match sunrise_params(&query) {
        Ok(params) => params,
        Err(response) => return Ok(response),
    };
    match sunrise_for_city(&date, &city, true).await {
        Ok(rows) => Ok(ok(rows)),
        Err(err) if err.starts_with("没有城市 ") => Ok(error_response(
            actix_web::http::StatusCode::BAD_REQUEST,
            err,
        )),
        Err(err) if err.starts_with("date 应为有效") => Ok(error_response(
            actix_web::http::StatusCode::BAD_REQUEST,
            err,
        )),
        Err(err) => Ok(upstream_response(err)),
    }
}

/// GET /alternative/alternative_sunrise_monthly_tad
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_sunrise_monthly_tad",
        tag = "ak",
        params(SunriseQuery),
        responses((status = 200, description = "指定月份的日出日落数据"))
    )
)]
pub async fn alternative_sunrise_monthly_tad(
    query: web::Query<SunriseQuery>,
) -> Result<HttpResponse> {
    let (date, city) = match sunrise_params(&query) {
        Ok(params) => params,
        Err(response) => return Ok(response),
    };
    match sunrise_for_city(&date, &city, false).await {
        Ok(rows) => Ok(ok(rows)),
        Err(err) if err.starts_with("没有城市 ") => Ok(error_response(
            actix_web::http::StatusCode::BAD_REQUEST,
            err,
        )),
        Err(err) if err.starts_with("date 应为有效") => Ok(error_response(
            actix_web::http::StatusCode::BAD_REQUEST,
            err,
        )),
        Err(err) => Ok(upstream_response(err)),
    }
}

const CCTV_PREFIXES: [&str; 4] = [
    "央视网消息(新闻联播)：",
    "央视网消息（新闻联播）：",
    "(新闻联播)：",
    "（新闻联播）：",
];

fn clean_cctv_title(title: &str) -> String {
    title
        .trim()
        .strip_prefix("[视频]")
        .unwrap_or(title.trim())
        .trim()
        .replace('\n', " ")
}

fn clean_cctv_content(content: &str) -> String {
    let mut content = content.trim();
    for prefix in CCTV_PREFIXES {
        if let Some(stripped) = content.strip_prefix(prefix) {
            content = stripped;
            break;
        }
    }
    content.trim().replace('\n', " ")
}

fn article_field<'a>(
    document: &'a scraper::Html,
    selectors: &[&str],
) -> Option<scraper::ElementRef<'a>> {
    selectors.iter().find_map(|selector| {
        scraper::Selector::parse(selector)
            .ok()
            .and_then(|selector| document.select(&selector).next())
    })
}

fn html_text(element: scraper::ElementRef<'_>) -> String {
    element
        .text()
        .collect::<Vec<_>>()
        .join("")
        .trim()
        .to_string()
}

fn validate_cctv_date(date: &str) -> Result<(), String> {
    if date.len() != 8 || !date.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!(
            "date 应为 YYYYMMDD 格式的日期，如 '20240424'，收到 {date:?}"
        ));
    }
    if date < "20160203" {
        return Err(format!(
            "央视网已无法获取 20160203 以前的新闻联播文字稿，收到 {date}"
        ));
    }
    Ok(())
}

async fn fetch_cctv_news(date: &str) -> Result<Vec<Value>, String> {
    let client = client()?;
    let listing_url = format!("https://tv.cctv.com/lm/xwlb/day/{date}.shtml");
    let listing = get_text(&client, &listing_url, "请求新闻联播目录失败").await?;
    let document = scraper::Html::parse_document(&listing);
    let li_selector =
        scraper::Selector::parse("li").map_err(|err| format!("构建目录选择器失败: {err}"))?;
    let anchor_selector =
        scraper::Selector::parse("a[href]").map_err(|err| format!("构建链接选择器失败: {err}"))?;
    let mut urls = Vec::new();
    for item in document.select(&li_selector).skip(1) {
        if let Some(anchor) = item.select(&anchor_selector).next() {
            if let Some(href) = anchor.value().attr("href") {
                urls.push(href.to_string());
            }
        }
    }

    let mut rows = Vec::new();
    let mut skipped = Vec::new();
    for page_url in &urls {
        let response = client
            .get(page_url)
            .send()
            .await
            .map_err(|err| format!("请求新闻联播文章 {page_url} 失败: {err}"))?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            skipped.push(page_url.clone());
            continue;
        }
        if !response.status().is_success() {
            return Err(format!(
                "新闻联播文章 {page_url} 返回 HTTP {}",
                response.status()
            ));
        }
        let html = response
            .text()
            .await
            .map_err(|err| format!("读取新闻联播文章 {page_url} 失败: {err}"))?;
        let article = scraper::Html::parse_document(&html);
        let title = article_field(&article, &["h3", "div.tit"]);
        let content = article_field(&article, &["div.cnt_bd", "div.content_area"]);
        match (title, content) {
            (Some(title), Some(content)) => rows.push(serde_json::json!({
                "date": date,
                "title": clean_cctv_title(&html_text(title)),
                "content": clean_cctv_content(&html_text(content))
            })),
            _ => skipped.push(page_url.clone()),
        }
    }
    if !urls.is_empty() && rows.is_empty() {
        return Err(format!(
            "{date} 的 {} 篇新闻联播文字稿都没能取到，页面结构可能已改变，如 {}",
            urls.len(),
            skipped.first().map(String::as_str).unwrap_or("")
        ));
    }
    Ok(rows)
}

#[derive(Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct CctvNewsQuery {
    date: Option<String>,
}

/// GET /alternative/alternative_news_cctv
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_news_cctv",
        tag = "ak",
        params(CctvNewsQuery),
        responses((status = 200, description = "新闻联播文字稿"))
    )
)]
pub async fn alternative_news_cctv(query: web::Query<CctvNewsQuery>) -> Result<HttpResponse> {
    let date = query.date.as_deref().unwrap_or("20240424").replace('-', "");
    if let Err(err) = validate_cctv_date(&date) {
        return Ok(error_response(
            actix_web::http::StatusCode::BAD_REQUEST,
            err,
        ));
    }
    match fetch_cctv_news(&date).await {
        Ok(rows) => Ok(ok(rows)),
        Err(err) => Ok(error_response(
            actix_web::http::StatusCode::BAD_GATEWAY,
            upstream_error(err),
        )),
    }
}

/// Register all miscellaneous alternative-data endpoints.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/alternative_weibo_stock_time_js",
        web::get().to(alternative_weibo_stock_time_js),
    )
    .route(
        "/alternative_weibo_stock_report_js",
        web::get().to(alternative_weibo_stock_report_js),
    )
    .route(
        "/alternative_nlp_answer",
        web::get().to(alternative_nlp_answer),
    )
    .route(
        "/alternative_game_hot_rank_taptap",
        web::get().to(alternative_game_hot_rank_taptap),
    )
    .route("/sunrise_city_list", web::get().to(sunrise_city_list))
    .route(
        "/alternative_sunrise_daily_tad",
        web::get().to(alternative_sunrise_daily_tad),
    )
    .route(
        "/alternative_sunrise_monthly_tad",
        web::get().to(alternative_sunrise_monthly_tad),
    )
    .route(
        "/alternative_news_cctv",
        web::get().to(alternative_news_cctv),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_cctv_date_range_and_format() {
        assert!(validate_cctv_date("20240424").is_ok());
        assert!(validate_cctv_date("20160202").is_err());
        assert!(validate_cctv_date("2024-04-24").is_err());
    }

    #[test]
    fn normalizes_taptap_numeric_fields_and_description() {
        let game = serde_json::json!({
            "app": {
                "id": "123",
                "title": " Game ",
                "icon": {"url": "https://example.test/icon.png"},
                "stat": {
                    "rating": {"score": "8.5"},
                    "hits_total": "1200",
                    "play_total": 900,
                    "review_count": "35",
                    "fans_count": 41
                },
                "description": {"text": "A<br /> game &amp; more"},
                "tags": [{"value": "RPG"}, {"value": "Adventure"}],
                "released_time": 1
            }
        });
        let row = taptap_game_row(&game, 1);
        assert_eq!(row["排名"], 1);
        assert_eq!(row["评分"], 8.5);
        assert_eq!(row["总点击量"], 1200);
        assert_eq!(row["简介"], "A\n game & more");
        assert_eq!(row["标签"], "RPG, Adventure");
        assert_eq!(row["发布时间"], "1970-01-01T00:00:01");
    }

    #[test]
    fn formats_sunrise_daily_and_monthly_dates() {
        let headers = vec!["Day".to_string(), "Sunrise".to_string()];
        let rows = vec![
            vec!["01".to_string(), "06:00".to_string()],
            vec!["02".to_string(), "06:01".to_string()],
        ];
        let daily = date_rows(&headers, &rows, "20240402", true).unwrap();
        assert_eq!(daily.len(), 1);
        assert_eq!(daily[0]["date"], "2024-04-02");
        assert_eq!(daily[0]["Day"], 2);
        let monthly = date_rows(&headers, &rows, "20240428", false).unwrap();
        assert_eq!(monthly.len(), 2);
        assert_eq!(monthly[0]["date"], "2024-04");
    }
}
