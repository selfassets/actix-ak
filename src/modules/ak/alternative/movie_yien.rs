//! 艺恩电影票房数据接口。

use actix_web::{web, HttpResponse, Result};
use chrono::{Datelike, Local, NaiveDate};
use serde::Deserialize;
use serde_json::{json, Number, Value};

use crate::shared::dto::ApiResponse;

const DAY_URL: &str = "https://ys.endata.cn/enlib-api/api/movie/getMovie_BoxOffice_Day_List.do";
const MONTH_URL: &str = "https://ys.endata.cn/enlib-api/api/movie/getMovie_BoxOffice_Month_List.do";
const YEAR_URL: &str = "https://ys.endata.cn/enlib-api/api/movie/getMovie_BoxOffice_Year_List.do";
const CINEMA_DAY_URL: &str =
    "https://ys.endata.cn/enlib-api/api/cinema/getcinemaboxoffice_day_list.do";
const MOVIE_REFERER: &str = "/BoxOffice/Movie";
const CINEMA_REFERER: &str = "/BoxOffice/Org";

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct DateQuery {
    date: Option<String>,
}

type ApiResult<T> = std::result::Result<T, String>;

fn recent_date(date: Option<&str>) -> ApiResult<String> {
    match date.filter(|date| !date.is_empty()) {
        Some(date) => parse_date(date).map(|date| date.format("%Y-%m-%d").to_string()),
        None => Ok((Local::now().date_naive() - chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string()),
    }
}

fn parse_date(date: &str) -> ApiResult<NaiveDate> {
    NaiveDate::parse_from_str(date, "%Y%m%d")
        .map_err(|err| format!("无效日期 {date}，应为 YYYYMMDD: {err}"))
}

fn year_from_date(date: &str) -> ApiResult<i32> {
    let year = date
        .chars()
        .take(4)
        .collect::<String>()
        .parse::<i32>()
        .map_err(|err| format!("无效年份参数 {date}: {err}"))?;
    if year < 1 {
        return Err(format!("无效年份参数 {date}"));
    }
    Ok(year)
}

fn random_token() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    format!("0.{:09}", nanos % 1_000_000_000)
}

fn endata_client() -> ApiResult<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/138.0.0.0 Safari/537.36",
        )
        .build()
        .map_err(|err| format!("构建艺恩 HTTP 客户端失败: {err}"))
}

async fn post_json(
    client: &reqwest::Client,
    url: &str,
    payload: &[(String, String)],
    referer_path: &str,
) -> ApiResult<Value> {
    let response = client
        .post(url)
        .header("Accept", "application/json, text/plain, */*")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("Origin", "https://ys.endata.cn")
        .header("Referer", format!("https://ys.endata.cn{referer_path}"))
        .form(payload)
        .send()
        .await
        .map_err(|err| format!("请求艺恩电影票房接口失败: {err}"))?;

    if !response.status().is_success() {
        return Err(format!(
            "艺恩电影票房接口返回状态码错误: {}",
            response.status()
        ));
    }

    let body: Value = response
        .json()
        .await
        .map_err(|err| format!("解析艺恩电影票房响应失败: {err}"))?;
    if body.get("status").and_then(Value::as_i64) != Some(1) {
        let mut message = body
            .get("des")
            .and_then(Value::as_str)
            .unwrap_or("艺恩接口返回异常")
            .to_string();
        if message == "没有权限" {
            message = "艺恩返回“没有权限”：日票房、影院日票房只能查询当天及前 2 天的数据，更早的日期需要登录艺恩账号，请改用最近的日期".to_string();
        }
        return Err(message);
    }
    Ok(body)
}

fn form_payload(entries: &[(&str, String)]) -> Vec<(String, String)> {
    let mut payload = vec![("r".to_string(), random_token())];
    payload.extend(
        entries
            .iter()
            .map(|(key, value)| ((*key).to_string(), value.clone())),
    );
    payload
}

