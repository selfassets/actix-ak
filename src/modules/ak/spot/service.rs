use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use reqwest::{Client, Response};
use scraper::{Html, Selector};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

const SGE_BASE_URL: &str = "https://www.sge.com.cn";
const SOOZHU_URL: &str = "https://www.soozhu.com/price/data/center/";
const QH_PAGE_URL: &str = "https://www.99qh.com/data/spotTrend";
const QH_TOKEN_URL: &str = "https://centerapi.fx168api.com/app/common/v.js";
const QH_SPOT_URL: &str = "https://centerapi.fx168api.com/app/qh/api/spot/trend";

const SGE_SYMBOLS: &[&str] = &[
    "Au99.99", "Au99.95", "Au100g", "Pt99.95", "Ag(T+D)", "Au(T+D)", "mAu(T+D)", "Au(T+N1)",
    "Au(T+N2)", "Ag99.99", "iAu99.99", "Au99.5", "iAu100g", "iAu99.5", "PGC30g", "NYAuTN06",
    "NYAuTN12",
];

#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct SpotQuery {
    /// 品种或商品名称；默认值依接口而异。
    pub symbol: Option<String>,
}

#[derive(Debug)]
struct QhProduct {
    exchange: String,
    name: String,
    product_id: i64,
}

pub fn is_supported(function: &str) -> bool {
    matches!(
        function,
        "spot_sge_report_js"
            | "spot_price_table_qh"
            | "spot_price_qh"
            | "spot_symbol_table_sge"
            | "spot_realtime_sge"
            | "spot_hist_sge"
            | "spot_golden_benchmark_sge"
            | "spot_silver_benchmark_sge"
            | "spot_hog_soozhu"
            | "spot_hog_year_trend_soozhu"
            | "spot_hog_lean_price_soozhu"
            | "spot_hog_three_way_soozhu"
            | "spot_hog_crossbred_soozhu"
            | "spot_corn_price_soozhu"
            | "spot_soybean_price_soozhu"
            | "spot_mixed_feed_soozhu"
    )
}

pub async fn dispatch(function: &str, query: SpotQuery) -> Result<Value, String> {
    match function {
        "spot_sge_report_js" => fetch_sge_report().await,
        "spot_price_table_qh" => {
            let products = fetch_qh_products().await?;
            Ok(Value::Array(
                products
                    .into_iter()
                    .map(|product| {
                        json!({
                            "交易所名称": product.exchange,
                            "品种名称": product.name
                        })
                    })
                    .collect(),
            ))
        }
        "spot_price_qh" => fetch_qh_spot(query.symbol.as_deref().unwrap_or("螺纹钢")).await,
        "spot_symbol_table_sge" => Ok(spot_symbol_table()),
        "spot_realtime_sge" => {
            fetch_sge_realtime(query.symbol.as_deref().unwrap_or("Au99.99")).await
        }
        "spot_hist_sge" => fetch_sge_history(query.symbol.as_deref().unwrap_or("Au99.99")).await,
        "spot_golden_benchmark_sge" => fetch_sge_benchmark("DayilyJzj").await,
        "spot_silver_benchmark_sge" => fetch_sge_benchmark("DayilyShsilverJzj").await,
        "spot_hog_soozhu" => {
            let data = fetch_soozhu_data("mapdata", None).await?;
            parse_soozhu_rank(&data)
        }
        "spot_hog_year_trend_soozhu" => {
            let data = fetch_soozhu_data("yeartrend", None).await?;
            parse_soozhu_series(&data, "nationlist")
        }
        "spot_hog_lean_price_soozhu" => fetch_soozhu_series("", "datalist").await,
        "spot_hog_three_way_soozhu" => fetch_soozhu_series("4", "datalist").await,
        "spot_hog_crossbred_soozhu" => fetch_soozhu_series("6", "datalist").await,
        "spot_corn_price_soozhu" => fetch_soozhu_series("8", "datalist").await,
        "spot_soybean_price_soozhu" => fetch_soozhu_series("9", "datalist").await,
        "spot_mixed_feed_soozhu" => fetch_soozhu_series("11", "datalist").await,
        _ => Err(format!("不支持的 AkShare Spot 接口: {function}")),
    }
}

