use reqwest::{Client, Method};
use scraper::{Html, Selector};
use serde_json::{json, Map, Value};

const SW_API: &str = "https://www.swsresearch.com/institute-sw/api";
const SW_WEB: &str = "https://www.swsresearch.com";
const LEGULEGU: &str = "https://legulegu.com";
const UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36";

fn client() -> Result<Client, String> {
    Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|e| format!("构建申万 HTTP 客户端失败: {e}"))
}

async fn request_json(
    method: Method,
    url: &str,
    query: &[(&str, &str)],
    body: Option<Value>,
) -> Result<Value, String> {
    let client = client()?;
    let mut request = client.request(method, url).query(query).header(
        "Referer",
        format!("{SW_WEB}/institute_sw/allIndex/releasedIndex"),
    );
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request
        .send()
        .await
        .map_err(|e| format!("请求申万接口失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("申万接口响应失败: {e}"))?;
    response
        .json()
        .await
        .map_err(|e| format!("解析申万响应失败: {e}"))
}

fn rows_at(value: &Value, path: &[&str]) -> Result<Vec<Value>, String> {
    let mut current = value;
    for key in path {
        current = current
            .get(*key)
            .ok_or_else(|| format!("申万响应缺少字段: {key}"))?;
    }
    current
        .as_array()
        .cloned()
        .ok_or_else(|| "申万响应数据不是数组".to_string())
}

fn get(value: &Value, key: &str) -> Value {
    value.get(key).cloned().unwrap_or(Value::Null)
}

fn number(value: Value) -> Value {
    match &value {
        Value::String(s) => s
            .trim()
            .parse::<f64>()
            .map(Value::from)
            .unwrap_or(Value::Null),
        Value::Number(_) | Value::Null => value,
        _ => Value::Null,
    }
}

fn mapped_row(source: &Value, fields: &[(&str, &str)], numeric: &[&str]) -> Value {
    let mut result = Map::new();
    for (from, to) in fields {
        let value = get(source, from);
        result.insert(
            (*to).to_string(),
            if numeric.contains(to) {
                number(value)
            } else {
                value
            },
        );
    }
    Value::Object(result)
}

fn params_date(date: &str) -> Result<String, String> {
    if date.len() != 8 || !date.bytes().all(|b| b.is_ascii_digit()) {
        return Err("日期格式应为 YYYYMMDD".to_string());
    }
    let parsed = chrono::NaiveDate::parse_from_str(date, "%Y%m%d")
        .map_err(|_| "日期必须是有效的 YYYYMMDD 日期".to_string())?;
    Ok(parsed.format("%Y-%m-%d").to_string())
}

fn analysis_fields() -> [(&'static str, &'static str); 14] {
    [
        ("swindexcode", "指数代码"),
        ("swindexname", "指数名称"),
        ("bargaindate", "发布日期"),
        ("closeindex", "收盘指数"),
        ("bargainamount", "成交量"),
        ("markup", "涨跌幅"),
        ("turnoverrate", "换手率"),
        ("pe", "市盈率"),
        ("pb", "市净率"),
        ("meanprice", "均价"),
        ("bargainsumrate", "成交额占比"),
        ("negotiablessharesum1", "流通市值"),
        ("negotiablessharesum2", "平均流通市值"),
        ("dp", "股息率"),
    ]
}

fn analysis_rows(rows: Vec<Value>) -> Vec<Value> {
    let numeric = [
        "收盘指数",
        "成交量",
        "涨跌幅",
        "换手率",
        "市盈率",
        "市净率",
        "均价",
        "成交额占比",
        "流通市值",
        "平均流通市值",
        "股息率",
    ];
    let mut output: Vec<Value> = rows
        .iter()
        .map(|r| mapped_row(r, &analysis_fields(), &numeric))
        .collect();
    output.sort_by(|a, b| a["发布日期"].as_str().cmp(&b["发布日期"].as_str()));
    output
}

async fn paged_rows(
    url: &str,
    mut query: Vec<(String, String)>,
    page_size: usize,
    response_path: &[&str],
) -> Result<Vec<Value>, String> {
    let query_refs: Vec<(&str, &str)> = query
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let first = request_json(Method::GET, url, &query_refs, None).await?;
    let data = first
        .get("data")
        .ok_or_else(|| "申万分页响应缺少 data".to_string())?;
    let count = data.get("count").and_then(Value::as_u64).unwrap_or(0) as usize;
    if count == 0 {
        return Ok(Vec::new());
    }
    let pages = count.div_ceil(page_size);
    let mut result = Vec::new();
    for page in 1..=pages {
        if page > 1 {
            if let Some((_, value)) = query.iter_mut().find(|(key, _)| key == "page") {
                *value = page.to_string();
            }
        }
        let refs: Vec<(&str, &str)> = query
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let body = if page == 1 {
            first.clone()
        } else {
            request_json(Method::GET, url, &refs, None).await?
        };
        result.extend(rows_at(&body, response_path)?);
    }
    Ok(result)
}

pub async fn index_hist_sw(symbol: &str, period: &str) -> Result<Vec<Value>, String> {
    let period = period_value(period)?;
    let rows = rows_at(
        &request_json(
            Method::GET,
            &format!("{SW_API}/index_publish/trend/"),
            &[("swindexcode", symbol), ("period", period)],
            None,
        )
        .await?,
        &["data"],
    )?;
    let fields = [
        ("swindexcode", "代码"),
        ("bargaindate", "日期"),
        ("closeindex", "收盘"),
        ("openindex", "开盘"),
        ("maxindex", "最高"),
        ("minindex", "最低"),
        ("bargainamount", "成交量"),
        ("bargainsum", "成交额"),
    ];
    let numeric = ["收盘", "开盘", "最高", "最低", "成交量", "成交额"];
    Ok(rows
        .iter()
        .map(|r| mapped_row(r, &fields, &numeric))
        .collect())
}

pub async fn index_min_sw(symbol: &str) -> Result<Vec<Value>, String> {
    let rows = rows_at(
        &request_json(
            Method::GET,
            &format!("{SW_API}/index_publish/details/timelines/"),
            &[("swindexcode", symbol)],
            None,
        )
        .await?,
        &["data"],
    )?;
    let fields = [
        ("l1", "代码"),
        ("l2", "名称"),
        ("l8", "价格"),
        ("trading_date", "日期"),
        ("trading_time", "时间"),
    ];
    Ok(rows
        .iter()
        .map(|r| mapped_row(r, &fields, &["价格"]))
        .collect())
}

pub async fn index_component_sw(symbol: &str) -> Result<Vec<Value>, String> {
    let rows = rows_at(
        &request_json(
            Method::GET,
            &format!("{SW_API}/index_publish/details/component_stocks/"),
            &[
                ("swindexcode", symbol),
                ("page", "1"),
                ("page_size", "10000"),
            ],
            None,
        )
        .await?,
        &["data", "results"],
    )?;
    let fields = [
        ("stockcode", "证券代码"),
        ("stockname", "证券名称"),
        ("newweight", "最新权重"),
        ("beginningdate", "计入日期"),
    ];
    Ok(rows
        .iter()
        .enumerate()
        .map(|(index, source)| {
            let mut row = mapped_row(source, &fields, &["最新权重"]);
            if let Some(object) = row.as_object_mut() {
                object.insert("序号".to_string(), json!(index + 1));
                let mut ordered = Map::new();
                for key in ["序号", "证券代码", "证券名称", "最新权重", "计入日期"]
                {
                    if let Some(value) = object.remove(key) {
                        ordered.insert(key.to_string(), value);
                    }
                }
                return Value::Object(ordered);
            }
            row
        })
        .collect())
}

pub async fn index_spot_sw(symbol: &str) -> Result<Vec<Value>, String> {
    if matches!(symbol, "大类风格指数" | "金创指数") {
        let index_type = if symbol == "大类风格指数" { 1 } else { 2 };
        let body = json!({
            "pageNo": 1,
            "pageSize": 10,
            "indexTypeName": symbol,
            "sortField": "",
            "rule": "",
            "indexType": index_type,
        });
        let data = request_json(
            Method::POST,
            &format!("{SW_WEB}/insWechatSw/dflgOrJcIndex/pageList"),
            &[],
            Some(body),
        )
        .await?;
        let raw = data["data"]["list"].as_array().cloned().unwrap_or_default();
        let fields = [
            ("swIndexCode", "指数代码"),
            ("swIndexName", "指数名称"),
            ("lastCloseIndex", "昨收盘"),
            ("lastMarkup", "日涨跌幅"),
            ("yearMarkup", "年涨跌幅"),
        ];
        return Ok(raw
            .iter()
            .map(|r| mapped_row(r, &fields, &["昨收盘", "日涨跌幅", "年涨跌幅"]))
            .collect());
    }

    let url = format!("{SW_API}/index_publish/current/");
    let rows = paged_rows(
        &url,
        vec![
            ("page".into(), "1".into()),
            ("page_size".into(), "50".into()),
            ("indextype".into(), symbol.into()),
        ],
        50,
        &["data", "results"],
    )
    .await?;
    let fields = [
        ("swindexcode", "指数代码"),
        ("swindexname", "指数名称"),
        ("l3", "昨收盘"),
        ("l4", "今开盘"),
        ("l8", "最新价"),
        ("l5", "成交额"),
        ("l11", "成交量"),
        ("l6", "最高价"),
        ("l7", "最低价"),
    ];
    let numeric = [
        "昨收盘",
        "今开盘",
        "最新价",
        "成交额",
        "成交量",
        "最高价",
        "最低价",
    ];
    Ok(rows
        .iter()
        .map(|r| mapped_row(r, &fields, &numeric))
        .collect())
}

pub async fn index_analysis_daily_sw(
    symbol: &str,
    start_date: &str,
    end_date: &str,
) -> Result<Vec<Value>, String> {
    analysis_query(symbol, "DAY", Some(start_date), Some(end_date), None).await
}

pub async fn index_analysis_week_month_sw(symbol: &str) -> Result<Vec<Value>, String> {
    let period = period_value(symbol)?;
    let rows = rows_at(
        &request_json(
            Method::GET,
            &format!("{SW_API}/index_analysis/week_month_datetime/"),
            &[("type", period)],
            None,
        )
        .await?,
        &["data"],
    )?;
    let mut rows: Vec<Value> = rows
        .iter()
        .map(|r| json!({"date": get(r, "bargaindate")}))
        .collect();
    rows.sort_by(|a, b| a["date"].as_str().cmp(&b["date"].as_str()));
    Ok(rows)
}

pub async fn index_analysis_weekly_sw(symbol: &str, date: &str) -> Result<Vec<Value>, String> {
    analysis_query(symbol, "WEEK", None, None, Some(date)).await
}

pub async fn index_analysis_monthly_sw(symbol: &str, date: &str) -> Result<Vec<Value>, String> {
    analysis_query(symbol, "MONTH", None, None, Some(date)).await
}

async fn analysis_query(
    symbol: &str,
    kind: &str,
    start: Option<&str>,
    end: Option<&str>,
    date: Option<&str>,
) -> Result<Vec<Value>, String> {
    let url = if kind == "DAY" {
        format!("{SW_API}/index_analysis/index_analysis_report/")
    } else {
        format!("{SW_API}/index_analysis/index_analysis_reports/")
    };
    let mut query = vec![
        ("page".into(), "1".into()),
        ("page_size".into(), "50".into()),
        ("index_type".into(), symbol.into()),
        ("type".into(), kind.into()),
        ("swindexcode".into(), "all".into()),
    ];
    if let Some(start) = start {
        query.push(("start_date".into(), params_date(start)?));
    }
    if let Some(end) = end {
        query.push(("end_date".into(), params_date(end)?));
    }
    if let Some(date) = date {
        query.push(("bargaindate".into(), params_date(date)?));
    }
    let rows = paged_rows(&url, query, 50, &["data", "results"]).await?;
    Ok(analysis_rows(rows))
}

pub async fn index_spot_fund_sw(symbol: &str) -> Result<Vec<Value>, String> {
    let body = json!({
        "pageNo": 1,
        "pageSize": 50,
        "indexTypeName": symbol,
        "sortField": "",
        "rule": "",
        "indexType": 1,
    });
    let response = request_json(
        Method::POST,
        &format!("{SW_WEB}/insWechatSw/fundIndex/pageList"),
        &[],
        Some(body),
    )
    .await?;
    let raw = response["data"]["list"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let fields = [
        ("swIndexCode", "指数代码"),
        ("swIndexName", "指数名称"),
        ("lastCloseIndex", "昨收盘"),
        ("lastMarkup", "日涨跌幅"),
        ("yearMarkup", "年涨跌幅"),
    ];
    Ok(raw
        .iter()
        .map(|r| mapped_row(r, &fields, &["昨收盘", "日涨跌幅", "年涨跌幅"]))
        .collect())
}

pub async fn index_hist_fund_sw(symbol: &str, period: &str) -> Result<Vec<Value>, String> {
    let period = period_value(period)?;
    let body = json!({"swIndexCode": symbol, "type": period});
    let rows = rows_at(
        &request_json(
            Method::POST,
            &format!("{SW_WEB}/insWechatSw/fundIndex/getFundKChartData"),
            &[],
            Some(body),
        )
        .await?,
        &["data"],
    )?;
    let fields = [
        ("bargaindate", "日期"),
        ("closeindex", "收盘指数"),
        ("openindex", "开盘指数"),
        ("maxindex", "最高指数"),
        ("minindex", "最低指数"),
        ("markup", "涨跌幅"),
    ];
    let numeric = ["收盘指数", "开盘指数", "最高指数", "最低指数", "涨跌幅"];
    Ok(rows
        .iter()
        .map(|r| mapped_row(r, &fields, &numeric))
        .collect())
}

fn period_value(period: &str) -> Result<&'static str, String> {
    match period.to_ascii_lowercase().as_str() {
        "day" => Ok("DAY"),
        "week" => Ok("WEEK"),
        "month" => Ok("MONTH"),
        _ => Err(format!("不支持的周期参数: {period}")),
    }
}

pub async fn index_first_info_sw() -> Result<Vec<Value>, String> {
    industry_info(1).await
}

pub async fn index_second_info_sw() -> Result<Vec<Value>, String> {
    industry_info(2).await
}

pub async fn index_third_info_sw() -> Result<Vec<Value>, String> {
    industry_info(3).await
}

async fn industry_info(level: u8) -> Result<Vec<Value>, String> {
    let response = client()?
        .get(format!("{LEGULEGU}/stockdata/sw-industry-overview"))
        .send()
        .await
        .map_err(|e| format!("请求乐咕乐股行业分类失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("乐咕乐股行业分类响应失败: {e}"))?
        .text()
        .await
        .map_err(|e| format!("读取乐咕乐股行业分类失败: {e}"))?;
    parse_industry_info(&response, level)
}

fn parse_industry_info(html: &str, level: u8) -> Result<Vec<Value>, String> {
    let doc = Html::parse_document(html);
    let container = Selector::parse(&format!("#level{level}Items"))
        .map_err(|e| format!("行业分类选择器无效: {e}"))?;
    let title = Selector::parse(".lg-industries-item-chinese-title").unwrap();
    let number = Selector::parse(".lg-industries-item-number").unwrap();
    let value = Selector::parse(".lg-sw-industries-item-value").unwrap();
    let span = Selector::parse("span.value").unwrap();
    let Some(container) = doc.select(&container).next() else {
        return Err(format!("乐咕乐股页面缺少 level{level}Items"));
    };
    let codes: Vec<String> = container
        .select(&title)
        .map(|e| e.text().collect::<String>().trim().to_string())
        .collect();
    let names: Vec<_> = container.select(&number).collect();
    let values: Vec<_> = container.select(&value).collect();
    let keys: &[&str] = if level == 1 {
        &[
            "行业代码",
            "行业名称",
            "成份个数",
            "静态市盈率",
            "TTM(滚动)市盈率",
            "市净率",
            "静态股息率",
        ]
    } else {
        &[
            "行业代码",
            "行业名称",
            "上级行业",
            "成份个数",
            "静态市盈率",
            "TTM(滚动)市盈率",
            "市净率",
            "静态股息率",
        ]
    };
    let mut output = Vec::new();
    for (i, code) in codes.iter().enumerate() {
        let Some(name_node) = names.get(i) else {
            continue;
        };
        let raw_name = name_node.text().collect::<String>().trim().to_string();
        let parent_node = name_node.select(&Selector::parse("span").unwrap()).next();
        let (parent, raw_name) = if let Some(parent_node) = parent_node {
            let parent_text = parent_node.text().collect::<String>().trim().to_string();
            (
                parent_text
                    .trim_matches(|ch| ch == '(' || ch == ')')
                    .trim()
                    .to_string(),
                raw_name.replace(parent_text.as_str(), ""),
            )
        } else {
            (String::new(), raw_name)
        };
        let (industry_name, count) = split_name_count(&raw_name);
        let mut item = Map::new();
        item.insert(keys[0].to_string(), json!(code));
        item.insert(keys[1].to_string(), json!(industry_name));
        if level > 1 {
            item.insert("上级行业".to_string(), json!(parent));
        }
        item.insert("成份个数".to_string(), number_text(&count));
        let key_offset = if level > 1 { 4 } else { 3 };
        if let Some(value_node) = values.get(i) {
            for (offset, metric) in value_node.select(&span).take(4).enumerate() {
                let target = keys[key_offset + offset];
                item.insert(
                    target.to_string(),
                    number_text(&metric.text().collect::<String>().trim().to_string()),
                );
            }
        }
        for key in keys {
            item.entry((*key).to_string()).or_insert(Value::Null);
        }
        output.push(Value::Object(item));
    }
    Ok(output)
}

fn split_name_count(raw: &str) -> (String, String) {
    if let Some((name, remainder)) = raw.split_once('(') {
        (
            name.trim().to_string(),
            remainder.trim_end_matches(')').trim().to_string(),
        )
    } else if let Some((name, remainder)) = raw.split_once('（') {
        (
            name.trim().to_string(),
            remainder.trim_end_matches('）').trim().to_string(),
        )
    } else {
        (raw.to_string(), String::new())
    }
}

fn number_text(text: &str) -> Value {
    text.trim()
        .trim_end_matches('%')
        .parse::<f64>()
        .map(Value::from)
        .unwrap_or(Value::Null)
}

pub async fn index_third_cons_sw(symbol: &str) -> Result<Vec<Value>, String> {
    let url = format!("{LEGULEGU}/stockdata/index-composition");
    let response = client()?
        .get(url)
        .query(&[("industryCode", symbol)])
        .send()
        .await
        .map_err(|e| format!("请求乐咕乐股成份股失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("乐咕乐股成份股响应失败: {e}"))?
        .text()
        .await
        .map_err(|e| format!("读取乐咕乐股成份股失败: {e}"))?;
    parse_component_table(&response)
}

pub async fn dispatch(
    function: &str,
    query: crate::modules::ak::index::dto::IndexQuery,
) -> Option<Result<Vec<Value>, String>> {
    let symbol = query.symbol.as_deref();
    let result = match function {
        "index_hist_sw" => {
            index_hist_sw(
                symbol.unwrap_or("801030"),
                query.period.as_deref().unwrap_or("day"),
            )
            .await
        }
        "index_min_sw" => index_min_sw(symbol.unwrap_or("801001")).await,
        "index_component_sw" => index_component_sw(symbol.unwrap_or("801001")).await,
        "index_spot_sw" => index_spot_sw(symbol.unwrap_or("二级行业")).await,
        "index_analysis_daily_sw" => {
            index_analysis_daily_sw(
                symbol.unwrap_or("市场表征"),
                query.start_date.as_deref().unwrap_or("20261113"),
                query.end_date.as_deref().unwrap_or("20261113"),
            )
            .await
        }
        "index_analysis_week_month_sw" => {
            index_analysis_week_month_sw(symbol.unwrap_or("month")).await
        }
        "index_analysis_weekly_sw" => {
            index_analysis_weekly_sw(
                symbol.unwrap_or("市场表征"),
                query.date.as_deref().unwrap_or("20261113"),
            )
            .await
        }
        "index_analysis_monthly_sw" => {
            index_analysis_monthly_sw(
                symbol.unwrap_or("市场表征"),
                query.date.as_deref().unwrap_or("20221031"),
            )
            .await
        }
        "index_spot_fund_sw" => index_spot_fund_sw(symbol.unwrap_or("基础一级")).await,
        "index_hist_fund_sw" => {
            index_hist_fund_sw(
                symbol.unwrap_or("807200"),
                query.period.as_deref().unwrap_or("day"),
            )
            .await
        }
        "index_first_info_sw" => index_first_info_sw().await,
        "index_second_info_sw" => index_second_info_sw().await,
        "index_third_info_sw" => index_third_info_sw().await,
        "index_third_cons_sw" => index_third_cons_sw(symbol.unwrap_or("801120.SI")).await,
        _ => return None,
    };
    Some(result)
}

fn parse_component_table(html: &str) -> Result<Vec<Value>, String> {
    let doc = Html::parse_document(html);
    let table_selector = Selector::parse("table").unwrap();
    let row_selector = Selector::parse("tr").unwrap();
    let cell_selector = Selector::parse("th, td").unwrap();
    let table = doc
        .select(&table_selector)
        .next()
        .ok_or_else(|| "乐咕乐股页面未找到成份股表格".to_string())?;
    let rows: Vec<Vec<String>> = table
        .select(&row_selector)
        .map(|row| -> Vec<String> {
            row.select(&cell_selector)
                .map(|cell| cell.text().collect::<String>().trim().to_string())
                .collect()
        })
        .filter(|row| !row.is_empty())
        .collect();
    let headers: Vec<String> = rows
        .first()
        .ok_or_else(|| "乐咕乐股成份股表格为空".to_string())?
        .iter()
        .map(|header| clean_table_header(header))
        .collect();
    Ok(rows
        .iter()
        .skip(1)
        .filter(|row| row.len() == headers.len())
        .map(|row| {
            let mut item = Map::new();
            for (header, raw) in headers.iter().zip(row) {
                item.insert(header.clone(), table_value(header, raw));
            }
            Value::Object(item)
        })
        .collect())
}

fn clean_table_header(raw: &str) -> String {
    let header = raw.split('{').next().unwrap_or(raw).trim();
    header.replace("市值（亿元）", "市值")
}

fn table_value(header: &str, raw: &str) -> Value {
    let numeric = header == "序号"
        || header == "价格"
        || header == "市盈率"
        || header == "市盈率ttm"
        || header == "市净率"
        || header == "市值"
        || header == "股息率"
        || header == "ROE(%)"
        || header.contains("涨幅")
        || header.contains("(%)");
    if !numeric {
        return json!(raw);
    }
    raw.trim()
        .trim_matches('%')
        .parse::<f64>()
        .map(Value::from)
        .unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_supported_periods_and_rejects_unknown_periods() {
        assert_eq!(period_value("day").unwrap(), "DAY");
        assert_eq!(period_value("WEEK").unwrap(), "WEEK");
        assert_eq!(period_value("month").unwrap(), "MONTH");
        assert!(period_value("minute").is_err());
    }

    #[test]
    fn formats_and_validates_report_dates() {
        assert_eq!(params_date("20261230").unwrap(), "2026-12-30");
        assert!(params_date("20261330").is_err());
        assert!(params_date("2026-12-30").is_err());
    }

    #[test]
    fn parses_industry_and_component_html() {
        let industry = r#"<div id="level2Items">
            <div class="lg-industries-item-chinese-title">801010</div>
            <div class="lg-industries-item-number"><span>(银行)</span>银行(42)</div>
            <div class="lg-sw-industries-item-value">
              <span class="value">12.5</span><span class="value">11.2</span>
              <span class="value">1.1</span><span class="value">3.4%</span>
            </div></div>"#;
        let rows = parse_industry_info(industry, 2).unwrap();
        assert_eq!(rows[0]["行业代码"], "801010");
        assert_eq!(rows[0]["行业名称"], "银行");
        assert_eq!(rows[0]["上级行业"], "银行");
        assert_eq!(rows[0]["成份个数"], 42.0);
        assert_eq!(rows[0]["静态股息率"], 3.4);

        let component =
            "<table><tr><th>序号</th><th>市值（亿元）</th><th>涨幅(%)</th></tr><tr><td>1</td><td>100.2</td><td>3.5%</td></tr></table>";
        let rows = parse_component_table(component).unwrap();
        assert_eq!(rows[0]["市值"], 100.2);
        assert_eq!(rows[0]["涨幅(%)"], 3.5);
    }

    #[test]
    fn maps_analysis_metrics_to_public_columns() {
        let rows = analysis_rows(vec![json!({
            "swindexcode": "801010",
            "swindexname": "银行",
            "bargaindate": "2026-12-30",
            "closeindex": "123.4",
            "dp": "2.5"
        })]);
        assert_eq!(rows[0]["指数代码"], "801010");
        assert_eq!(rows[0]["收盘指数"], 123.4);
        assert_eq!(rows[0]["股息率"], 2.5);
    }

    #[tokio::test]
    async fn dispatch_returns_none_for_unassigned_functions() {
        let response = dispatch(
            "index_not_in_this_module",
            crate::modules::ak::index::dto::IndexQuery::default(),
        )
        .await;
        assert!(response.is_none());
    }
}