async fn fetch_pages(
    url: &str,
    payload: Vec<(String, String)>,
    referer_path: &str,
) -> ApiResult<Vec<Value>> {
    let client = endata_client()?;
    let first = post_json(&client, url, &payload, referer_path).await?;
    let mut rows = table_rows(&first)?;
    let total_pages = first
        .get("data")
        .and_then(|data| data.get("table2"))
        .and_then(Value::as_array)
        .and_then(|table| table.first())
        .map(|row| {
            row.get("TotalPage")
                .and_then(Value::as_u64)
                .ok_or_else(|| "艺恩分页响应缺少有效的 TotalPage".to_string())
        })
        .transpose()?
        .unwrap_or(1);

    for page in 2..=total_pages {
        let mut page_payload = payload.clone();
        set_payload(&mut page_payload, "pageindex", page.to_string());
        set_payload(&mut page_payload, "r", random_token());
        let response = post_json(&client, url, &page_payload, referer_path).await?;
        rows.extend(table_rows(&response)?);
    }
    Ok(rows)
}

async fn fetch_single_page(
    url: &str,
    payload: Vec<(String, String)>,
    referer_path: &str,
) -> ApiResult<Vec<Value>> {
    let client = endata_client()?;
    let response = post_json(&client, url, &payload, referer_path).await?;
    table_rows(&response)
}

fn table_rows(response: &Value) -> ApiResult<Vec<Value>> {
    let Some(data) = response.get("data") else {
        return Err("艺恩响应缺少 data 字段".to_string());
    };
    match data.get("table1") {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(rows)) => Ok(rows.clone()),
        _ => Err("艺恩响应中的 table1 不是数组".to_string()),
    }
}

fn set_payload(payload: &mut [(String, String)], key: &str, value: String) {
    if let Some((_, old_value)) = payload.iter_mut().find(|(old_key, _)| old_key == key) {
        *old_value = value;
    }
}

fn required_field<'a>(row: &'a Value, field: &str) -> ApiResult<&'a Value> {
    row.get(field)
        .ok_or_else(|| format!("艺恩数据行缺少字段 {field}"))
}

fn numeric(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str()?.trim().parse().ok())
}

fn numeric_value(value: &Value) -> Value {
    match value {
        Value::Number(number) => Value::Number(number.clone()),
        Value::String(text) => {
            if let Ok(number) = text.trim().parse::<i64>() {
                Value::Number(Number::from(number))
            } else if let Ok(number) = text.trim().parse::<u64>() {
                Value::Number(Number::from(number))
            } else {
                text.trim()
                    .parse::<f64>()
                    .ok()
                    .and_then(Number::from_f64)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            }
        }
        _ => Value::Null,
    }
}

fn scaled_number(value: &Value, scale: f64) -> Value {
    numeric(value)
        .and_then(|number| Number::from_f64(number / scale))
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

fn integer_value(value: &Value) -> Value {
    numeric(value)
        .filter(|number| number.is_finite() && number.fract() == 0.0)
        .and_then(|number| Number::from_i128(number as i128))
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

fn date_value(value: &Value) -> Value {
    let text = match value {
        Value::String(text) => text.as_str(),
        Value::Null => return Value::Null,
        other => return Value::String(other.to_string()),
    };
    let parsed = NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .or_else(|_| NaiveDate::parse_from_str(text, "%Y/%m/%d"))
        .or_else(|_| NaiveDate::parse_from_str(text.get(..10).unwrap_or(text), "%Y-%m-%d"));
    parsed
        .map(|date| Value::String(date.format("%Y-%m-%d").to_string()))
        .unwrap_or(Value::Null)
}

fn string_without_spaces(value: &Value) -> Value {
    match value {
        Value::Null => Value::Null,
        Value::String(text) => Value::String(text.replace(' ', "")),
        other => Value::String(other.to_string().replace(' ', "")),
    }
}

fn row_value(row: &Value, field: &str) -> ApiResult<Value> {
    Ok(required_field(row, field)?.clone())
}

fn make_row(fields: Vec<(&str, Value)>) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_string(), value))
            .collect(),
    )
}