fn client(timeout_seconds: u64) -> Result<Client, String> {
    Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .timeout(std::time::Duration::from_secs(timeout_seconds))
        .build()
        .map_err(|error| format!("构建现货数据 HTTP 客户端失败: {error}"))
}

async fn response_json(response: Response, source: &str) -> Result<Value, String> {
    if !response.status().is_success() {
        return Err(format!("{source} HTTP 状态码: {}", response.status()));
    }
    response
        .json()
        .await
        .map_err(|error| format!("解析 {source} JSON 失败: {error}"))
}

fn sge_headers(referer: &str) -> Result<reqwest::header::HeaderMap, String> {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::ACCEPT,
        reqwest::header::HeaderValue::from_static("application/json, text/javascript, */*; q=0.01"),
    );
    headers.insert(
        reqwest::header::ORIGIN,
        reqwest::header::HeaderValue::from_static(SGE_BASE_URL),
    );
    headers.insert(
        reqwest::header::REFERER,
        reqwest::header::HeaderValue::try_from(referer)
            .map_err(|error| format!("构建上金所 Referer 标头失败: {error}"))?,
    );
    headers.insert(
        reqwest::header::HeaderName::from_static("x-requested-with"),
        reqwest::header::HeaderValue::from_static("XMLHttpRequest"),
    );
    Ok(headers)
}

fn spot_symbol_table() -> Value {
    Value::Array(
        SGE_SYMBOLS
            .iter()
            .enumerate()
            .map(|(index, symbol)| json!({"序号": index + 1, "品种": symbol}))
            .collect(),
    )
}

async fn fetch_sge_realtime(symbol: &str) -> Result<Value, String> {
    let url = format!("{SGE_BASE_URL}/graph/quotations");
    let response = client(30)?
        .get(url)
        .query(&[("instid", symbol)])
        .headers(sge_headers("https://www.sge.com.cn/")?)
        .send()
        .await
        .map_err(|error| format!("请求上金所实时行情失败: {error}"))?;
    let data = response_json(response, "上金所实时行情").await?;
    parse_sge_realtime(&data, symbol)
}

fn parse_sge_realtime(data: &Value, symbol: &str) -> Result<Value, String> {
    let times = data["times"]
        .as_array()
        .ok_or_else(|| "上金所实时行情缺少 times 数组".to_string())?;
    let prices = data["data"]
        .as_array()
        .ok_or_else(|| "上金所实时行情缺少 data 数组".to_string())?;
    if times.len() != prices.len() {
        return Err("上金所实时行情时间与价格数量不一致".to_string());
    }
    let update = data["delaystr"]
        .as_str()
        .and_then(|value| value.split_whitespace().last())
        .ok_or_else(|| "上金所实时行情缺少更新时间".to_string())?;
    let update_time = NaiveTime::parse_from_str(update, "%H:%M:%S")
        .or_else(|_| NaiveTime::parse_from_str(update, "%H:%M"))
        .map_err(|error| format!("解析上金所更新时间失败: {error}"))?;
    let update_label = data["delaystr"].as_str().unwrap_or(update);
    let mut result = Vec::new();
    for (time, price) in times.iter().zip(prices) {
        let Some(time) = time.as_str() else {
            continue;
        };
        let parsed_time = NaiveTime::parse_from_str(time, "%H:%M")
            .map_err(|error| format!("解析上金所行情时间 {time:?} 失败: {error}"))?;
        if parsed_time >= update_time {
            continue;
        }
        result.push((
            parsed_time,
            json!({
                "品种": symbol,
                "时间": parsed_time.format("%H:%M:%S").to_string(),
                "现价": numeric_value(price),
                "更新时间": update_label
            }),
        ));
    }
    result.sort_by_key(|(time, _)| *time);
    Ok(Value::Array(
        result.into_iter().map(|(_, item)| item).collect(),
    ))
}