fn sort_by_rank(rows: &mut [Value]) {
    rows.sort_by(|left, right| {
        let left_rank = left.get("排序").and_then(numeric);
        let right_rank = right.get("排序").and_then(numeric);
        match (left_rank, right_rank) {
            (Some(left), Some(right)) => left.total_cmp(&right),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    });
}

async fn realtime_data() -> ApiResult<Vec<Value>> {
    let today = Local::now().date_naive().format("%Y-%m-%d").to_string();
    let payload = form_payload(&[
        ("datetype", "Day".to_string()),
        ("date", today.clone()),
        ("sdate", today.clone()),
        ("edate", today),
        ("bserviceprice", "1".to_string()),
        (
            "columnslist",
            "100,102,103,119,105,107,109,106,112,129,142,143,163,164,165".to_string(),
        ),
        ("pageindex", "1".to_string()),
        ("pagesize", "20".to_string()),
        ("order", "103".to_string()),
        ("ordertype", "desc".to_string()),
    ]);
    let source = fetch_pages(DAY_URL, payload, MOVIE_REFERER).await?;
    transform_realtime(source)
}

fn transform_realtime(source: Vec<Value>) -> ApiResult<Vec<Value>> {
    let mut rows = source
        .iter()
        .map(|row| {
            Ok(make_row(vec![
                ("排序", integer_value(required_field(row, "Irank")?)),
                ("影片名称", row_value(row, "MovieName")?),
                (
                    "实时票房",
                    scaled_number(required_field(row, "BoxOffice")?, 10_000.0),
                ),
                (
                    "票房占比",
                    numeric_value(required_field(row, "BoxOfficePercent")?),
                ),
                (
                    "上映天数",
                    integer_value(required_field(row, "ReleaseDay")?),
                ),
                (
                    "累计票房",
                    scaled_number(required_field(row, "TotalBoxOffice")?, 10_000.0),
                ),
            ]))
        })
        .collect::<ApiResult<Vec<_>>>()?;
    sort_by_rank(&mut rows);
    Ok(rows)
}

async fn daily_data(date: Option<&str>) -> ApiResult<Vec<Value>> {
    let date = recent_date(date)?;
    let payload = form_payload(&[
        ("datetype", "Day".to_string()),
        ("date", date.clone()),
        ("sdate", date.clone()),
        ("edate", date),
        ("bserviceprice", "1".to_string()),
        (
            "columnslist",
            "100,102,103,146,105,111,113,112,119".to_string(),
        ),
        ("pageindex", "1".to_string()),
        ("pagesize", "500".to_string()),
        ("order", "103".to_string()),
        ("ordertype", "desc".to_string()),
    ]);
    let source = fetch_pages(DAY_URL, payload, MOVIE_REFERER).await?;
    transform_daily(source)
}

fn transform_daily(source: Vec<Value>) -> ApiResult<Vec<Value>> {
    let mut rows = source
        .iter()
        .map(|row| {
            Ok(make_row(vec![
                ("排序", integer_value(required_field(row, "Irank")?)),
                ("影片名称", row_value(row, "MovieName")?),
                (
                    "单日票房",
                    scaled_number(required_field(row, "BoxOffice")?, 10_000.0),
                ),
                (
                    "环比变化",
                    numeric_value(required_field(row, "BoxOfficeMoM")?),
                ),
                (
                    "累计票房",
                    scaled_number(required_field(row, "TotalBoxOffice")?, 10_000.0),
                ),
                (
                    "平均票价",
                    numeric_value(required_field(row, "AvgBoxOffice")?),
                ),
                (
                    "场均人次",
                    numeric_value(required_field(row, "AvgShowAudienceCount")?),
                ),
                ("口碑指数", Value::Null),
                (
                    "上映天数",
                    integer_value(required_field(row, "ReleaseDay")?),
                ),
            ]))
        })
        .collect::<ApiResult<Vec<_>>>()?;
    sort_by_rank(&mut rows);
    Ok(rows)
}

async fn monthly_data(date: &str) -> ApiResult<Vec<Value>> {
    let parsed = parse_date(date)?;
    let month_start = parsed.with_day(1).expect("first day is always valid");
    let month_end = if parsed.month() == 12 {
        NaiveDate::from_ymd_opt(parsed.year() + 1, 1, 1).expect("next year is valid")
            - chrono::Duration::days(1)
    } else {
        NaiveDate::from_ymd_opt(parsed.year(), parsed.month() + 1, 1).expect("next month is valid")
            - chrono::Duration::days(1)
    };
    let month_id = i64::from(parsed.month()) + (i64::from(parsed.year()) - 2026) * 12 + 240;
    let start = month_start.format("%Y-%m-%d").to_string();
    let end = month_end.format("%Y-%m-%d").to_string();
    let month_id = month_id.to_string();
    let payload = form_payload(&[
        ("datetype", "Month".to_string()),
        ("date", format!("{start},{end}")),
        ("sdate", start),
        ("edate", end),
        ("dateid", month_id.clone()),
        ("sdateid", month_id.clone()),
        ("edateid", month_id),
        ("bserviceprice", "1".to_string()),
        ("columnslist", "100,101,102,105,109,110,130,131".to_string()),
        ("pageindex", "1".to_string()),
        ("pagesize", "500".to_string()),
        ("order", "102".to_string()),
        ("ordertype", "desc".to_string()),
    ]);
    let source = fetch_pages(MONTH_URL, payload, MOVIE_REFERER).await?;
    transform_monthly(source)
}

fn transform_monthly(source: Vec<Value>) -> ApiResult<Vec<Value>> {
    let mut rows = source
        .iter()
        .map(|row| {
            Ok(make_row(vec![
                ("排序", integer_value(required_field(row, "Irank")?)),
                ("影片名称", row_value(row, "MovieName")?),
                (
                    "单月票房",
                    scaled_number(required_field(row, "BoxOffice")?, 10_000.0),
                ),
                (
                    "月度占比",
                    numeric_value(required_field(row, "BoxOfficePercent")?),
                ),
                (
                    "平均票价",
                    numeric_value(required_field(row, "AvgBoxOffice")?),
                ),
                (
                    "场均人次",
                    numeric_value(required_field(row, "AvgShowAudienceCount")?),
                ),
                ("上映日期", date_value(required_field(row, "ReleaseDate")?)),
                ("口碑指数", Value::Null),
                (
                    "月内天数",
                    numeric_value(required_field(row, "ReleaseDay")?),
                ),
            ]))
        })
        .collect::<ApiResult<Vec<_>>>()?;
    sort_by_rank(&mut rows);
    Ok(rows)
}

async fn yearly_data(date: &str, first_week: bool) -> ApiResult<Vec<Value>> {
    let year = year_from_date(date)?;
    let start = format!("{year}-01-01");
    let end = format!("{year}-12-31");
    let (columns, order) = if first_week {
        ("100,101,108,118,119,106,109,107", "118")
    } else {
        ("100,101,108,115,105,106,109,107", "115")
    };
    let payload = form_payload(&[
        ("datetype", "Year".to_string()),
        ("date", format!("{start},{end}")),
        ("sdate", start),
        ("edate", end),
        ("dateid", year.to_string()),
        ("sdateid", year.to_string()),
        ("edateid", year.to_string()),
        ("bserviceprice", "1".to_string()),
        ("columnslist", columns.to_string()),
        ("pageindex", "1".to_string()),
        ("pagesize", "500".to_string()),
        ("order", order.to_string()),
        ("ordertype", "desc".to_string()),
    ]);
    let source = fetch_pages(YEAR_URL, payload, MOVIE_REFERER).await?;
    if first_week {
        transform_yearly_first_week(source)
    } else {
        transform_yearly(source)
    }
}

fn transform_yearly(source: Vec<Value>) -> ApiResult<Vec<Value>> {
    let mut rows = source
        .iter()
        .map(|row| {
            Ok(make_row(vec![
                ("排序", integer_value(required_field(row, "Irank")?)),
                ("影片名称", row_value(row, "MovieName")?),
                ("类型", row_value(row, "GenreMain")?),
                (
                    "总票房",
                    scaled_number(required_field(row, "TotalBoxOffice")?, 10_000.0),
                ),
                (
                    "平均票价",
                    numeric_value(required_field(row, "AvgBoxOffice")?),
                ),
                (
                    "场均人次",
                    numeric_value(required_field(row, "AvgShowAudienceCount")?),
                ),
                (
                    "国家及地区",
                    string_without_spaces(required_field(row, "Country")?),
                ),
                ("上映日期", date_value(required_field(row, "ReleaseDate")?)),
            ]))
        })
        .collect::<ApiResult<Vec<_>>>()?;
    sort_by_rank(&mut rows);
    Ok(rows)
}

fn first_week_days(value: &Value) -> Value {
    let Value::String(text) = value else {
        return Value::Null;
    };
    let Some(date) = NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .ok()
        .or_else(|| NaiveDate::parse_from_str(text.get(..10).unwrap_or(text), "%Y-%m-%d").ok())
    else {
        return Value::Null;
    };
    json!(7 - date.weekday().num_days_from_monday())
}

fn transform_yearly_first_week(source: Vec<Value>) -> ApiResult<Vec<Value>> {
    let mut rows = source
        .iter()
        .map(|row| {
            let release_date = date_value(required_field(row, "ReleaseDate")?);
            Ok(make_row(vec![
                ("排序", integer_value(required_field(row, "Irank")?)),
                ("影片名称", row_value(row, "MovieName")?),
                ("类型", row_value(row, "GenreMain")?),
                (
                    "首周票房",
                    scaled_number(required_field(row, "WeekBoxOffice")?, 10_000.0),
                ),
                (
                    "占总票房比重",
                    numeric_value(required_field(row, "WeekBoxPercent")?),
                ),
                (
                    "场均人次",
                    numeric_value(required_field(row, "AvgShowAudienceCount")?),
                ),
                (
                    "国家及地区",
                    string_without_spaces(required_field(row, "Country")?),
                ),
                ("上映日期", release_date.clone()),
                ("首周天数", first_week_days(&release_date)),
            ]))
        })
        .collect::<ApiResult<Vec<_>>>()?;
    sort_by_rank(&mut rows);
    Ok(rows)
}

async fn cinema_daily_data(date: Option<&str>) -> ApiResult<Vec<Value>> {
    let date = recent_date(date)?;
    let payload = form_payload(&[
        ("bserviceprice", "0".to_string()),
        ("datetype", "Day".to_string()),
        ("date", date.clone()),
        ("sdate", date.clone()),
        ("edate", date),
        ("citylevel", "".to_string()),
        ("lineid", "".to_string()),
        ("columnslist", "100,101,102,103,109,108,117".to_string()),
        ("pageindex", "1".to_string()),
        ("pagesize", "100".to_string()),
        ("order", "102".to_string()),
        ("ordertype", "desc".to_string()),
    ]);
    let source = fetch_single_page(CINEMA_DAY_URL, payload, CINEMA_REFERER).await?;
    transform_cinema_daily(source)
}

fn transform_cinema_daily(source: Vec<Value>) -> ApiResult<Vec<Value>> {
    let mut rows = source
        .iter()
        .map(|row| {
            Ok(make_row(vec![
                ("排序", integer_value(required_field(row, "Irank")?)),
                ("影院名称", row_value(row, "CinemaName")?),
                ("单日票房", numeric_value(required_field(row, "BoxOffice")?)),
                ("单日场次", integer_value(required_field(row, "ShowCount")?)),
                (
                    "场均人次",
                    numeric_value(required_field(row, "AvgShowAudienceCount")?),
                ),
                (
                    "场均票价",
                    numeric_value(required_field(row, "AvgBoxOffice")?),
                ),
                ("上座率", numeric_value(required_field(row, "Attendance")?)),
            ]))
        })
        .collect::<ApiResult<Vec<_>>>()?;
    sort_by_rank(&mut rows);
    Ok(rows)
}

fn respond(data: ApiResult<Vec<Value>>) -> Result<HttpResponse> {
    match data {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_movie_boxoffice_realtime_yien",
        tag = "alternative",
        responses(
            (status = 200, description = "成功获取电影实时票房")
        )
    )
)]
pub async fn get_movie_boxoffice_realtime_yien() -> Result<HttpResponse> {
    respond(realtime_data().await)
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_movie_boxoffice_daily_yien",
        tag = "alternative",
        params(DateQuery),
        responses(
            (status = 200, description = "成功获取电影单日票房")
        )
    )
)]
pub async fn get_movie_boxoffice_daily_yien(query: web::Query<DateQuery>) -> Result<HttpResponse> {
    respond(daily_data(query.date.as_deref()).await)
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_movie_boxoffice_monthly_yien",
        tag = "alternative",
        params(DateQuery),
        responses(
            (status = 200, description = "成功获取电影单月票房")
        )
    )
)]
pub async fn get_movie_boxoffice_monthly_yien(
    query: web::Query<DateQuery>,
) -> Result<HttpResponse> {
    respond(monthly_data(query.date.as_deref().unwrap_or("20240218")).await)
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_movie_boxoffice_yearly_yien",
        tag = "alternative",
        params(DateQuery),
        responses(
            (status = 200, description = "成功获取电影年度票房")
        )
    )
)]
pub async fn get_movie_boxoffice_yearly_yien(query: web::Query<DateQuery>) -> Result<HttpResponse> {
    respond(yearly_data(query.date.as_deref().unwrap_or("20240218"), false).await)
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_movie_boxoffice_yearly_first_week_yien",
        tag = "alternative",
        params(DateQuery),
        responses(
            (status = 200, description = "成功获取电影年度首周票房")
        )
    )
)]
pub async fn get_movie_boxoffice_yearly_first_week_yien(
    query: web::Query<DateQuery>,
) -> Result<HttpResponse> {
    respond(yearly_data(query.date.as_deref().unwrap_or("20261113"), true).await)
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_movie_boxoffice_cinema_daily_yien",
        tag = "alternative",
        params(DateQuery),
        responses(
            (status = 200, description = "成功获取影院单日票房排行")
        )
    )
)]
pub async fn get_movie_boxoffice_cinema_daily_yien(
    query: web::Query<DateQuery>,
) -> Result<HttpResponse> {
    respond(cinema_daily_data(query.date.as_deref()).await)
}