async fn fetch_sge_history(symbol: &str) -> Result<Value, String> {
    let url = format!("{SGE_BASE_URL}/graph/Dailyhq");
    let response = client(30)?
        .post(url)
        .headers(sge_headers("https://www.sge.com.cn/sjzx/mrhq")?)
        .form(&[("instid", symbol)])
        .send()
        .await
        .map_err(|error| format!("请求上金所历史行情失败: {error}"))?;
    let data = response_json(response, "上金所历史行情").await?;
    parse_sge_history(&data)
}

fn parse_sge_history(data: &Value) -> Result<Value, String> {
    let rows = data["time"]
        .as_array()
        .ok_or_else(|| "上金所历史行情缺少 time 数组".to_string())?;
    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        let fields = row
            .as_array()
            .ok_or_else(|| "上金所历史行情存在非数组数据行".to_string())?;
        if fields.len() < 5 {
            return Err("上金所历史行情数据列数不足".to_string());
        }
        result.push(json!({
            "date": date_value(&fields[0]),
            "open": numeric_value(&fields[1]),
            "close": numeric_value(&fields[2]),
            "low": numeric_value(&fields[3]),
            "high": numeric_value(&fields[4])
        }));
    }
    Ok(Value::Array(result))
}

async fn fetch_sge_benchmark(endpoint: &str) -> Result<Value, String> {
    let url = format!("{SGE_BASE_URL}/graph/{endpoint}");
    let response = client(30)?
        .post(url)
        .headers(sge_headers("https://www.sge.com.cn/sjzx/jzj")?)
        .send()
        .await
        .map_err(|error| format!("请求上金所基准价失败: {error}"))?;
    let data = response_json(response, "上金所基准价").await?;
    parse_sge_benchmark(&data)
}

fn parse_sge_benchmark(data: &Value) -> Result<Value, String> {
    let morning = data["zp"]
        .as_array()
        .ok_or_else(|| "上金所基准价缺少 zp 数组".to_string())?;
    let evening = data["wp"]
        .as_array()
        .ok_or_else(|| "上金所基准价缺少 wp 数组".to_string())?;
    if morning.len() != evening.len() {
        return Err("上金所早晚盘基准价数据条数不一致".to_string());
    }
    let mut result = Vec::with_capacity(evening.len());
    for (morning_row, evening_row) in morning.iter().zip(evening) {
        let morning_row = benchmark_row(morning_row)?;
        let evening_row = benchmark_row(evening_row)?;
        if morning_row.0 != evening_row.0 {
            return Err("上金所早晚盘基准价日期未对齐".to_string());
        }
        result.push(json!({
            "交易时间": evening_row.0,
            "晚盘价": evening_row.1,
            "早盘价": morning_row.1
        }));
    }
    Ok(Value::Array(result))
}

fn benchmark_row(row: &Value) -> Result<(String, Value), String> {
    let fields = row
        .as_array()
        .ok_or_else(|| "上金所基准价存在非数组数据行".to_string())?;
    if fields.len() < 2 {
        return Err("上金所基准价数据列数不足".to_string());
    }
    let timestamp = fields[0]
        .as_i64()
        .or_else(|| fields[0].as_f64().map(|value| value as i64))
        .ok_or_else(|| "上金所基准价时间戳无效".to_string())?;
    let date = DateTime::<Utc>::from_timestamp_millis(timestamp)
        .ok_or_else(|| "上金所基准价时间戳超出范围".to_string())?
        .date_naive()
        .format("%Y-%m-%d")
        .to_string();
    Ok((date, numeric_value(&fields[1])))
}

async fn fetch_sge_report() -> Result<Value, String> {
    let client = client(45)?;
    let url = "https://cdn.jin10.com/data_center/reports/sge.json";
    let now = Utc::now().timestamp_millis().to_string();
    let response = client
        .get(url)
        .query(&[("_", now)])
        .send()
        .await
        .map_err(|error| format!("请求金十上金所报告失败: {error}"))?;
    let data = response_json(response, "金十上金所报告").await?;
    parse_sge_report(&data)
}