/// 注册艺恩电影票房数据端点（`/alternative` scope）。
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/alternative_movie_boxoffice_realtime_yien",
        web::get().to(get_movie_boxoffice_realtime_yien),
    )
    .route(
        "/alternative_movie_boxoffice_daily_yien",
        web::get().to(get_movie_boxoffice_daily_yien),
    )
    .route(
        "/alternative_movie_boxoffice_monthly_yien",
        web::get().to(get_movie_boxoffice_monthly_yien),
    )
    .route(
        "/alternative_movie_boxoffice_yearly_yien",
        web::get().to(get_movie_boxoffice_yearly_yien),
    )
    .route(
        "/alternative_movie_boxoffice_yearly_first_week_yien",
        web::get().to(get_movie_boxoffice_yearly_first_week_yien),
    )
    .route(
        "/alternative_movie_boxoffice_cinema_daily_yien",
        web::get().to(get_movie_boxoffice_cinema_daily_yien),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transforms_and_orders_daily_rows() {
        let source = vec![
            json!({
                "Irank": 2,
                "MovieName": "乙",
                "BoxOffice": 12500,
                "BoxOfficeMoM": -2.5,
                "TotalBoxOffice": 98765,
                "AvgBoxOffice": 42,
                "AvgShowAudienceCount": 18,
                "ReleaseDay": 3
            }),
            json!({
                "Irank": 1,
                "MovieName": "甲",
                "BoxOffice": "25000",
                "BoxOfficeMoM": "4.2",
                "TotalBoxOffice": 100000,
                "AvgBoxOffice": 40,
                "AvgShowAudienceCount": 20,
                "ReleaseDay": 4
            }),
        ];
        let rows = transform_daily(source).unwrap();
        assert_eq!(rows[0]["排序"], 1);
        assert_eq!(rows[0]["单日票房"], 2.5);
        assert_eq!(rows[0]["口碑指数"], Value::Null);
        assert_eq!(rows[1]["累计票房"], 9.8765);
    }

    #[test]
    fn yearly_first_week_uses_days_remaining_in_release_week() {
        let rows = transform_yearly_first_week(vec![json!({
            "Irank": 1,
            "MovieName": "电影",
            "GenreMain": "剧情",
            "WeekBoxOffice": 20000,
            "WeekBoxPercent": 12.5,
            "AvgShowAudienceCount": 20,
            "Country": "中国, 美国",
            "ReleaseDate": "2024-02-20"
        })])
        .unwrap();
        assert_eq!(rows[0]["首周天数"], 6);
        assert_eq!(rows[0]["国家及地区"], "中国,美国");
        assert_eq!(rows[0]["首周票房"], 2.0);
    }

    #[test]
    fn default_and_explicit_daily_dates_follow_upstream_rules() {
        assert!(recent_date(None).unwrap().len() == 10);
        assert_eq!(recent_date(Some("20240218")).unwrap(), "2024-02-18");
        assert!(recent_date(Some("2024-02-18")).is_err());
        assert_eq!(year_from_date("20240218").unwrap(), 2024);
    }
}