fn parse_sge_report(data: &Value) -> Result<Value, String> {
    const COLUMNS: [&str; 13] = [
        "商品",
        "开盘价",
        "最高价",
        "最低价",
        "收盘价",
        "涨跌",
        "涨跌幅",
        "加权平均价",
        "成交量",
        "成交金额",
        "持仓量",
        "交收方向",
        "交收量",
    ];
    let dates = data["values"]
        .as_object()
        .ok_or_else(|| "金十上金所报告缺少 values 字典".to_string())?;
    let mut result = Vec::new();
    for (date, rows) in dates {
        let normalized_date = parse_date(date)
            .ok_or_else(|| format!("金十上金所报告日期无效: {date}"))?
            .format("%Y-%m-%d")
            .to_string();
        let rows = rows
            .as_array()
            .ok_or_else(|| format!("金十上金所报告 {date} 行数据格式错误"))?;
        for row in rows {
            let values = row
                .as_array()
                .ok_or_else(|| format!("金十上金所报告 {date} 存在非数组行"))?;
            if values.len() != COLUMNS.len() {
                return Err(format!(
                    "金十上金所报告 {date} 列数不匹配: {}",
                    values.len()
                ));
            }
            let mut item = Map::new();
            item.insert("日期".to_string(), json!(normalized_date));
            for (index, column) in COLUMNS.iter().enumerate() {
                let value = if index == 10 || index == 12 {
                    numeric_value(&values[index])
                } else {
                    values[index].clone()
                };
                item.insert((*column).to_string(), value);
            }
            result.push((normalized_date.clone(), Value::Object(item)));
        }
    }
    result.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(Value::Array(
        result.into_iter().map(|(_, item)| item).collect(),
    ))
}

async fn fetch_qh_products() -> Result<Vec<QhProduct>, String> {
    let response = client(30)?
        .get(QH_PAGE_URL)
        .header(reqwest::header::REFERER, "https://www.99qh.com/")
        .send()
        .await
        .map_err(|error| format!("请求 99 期货品种列表失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "请求 99 期货品种列表 HTTP 状态码: {}",
            response.status()
        ));
    }
    let html = response
        .text()
        .await
        .map_err(|error| format!("读取 99 期货品种列表失败: {error}"))?;
    parse_qh_products(&html)
}

fn parse_qh_products(html: &str) -> Result<Vec<QhProduct>, String> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("script#__NEXT_DATA__")
        .map_err(|error| format!("构建 99 期货页面选择器失败: {error}"))?;
    let script = document
        .select(&selector)
        .next()
        .ok_or_else(|| "99 期货页面缺少 __NEXT_DATA__ 数据".to_string())?;
    let data: Value = serde_json::from_str(&script.text().collect::<String>())
        .map_err(|error| format!("解析 99 期货页面 JSON 失败: {error}"))?;
    let groups = data["props"]["pageProps"]["data"]["varietyListData"]
        .as_array()
        .ok_or_else(|| "99 期货页面缺少品种列表".to_string())?;
    let mut products = Vec::new();
    for group in groups {
        let items = group["productList"]
            .as_array()
            .ok_or_else(|| "99 期货品种分组缺少 productList".to_string())?;
        for item in items {
            let exchange = item["qhExchangeName"]
                .as_str()
                .ok_or_else(|| "99 期货品种缺少交易所名称".to_string())?;
            let name = item["name"]
                .as_str()
                .ok_or_else(|| "99 期货品种缺少品种名称".to_string())?;
            let product_id = item["productId"]
                .as_i64()
                .ok_or_else(|| format!("99 期货品种 {name} 的 productId 无效"))?;
            products.push(QhProduct {
                exchange: exchange.to_string(),
                name: name.to_string(),
                product_id,
            });
        }
    }
    Ok(products)
}

async fn fetch_qh_spot(symbol: &str) -> Result<Value, String> {
    let products = fetch_qh_products().await?;
    let product = products
        .iter()
        .find(|product| product.name == symbol)
        .ok_or_else(|| format!("99 期货中未找到现货品种: {symbol}"))?;
    let client = client(30)?;
    let token_response = client
        .get(QH_TOKEN_URL)
        .header(reqwest::header::ORIGIN, "https://www.99qh.com")
        .header(reqwest::header::REFERER, "https://www.99qh.com")
        .send()
        .await
        .map_err(|error| format!("获取 99 期货访问令牌失败: {error}"))?;
    if !token_response.status().is_success() {
        return Err(format!(
            "获取 99 期货访问令牌 HTTP 状态码: {}",
            token_response.status()
        ));
    }
    let token = token_response
        .headers()
        .get("_pcc")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| "99 期货令牌响应缺少 _pcc 标头".to_string())?
        .to_string();
    let response = client
        .get(QH_SPOT_URL)
        .header(reqwest::header::ORIGIN, "https://www.99qh.com")
        .header(reqwest::header::REFERER, "https://www.99qh.com")
        .header("_pcc", token)
        .query(&[
            ("productId", product.product_id.to_string()),
            ("pageNo", "1".to_string()),
            ("pageSize", "50000".to_string()),
            ("startDate", String::new()),
            ("endDate", "2050-01-01".to_string()),
            ("appCategory", "web".to_string()),
        ])
        .send()
        .await
        .map_err(|error| format!("请求 99 期货现货走势失败: {error}"))?;
    let data = response_json(response, "99 期货现货走势").await?;
    parse_qh_spot(&data)
}

fn parse_qh_spot(data: &Value) -> Result<Value, String> {
    let rows = data["data"]["list"]
        .as_array()
        .ok_or_else(|| "99 期货响应缺少现货走势列表".to_string())?;
    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        let date = row["date"]
            .as_str()
            .ok_or_else(|| "99 期货现货数据缺少日期".to_string())?;
        let date = parse_date(date)
            .map(|date| date.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| date.to_string());
        result.push((
            date.clone(),
            json!({
                "日期": date,
                "期货收盘价": numeric_value(&row["fp"]),
                "现货价格": numeric_value(&row["sp"])
            }),
        ));
    }
    result.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(Value::Array(
        result.into_iter().map(|(_, item)| item).collect(),
    ))
}

async fn fetch_soozhu_data(act: &str, indicator: Option<&str>) -> Result<Value, String> {
    let client = Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .cookie_store(true)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| format!("构建搜猪 HTTP 客户端失败: {error}"))?;
    let page = client
        .get(SOOZHU_URL)
        .send()
        .await
        .map_err(|error| format!("请求搜猪页面失败: {error}"))?;
    if !page.status().is_success() {
        return Err(format!("请求搜猪页面 HTTP 状态码: {}", page.status()));
    }
    let html = page
        .text()
        .await
        .map_err(|error| format!("读取搜猪页面失败: {error}"))?;
    let token = csrf_token(&html)?;
    let mut form = HashMap::from([
        ("act".to_string(), act.to_string()),
        ("csrfmiddlewaretoken".to_string(), token),
    ]);
    if let Some(indicator) = indicator {
        form.insert("indid".to_string(), indicator.to_string());
    }
    let response = client
        .post(SOOZHU_URL)
        .header(reqwest::header::REFERER, SOOZHU_URL)
        .form(&form)
        .send()
        .await
        .map_err(|error| format!("请求搜猪现货数据失败: {error}"))?;
    response_json(response, "搜猪现货数据").await
}

fn csrf_token(html: &str) -> Result<String, String> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("input[name=\"csrfmiddlewaretoken\"]")
        .map_err(|error| format!("构建搜猪 CSRF 选择器失败: {error}"))?;
    document
        .select(&selector)
        .next()
        .and_then(|input| input.value().attr("value"))
        .map(str::to_string)
        .ok_or_else(|| "搜猪页面缺少 CSRF token".to_string())
}

async fn fetch_soozhu_series(indicator: &str, list_key: &str) -> Result<Value, String> {
    let data = fetch_soozhu_data("pricetrend", Some(indicator)).await?;
    parse_soozhu_series(&data, list_key)
}

fn parse_soozhu_series(data: &Value, list_key: &str) -> Result<Value, String> {
    let rows = data[list_key]
        .as_array()
        .ok_or_else(|| format!("搜猪响应缺少 {list_key} 数组"))?;
    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        let values = row
            .as_array()
            .ok_or_else(|| "搜猪价格走势存在非数组数据行".to_string())?;
        if values.len() < 2 {
            return Err("搜猪价格走势数据列数不足".to_string());
        }
        let date = value_as_text(&values[0]).ok_or_else(|| "搜猪价格走势缺少日期".to_string())?;
        let date = parse_date(date)
            .map(|date| date.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| date.to_string());
        result.push((
            date.clone(),
            json!({
                "日期": date,
                "价格": numeric_value(&values[1])
            }),
        ));
    }
    result.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(Value::Array(
        result.into_iter().map(|(_, item)| item).collect(),
    ))
}

fn parse_soozhu_rank(data: &Value) -> Result<Value, String> {
    let rows = data["vlist"]
        .as_array()
        .ok_or_else(|| "搜猪响应缺少省份价格 vlist 数组".to_string())?;
    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        let name = row["name"]
            .as_str()
            .ok_or_else(|| "搜猪省份行情缺少名称".to_string())?;
        let values = row["value"]
            .as_array()
            .ok_or_else(|| format!("搜猪省份 {name} 缺少价格与涨跌幅"))?;
        if values.len() < 2 {
            return Err(format!("搜猪省份 {name} 价格与涨跌幅列数不足"));
        }
        let change = numeric_value(&values[1])
            .as_f64()
            .map(|value| (value * 100.0).round() / 100.0)
            .map(Value::from)
            .unwrap_or(Value::Null);
        result.push(json!({
            "省份": name,
            "价格": numeric_value(&values[0]),
            "涨跌幅": change
        }));
    }
    Ok(Value::Array(result))
}

fn numeric_value(value: &Value) -> Value {
    let number = value.as_f64().or_else(|| {
        value
            .as_str()
            .map(|text| text.trim().replace(',', ""))
            .and_then(|text| text.parse::<f64>().ok())
    });
    match number.filter(|number| number.is_finite()) {
        Some(number) => json!(number),
        None => Value::Null,
    }
}

fn value_as_text(value: &Value) -> Option<&str> {
    value.as_str()
}

fn date_value(value: &Value) -> Value {
    value_as_text(value)
        .and_then(parse_date)
        .map(|date| json!(date.format("%Y-%m-%d").to_string()))
        .unwrap_or(Value::Null)
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    ["%Y-%m-%d", "%Y/%m/%d", "%Y%m%d"]
        .iter()
        .find_map(|format| NaiveDate::parse_from_str(value, format).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_dispatch_contains_all_spot_functions() {
        let functions = [
            "spot_sge_report_js",
            "spot_price_table_qh",
            "spot_price_qh",
            "spot_symbol_table_sge",
            "spot_realtime_sge",
            "spot_hist_sge",
            "spot_golden_benchmark_sge",
            "spot_silver_benchmark_sge",
            "spot_hog_soozhu",
            "spot_hog_year_trend_soozhu",
            "spot_hog_lean_price_soozhu",
            "spot_hog_three_way_soozhu",
            "spot_hog_crossbred_soozhu",
            "spot_corn_price_soozhu",
            "spot_soybean_price_soozhu",
            "spot_mixed_feed_soozhu",
        ];
        assert!(functions.iter().all(|function| is_supported(function)));
        assert!(!is_supported("spot_not_a_function"));
    }

    #[test]
    fn spot_symbol_table_matches_the_public_symbol_list() {
        let rows = spot_symbol_table();
        assert_eq!(rows.as_array().unwrap().len(), 17);
        assert_eq!(rows[0]["序号"], 1);
        assert_eq!(rows[0]["品种"], "Au99.99");
        assert_eq!(rows[16]["品种"], "NYAuTN12");
    }

    #[test]
    fn sge_history_parser_maps_ohlc_columns() {
        let data = json!({
            "time": [["2026-12-29", "100", 101.0, 99.0, 102.0]]
        });
        let rows = parse_sge_history(&data).expect("history rows should parse");
        assert_eq!(rows[0]["date"], "2026-12-29");
        assert_eq!(rows[0]["open"], 100.0);
        assert_eq!(rows[0]["high"], 102.0);
        assert_eq!(rows[0]["low"], 99.0);
        assert_eq!(rows[0]["close"], 101.0);
    }

    #[test]
    fn sge_realtime_excludes_values_at_or_after_the_update_time() {
        let data = json!({
            "times": ["09:30", "09:31", "09:32"],
            "data": ["100.0", "101.0", "102.0"],
            "delaystr": "2026年12月30日 09:31:30"
        });
        let rows = parse_sge_realtime(&data, "Au99.99").expect("quotes should parse");
        assert_eq!(rows.as_array().unwrap().len(), 2);
        assert_eq!(rows[0]["时间"], "09:30:00");
        assert_eq!(rows[1]["现价"], 101.0);
    }

    #[test]
    fn sge_benchmark_pairs_early_and_late_prices_by_date() {
        let data = json!({
            "zp": [[1798502400000_i64, "250.5"]],
            "wp": [[1798502400000_i64, 251.0]]
        });
        let rows = parse_sge_benchmark(&data).expect("benchmark rows should parse");
        assert_eq!(rows[0]["早盘价"], 250.5);
        assert_eq!(rows[0]["晚盘价"], 251.0);
    }

    #[test]
    fn sge_report_maps_rows_and_sorts_by_date() {
        let data = json!({
            "values": {
                "2026-12-30": [["Au99.99", 1, 2, 0, 1, 0, 0, 1, 2, 3, "4", "", "5"]],
                "2026-12-29": [["Ag99.99", 1, 2, 0, 1, 0, 0, 1, 2, 3, "4", "", "5"]]
            }
        });
        let rows = parse_sge_report(&data).expect("report rows should parse");
        assert_eq!(rows[0]["日期"], "2026-12-29");
        assert_eq!(rows[0]["商品"], "Ag99.99");
        assert_eq!(rows[0]["持仓量"], 4.0);
    }

    #[test]
    fn qh_catalog_reads_products_from_next_data() {
        let html = r#"<script id="__NEXT_DATA__" type="application/json">
        {"props":{"pageProps":{"data":{"varietyListData":[{"productList":[
        {"qhExchangeName":"上海期货交易所","name":"螺纹钢","productId":11}
        ]}]}}}}</script>"#;
        let products = parse_qh_products(html).expect("product list should parse");
        assert_eq!(products.len(), 1);
        assert_eq!(products[0].name, "螺纹钢");
        assert_eq!(products[0].product_id, 11);
    }

    #[test]
    fn qh_spot_rows_are_sorted_and_numeric() {
        let data = json!({
            "data": {"list": [
                {"date": "2026-12-30", "fp": "2940", "sp": "3047"},
                {"date": "2026-12-29", "fp": "2969", "sp": "3056"}
            ]}
        });
        let rows = parse_qh_spot(&data).expect("spot trend should parse");
        assert_eq!(rows[0]["日期"], "2026-12-29");
        assert_eq!(rows[0]["期货收盘价"], 2969.0);
        assert_eq!(rows[0]["现货价格"], 3056.0);
    }

    #[test]
    fn soozhu_series_normalizes_and_sorts_dates() {
        let data = json!({
            "datalist": [["2026/12/30", "2.3"], ["2026/12/29", "2.2"]]
        });
        let rows = parse_soozhu_series(&data, "datalist").expect("series should parse");
        assert_eq!(rows[0]["日期"], "2026-12-29");
        assert_eq!(rows[0]["价格"], 2.2);
    }

    #[test]
    fn soozhu_rank_rounds_change_percent_and_keeps_nulls() {
        let data = json!({
            "vlist": [
                {"name": "福建", "value": ["9.90", 0.126]},
                {"name": "浙江", "value": ["-", null]}
            ]
        });
        let rows = parse_soozhu_rank(&data).expect("rank should parse");
        assert_eq!(rows[0]["涨跌幅"], 0.13);
        assert_eq!(rows[1]["价格"], Value::Null);
        assert_eq!(rows[1]["涨跌幅"], Value::Null);
    }
}
