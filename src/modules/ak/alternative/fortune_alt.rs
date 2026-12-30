//! Isolated Fortune and billionaire ranking services.

use actix_web::{web, HttpResponse, Result};
use scraper::{Html, Selector};
use serde::Deserialize;
use serde_json::{Map, Number, Value};

use crate::shared::dto::ApiResponse;

const FORBEI_LIST_URL: &str = "https://www.forbeschina.com/lists";
const BLOOMBERG_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
const HURUN_INDEX_URL: &str = "https://www.hurun.net/zh-CN/Rank/HsRankDetails?pagetype=rich";
const FORTUNE_INDEX_URL: &str = "https://www.fortunechina.com/fortune500/index.htm";
const FORTUNE_COLUMNS: [&str; 9] = [
    "排名",
    "上年排名",
    "公司名称",
    "国家",
    "营业收入",
    "利润",
    "资产",
    "股东权益",
    "雇员人数",
];

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct ForbesQuery {
    #[serde(default = "default_forbes_symbol")]
    pub symbol: String,
}
fn default_forbes_symbol() -> String {
    "2021福布斯中国创投人100".to_string()
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct BloombergQuery {
    #[serde(default = "default_year_2025")]
    pub year: String,
}
fn default_year_2025() -> String {
    "2025".to_string()
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct HurunQuery {
    #[serde(default = "default_hurun_indicator")]
    pub indicator: String,
    #[serde(default = "default_hurun_year")]
    pub year: String,
}
fn default_hurun_indicator() -> String {
    "胡润百富榜".to_string()
}
fn default_hurun_year() -> String {
    "2023".to_string()
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams))]
pub struct FortuneQuery {
    #[serde(default = "default_year_2025")]
    pub year: String,
}

fn client(user_agent: Option<&str>) -> Result<reqwest::Client, String> {
    let mut builder = reqwest::Client::builder();
    if let Some(user_agent) = user_agent {
        builder = builder.user_agent(user_agent);
    }
    builder
        .build()
        .map_err(|err| format!("构建 HTTP 客户端失败: {}", err))
}

async fn get_text(client: &reqwest::Client, url: &str, source: &str) -> Result<String, String> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|err| format!("请求{}失败: {}", source, err))?;
    if !response.status().is_success() {
        return Err(format!(
            "{}接口返回状态码错误: {}",
            source,
            response.status()
        ));
    }
    response
        .text()
        .await
        .map_err(|err| format!("读取{}响应失败: {}", source, err))
}

fn text_of(element: scraper::ElementRef<'_>) -> String {
    element
        .text()
        .collect::<Vec<_>>()
        .join("")
        .trim()
        .to_string()
}

fn parse_html_table(html: &str) -> Vec<Vec<String>> {
    let document = Html::parse_document(html);
    let table = match Selector::parse("table")
        .ok()
        .and_then(|s| document.select(&s).next())
    {
        Some(table) => table,
        None => return Vec::new(),
    };
    let row_selector = Selector::parse("tr").expect("valid selector");
    let cell_selector = Selector::parse("th, td").expect("valid selector");
    table
        .select(&row_selector)
        .map(|row| {
            row.select(&cell_selector)
                .map(|cell| text_of(cell))
                .collect::<Vec<_>>()
        })
        .filter(|row: &Vec<String>| !row.is_empty())
        .collect()
}

fn infer_value(text: &str) -> Value {
    let cleaned = text.trim().replace(",", "");
    if cleaned.is_empty() || cleaned == "-" || cleaned.eq_ignore_ascii_case("nan") {
        return Value::Null;
    }
    if let Ok(integer) = cleaned.parse::<i64>() {
        return Value::Number(Number::from(integer));
    }
    if let Ok(float) = cleaned.parse::<f64>() {
        if let Some(number) = Number::from_f64(float) {
            return Value::Number(number);
        }
    }
    Value::String(text.trim().to_string())
}

fn records_from_table(rows: &[Vec<String>], header_in_first_row: bool) -> Vec<Value> {
    if rows.is_empty() {
        return Vec::new();
    }
    let (headers, data_rows) = if header_in_first_row {
        (rows[0].clone(), &rows[1..])
    } else {
        let first = &rows[0];
        let looks_like_header = first.iter().any(|cell| {
            cell.contains("排名")
                || cell.contains("公司")
                || cell.contains("国家")
                || cell.contains("营业收入")
                || cell.contains("利润")
        });
        if looks_like_header {
            (first.clone(), &rows[1..])
        } else {
            let width = first.len();
            (
                (0..width).map(|index| format!("列{}", index + 1)).collect(),
                rows,
            )
        }
    };
    data_rows
        .iter()
        .filter(|row| !row.is_empty())
        .map(|row| {
            let mut record = Map::new();
            for (index, header) in headers.iter().enumerate() {
                record.insert(
                    header.clone(),
                    row.get(index)
                        .map(|value| infer_value(value))
                        .unwrap_or(Value::Null),
                );
            }
            Value::Object(record)
        })
        .collect()
}

/// 福布斯中国榜单。
pub async fn alternative_rank_forbes(symbol: &str) -> Result<Vec<Value>, String> {
    let client = client(None)?;
    let html = get_text(&client, FORBEI_LIST_URL, "福布斯榜单").await?;
    let document = Html::parse_document(&html);
    let container_selector =
        Selector::parse("div.col-sm-4").map_err(|_| "解析福布斯榜单选择器失败".to_string())?;
    let anchor_selector =
        Selector::parse("a").map_err(|_| "解析福布斯榜单链接选择器失败".to_string())?;

    let mut name_url = std::collections::HashMap::new();
    for container in document.select(&container_selector) {
        for anchor in container.select(&anchor_selector) {
            let name = text_of(anchor);
            if let Some(href) = anchor.value().attr("href") {
                name_url.insert(name, format!("https://www.forbeschina.com{}", href));
            }
        }
    }
    let url = name_url
        .get(symbol)
        .ok_or_else(|| format!("不支持的福布斯榜单 symbol: {}", symbol))?;
    let table_html = get_text(&client, url, "福布斯榜单详情").await?;
    let rows = parse_html_table(&table_html);
    Ok(records_from_table(&rows, rows.first().is_some()))
}

fn bloomberg_header_and_rows(rows: &[Vec<String>]) -> (Vec<String>, &[Vec<String>]) {
    if rows.is_empty() {
        return (Vec::new(), rows);
    }
    let second = if rows.len() > 1 && rows[1].iter().any(|head| head.contains("Rank")) {
        1
    } else {
        0
    };
    (rows[second].clone(), &rows[second + 1..])
}

/// 彭博亿万富豪指数历史数据。
pub async fn alternative_billionaires_hist_bloomberg(year: &str) -> Result<Vec<Value>, String> {
    if year.len() != 4 {
        return Err("year 格式错误，应为例如 '2021'".to_string());
    }
    let short_year = &year[2..];
    let url = format!(
        "https://stats.areppim.com/listes/list_billionairesx{}xwor.htm",
        short_year
    );
    let client = client(Some(BLOOMBERG_USER_AGENT))?;
    let html = get_text(&client, &url, "彭博亿万富豪历史榜单").await?;
    let rows = parse_html_table(&html);
    let (heads, data_rows) = bloomberg_header_and_rows(&rows);
    let renamed: Vec<String> = heads
        .iter()
        .map(|head| {
            match head.trim() {
                "Rank" => "rank",
                "Name" => "name",
                "Age" => "age",
                "Citizenship" | "Country" => "country",
                "Net Worth(bil US$)" | "Total net worth$Billion" => "total_net_worth",
                "$ Last change" => "last_change",
                "$ YTD change" => "ytd_change",
                "Industry" => "industry",
                other => other,
            }
            .to_string()
        })
        .collect();
    let mut result = Vec::new();
    for row in data_rows {
        if row.is_empty() {
            continue;
        }
        if row[0].chars().next().is_some_and(|ch| ch.is_alphabetic()) {
            break;
        }
        let mut record = Map::new();
        for (index, key) in renamed.iter().enumerate() {
            record.insert(
                key.clone(),
                row.get(index)
                    .map(|value| infer_value(value))
                    .unwrap_or(Value::Null),
            );
        }
        result.push(Value::Object(record));
    }
    Ok(result)
}

fn hurun_rename_and_select(indicator: &str, rows: &[Value]) -> Vec<Value> {
    let rename: &[(&str, &str)] = match indicator {
        "胡润百富榜" => &[
            ("hs_Rank_Rich_Ranking", "排名"),
            ("hs_Rank_Rich_Wealth", "财富"),
            ("hs_Rank_Rich_Ranking_Change", "排名变化"),
            ("hs_Rank_Rich_ChaName_Cn", "姓名"),
            ("hs_Rank_Rich_ComName_Cn", "企业"),
            ("hs_Rank_Rich_Industry_Cn", "行业"),
        ],
        "胡润全球富豪榜" => &[
            ("hs_Rank_Global_Ranking", "排名"),
            ("hs_Rank_Global_Wealth", "财富"),
            ("hs_Rank_Global_Ranking_Change", "排名变化"),
            ("hs_Rank_Global_ChaName_Cn", "姓名"),
            ("hs_Rank_Global_ComName_Cn", "企业"),
            ("hs_Rank_Global_Industry_Cn", "行业"),
        ],
        "胡润印度榜" => &[
            ("hs_Rank_India_Ranking", "排名"),
            ("hs_Rank_India_Wealth", "财富"),
            ("hs_Rank_India_Ranking_Change", "排名变化"),
            ("hs_Rank_India_ChaName_Cn", "姓名"),
            ("hs_Rank_India_ComName_Cn", "企业"),
            ("hs_Rank_India_Industry_Cn", "行业"),
        ],
        "胡润全球独角兽榜" => &[
            ("hs_Rank_Unicorn_Ranking", "排名"),
            ("hs_Rank_Unicorn_Wealth", "财富"),
            ("hs_Rank_Unicorn_Ranking_Change", "排名变化"),
            ("hs_Rank_Unicorn_ChaName_Cn", "姓名"),
            ("hs_Rank_Unicorn_ComName_Cn", "企业"),
            ("hs_Rank_Unicorn_Industry_Cn", "行业"),
        ],
        "中国瞪羚企业榜" => &[
            ("hs_Rank_CGazelles_ComHeadquarters_Cn", "企业总部"),
            ("hs_Rank_CGazelles_Name_Cn", "掌门人/联合创始人"),
            ("hs_Rank_CGazelles_ComName_Cn", "企业信息"),
            ("hs_Rank_CGazelles_Industry_Cn", "行业"),
        ],
        "全球瞪羚企业榜" => &[
            ("hs_Rank_GGazelles_ComHeadquarters_Cn", "企业总部"),
            ("hs_Rank_GGazelles_Name_Cn", "掌门人/联合创始人"),
            ("hs_Rank_GGazelles_ComName_Cn", "企业信息"),
            ("hs_Rank_GGazelles_Industry_Cn", "行业"),
        ],
        "胡润Under30s创业领袖榜" => &[
            ("hs_Rank_U30_ComHeadquarters_Cn", "企业总部"),
            ("hs_Rank_U30_ChaName_Cn", "姓名"),
            ("hs_Rank_U30_ComName_Cn", "企业信息"),
            ("hs_Rank_U30_Industry_Cn", "行业"),
        ],
        "胡润中国500强民营企业" => &[
            ("hs_Rank_CTop500_Ranking", "排名"),
            ("hs_Rank_CTop500_Wealth", "企业估值"),
            ("hs_Rank_CTop500_Ranking_Change", "排名变化"),
            ("hs_Rank_CTop500_ChaName_Cn", "CEO"),
            ("hs_Rank_CTop500_ComName_Cn", "企业信息"),
            ("hs_Rank_CTop500_Industry_Cn", "行业"),
        ],
        "胡润世界500强" => &[
            ("hs_Rank_GTop500_Ranking", "排名"),
            ("hs_Rank_GTop500_Wealth", "企业估值"),
            ("hs_Rank_GTop500_Ranking_Change", "排名变化"),
            ("hs_Rank_GTop500_ChaName_Cn", "CEO"),
            ("hs_Rank_GTop500_ComName_Cn", "企业信息"),
            ("hs_Rank_GTop500_Industry_Cn", "行业"),
        ],
        "胡润艺术榜" => &[
            ("hs_Rank_Art_Ranking", "排名"),
            ("hs_Rank_Art_Turnover", "成交额"),
            ("hs_Rank_Art_Ranking_Change", "排名变化"),
            ("hs_Rank_Art_Name_Cn", "姓名"),
            ("hs_Rank_Art_Age", "年龄"),
            ("hs_Rank_Art_ArtCategory_Cn", "艺术类别"),
        ],
        _ => &[],
    };
    let columns: &[&str] = match indicator {
        "胡润百富榜" | "胡润全球富豪榜" | "胡润印度榜" | "胡润全球独角兽榜" => {
            &["排名", "财富", "姓名", "企业", "行业"]
        }
        "中国瞪羚企业榜" | "全球瞪羚企业榜" => {
            &["企业信息", "掌门人/联合创始人", "企业总部", "行业"]
        }
        "胡润Under30s创业领袖榜" => &["姓名", "企业信息", "企业总部", "行业"],
        "胡润中国500强民营企业" | "胡润世界500强" => {
            &["排名", "排名变化", "企业估值", "企业信息", "CEO", "行业"]
        }
        "胡润艺术榜" => &["排名", "排名变化", "成交额", "姓名", "年龄", "艺术类别"],
        _ => &[],
    };
    rows.iter()
        .map(|row| {
            let object = row.as_object();
            let mut selected = Map::new();
            for column in columns {
                let mut value = Value::Null;
                for (source, target) in rename {
                    if *target == *column {
                        if let Some(object) = object {
                            value = object.get(*source).cloned().unwrap_or(Value::Null);
                        }
                        break;
                    }
                }
                selected.insert((*column).to_string(), value);
            }
            Value::Object(selected)
        })
        .collect()
}

/// 胡润排行榜。
pub async fn alternative_rank_hurun(indicator: &str, year: &str) -> Result<Vec<Value>, String> {
    let client = client(None)?;
    let html = get_text(&client, HURUN_INDEX_URL, "胡润排行榜").await?;
    let document = Html::parse_document(&html);
    let menu_selector =
        Selector::parse("ul.dropdown-menu").map_err(|_| "解析胡润菜单失败".to_string())?;
    let anchor_selector = Selector::parse("a").map_err(|_| "解析胡润链接失败".to_string())?;
    let mut indicator_url = None;
    for menu in document.select(&menu_selector) {
        for anchor in menu.select(&anchor_selector) {
            let name = text_of(anchor);
            if name == indicator {
                indicator_url = anchor
                    .value()
                    .attr("href")
                    .map(|href| format!("https://www.hurun.net{}", href));
                break;
            }
        }
    }
    let url = indicator_url.ok_or_else(|| format!("不支持的胡润 indicator: {}", indicator))?;
    let detail_html = get_text(&client, &url, "胡润榜单详情").await?;
    let detail = Html::parse_document(&detail_html);
    let select_selector = Selector::parse("#exampleFormControlSelect1")
        .map_err(|_| "解析胡润年份选择器失败".to_string())?;
    let option_selector =
        Selector::parse("option").map_err(|_| "解析胡润年份选项失败".to_string())?;
    let select = detail
        .select(&select_selector)
        .next()
        .ok_or_else(|| "胡润年份选择框不存在".to_string())?;
    let mut year_code = None;
    for option in select.select(&option_selector) {
        let text = text_of(option);
        let option_year = text.split_whitespace().next().unwrap_or("");
        if option_year == year {
            if let Some(value) = option.value().attr("value") {
                year_code = value.split('=').nth(2).map(str::to_string);
            }
            break;
        }
    }
    let code = year_code.ok_or_else(|| format!("胡润榜单不支持年份: {}", year))?;
    let list_url = "https://www.hurun.net/zh-CN/Rank/HsRankDetailsList";

    let mut all_rows: Vec<Value> = Vec::new();
    if year == "2018" {
        let mut offset = 0;
        while offset < 2200 {
            let response = client
                .get(list_url)
                .query(&[
                    ("num", code.as_str()),
                    ("search", ""),
                    ("offset", &offset.to_string()),
                    ("limit", "20"),
                ])
                .send()
                .await
                .map_err(|err| format!("请求胡润榜单失败: {}", err))?;
            if !response.status().is_success() {
                return Err(format!("胡润榜单接口返回状态码错误: {}", response.status()));
            }
            match response.json::<Value>().await {
                Ok(data) => {
                    if let Some(rows) = data.get("rows").and_then(Value::as_array) {
                        all_rows.extend(rows.clone());
                    }
                    offset += 20;
                }
                Err(_) => offset += 40,
            }
        }
    } else {
        let response = client
            .get(list_url)
            .query(&[
                ("num", code.as_str()),
                ("search", ""),
                ("offset", "0"),
                ("limit", "20000"),
            ])
            .send()
            .await
            .map_err(|err| format!("请求胡润榜单失败: {}", err))?;
        if !response.status().is_success() {
            return Err(format!("胡润榜单接口返回状态码错误: {}", response.status()));
        }
        let data = response
            .json::<Value>()
            .await
            .map_err(|err| format!("解析胡润榜单 JSON 失败: {}", err))?;
        if let Some(rows) = data.get("rows").and_then(Value::as_array) {
            all_rows = rows.clone();
        }
    }
    if year == "2018" {
        return Ok(hurun_rename_and_select("胡润百富榜", &all_rows));
    }
    Ok(hurun_rename_and_select(indicator, &all_rows))
}

fn fortune_rename(headers: &[String]) -> std::collections::HashMap<String, String> {
    let mut rename = std::collections::HashMap::new();
    if let Some(first) = headers.first() {
        rename.insert(first.clone(), "排名".to_string());
    }
    for (position, header) in headers.iter().enumerate().skip(1) {
        let text = header.as_str();
        if position == 1
            && (text
                .split('.')
                .next()
                .is_some_and(|prefix| prefix.chars().all(|c| c.is_ascii_digit()))
                || text.contains("排名"))
        {
            rename.insert(header.clone(), "上年排名".to_string());
            continue;
        }
        let mapped = if text.contains("公司") {
            Some("公司名称")
        } else if text.contains("国家") {
            Some("国家")
        } else if text.contains("营业收入") {
            Some("营业收入")
        } else if text.contains("利润") {
            Some("利润")
        } else if text.contains("资产") {
            Some("资产")
        } else if text.contains("股东权益") {
            Some("股东权益")
        } else if text.contains("雇员") {
            Some("雇员人数")
        } else {
            None
        };
        if let Some(mapped) = mapped {
            rename.insert(header.clone(), mapped.to_string());
        }
    }
    rename
}

fn fortune_records(rows: &[Vec<String>], header_in_first_row: bool) -> Vec<Value> {
    if rows.is_empty() {
        return Vec::new();
    }
    let (headers, data_rows) = if header_in_first_row {
        (rows[0].clone(), &rows[1..])
    } else {
        let first = &rows[0];
        let looks_like_header = first.iter().any(|text| {
            text.contains("排名") || text.contains("公司") || text.contains("营业收入")
        });
        if looks_like_header {
            (first.clone(), &rows[1..])
        } else {
            (Vec::new(), rows)
        }
    };
    let rename = fortune_rename(&headers);
    let mut records = Vec::new();
    for row in data_rows {
        if row.is_empty() {
            continue;
        }
        let mut unified: Map<String, Value> = FORTUNE_COLUMNS
            .iter()
            .map(|column| ((*column).to_string(), Value::Null))
            .collect();
        for (index, original) in row.iter().enumerate() {
            let column = if index == 0 {
                Some("排名")
            } else if let Some(header) = headers.get(index) {
                rename.get(header).map(String::as_str)
            } else {
                None
            };
            if let Some(column) = column {
                let cleaned = original.trim().replace(",", "");
                let value = if [
                    "排名",
                    "上年排名",
                    "营业收入",
                    "利润",
                    "资产",
                    "股东权益",
                    "雇员人数",
                ]
                .contains(&column)
                {
                    if cleaned.is_empty() || cleaned == "-" {
                        Value::Null
                    } else if let Ok(integer) = cleaned.parse::<i64>() {
                        Value::Number(Number::from(integer))
                    } else if let Ok(float) = cleaned.parse::<f64>() {
                        Number::from_f64(float)
                            .map(Value::Number)
                            .unwrap_or(Value::Null)
                    } else {
                        Value::Null
                    }
                } else {
                    if original.trim().is_empty() {
                        Value::Null
                    } else {
                        Value::String(original.trim().to_string())
                    }
                };
                unified.insert(column.to_string(), value);
            }
        }
        records.push(Value::Object(unified));
    }
    records
}

/// 财富中文网历年《财富》世界500强榜单。
pub async fn alternative_rank_fortune(year: &str) -> Result<Vec<Value>, String> {
    let client = client(None)?;
    let index_html = get_text(&client, FORTUNE_INDEX_URL, "财富500强榜单").await?;
    let document = Html::parse_document(&index_html);
    let slide_selector =
        Selector::parse("div.swiper-slide").map_err(|_| "解析财富500强年份失败".to_string())?;
    let anchor_selector = Selector::parse("a").map_err(|_| "解析财富500强链接失败".to_string())?;
    let mut year_url = std::collections::HashMap::new();
    for slide in document.select(&slide_selector) {
        if let Some(anchor) = slide.select(&anchor_selector).next() {
            let year_name = text_of(anchor);
            if let Some(href) = anchor.value().attr("href") {
                let url = if href.starts_with("http") {
                    href.to_string()
                } else if href.starts_with('/') {
                    format!("https://www.fortunechina.com{}", href)
                } else {
                    format!("https://www.fortunechina.com/fortune500/{}", href)
                };
                year_url.insert(year_name, url);
            }
        }
    }
    year_url.insert(
        "2023".to_string(),
        "https://www.fortunechina.com/fortune500/c/2023-08/02/content_436874.htm".to_string(),
    );
    let url = year_url.get(year).ok_or_else(|| {
        let mut years: Vec<i32> = year_url
            .keys()
            .filter_map(|value| value.parse().ok())
            .collect();
        years.sort();
        if let (Some(min), Some(max)) = (years.first(), years.last()) {
            format!("year 可选 {} 至 {}，收到 {}", min, max, year)
        } else {
            format!("year 不存在，收到 {}", year)
        }
    })?;

    let mut all_records = Vec::new();
    if year.parse::<i32>().unwrap_or(0) < 2007 {
        let html = get_text(&client, url, "财富500强榜单").await?;
        let mut rows = parse_html_table(&html);
        if !rows.is_empty() {
            rows.pop();
        }
        all_records = fortune_records(&rows, true);
    } else if year.parse::<i32>().unwrap_or(0) < 2010 {
        for page in 1..=10 {
            let page_url = if page == 1 {
                url.clone()
            } else {
                url.rsplit_once('.')
                    .map(|(base, extension)| format!("{}_{}.{}", base, page, extension))
                    .unwrap_or_else(|| format!("{}_{}.htm", url.trim_end_matches(".htm"), page))
            };
            let html = get_text(&client, &page_url, "财富500强分页榜单").await?;
            let rows = parse_html_table(&html);
            all_records.extend(fortune_records(&rows, true));
        }
    } else {
        let html = get_text(&client, url, "财富500强榜单").await?;
        let rows = parse_html_table(&html);
        all_records = fortune_records(&rows, false);
    }
    Ok(all_records)
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/rank_forbes",
        tag = "ak",
        params(ForbesQuery),
        responses(
            (status = 200, description = "成功获取福布斯中国榜单"),
            (status = 400, description = "请求参数无效或上游数据源请求失败")
        )
    )
)]
pub async fn get_alternative_rank_forbes(query: web::Query<ForbesQuery>) -> Result<HttpResponse> {
    match alternative_rank_forbes(&query.symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::BadRequest().json(ApiResponse::<Vec<Value>>::error(error))),
    }
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/billionaires_hist_bloomberg",
        tag = "ak",
        params(BloombergQuery),
        responses(
            (status = 200, description = "成功获取彭博亿万富豪指数历史数据"),
            (status = 400, description = "请求参数无效或上游数据源请求失败")
        )
    )
)]
pub async fn get_alternative_billionaires_hist_bloomberg(
    query: web::Query<BloombergQuery>,
) -> Result<HttpResponse> {
    match alternative_billionaires_hist_bloomberg(&query.year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::BadRequest().json(ApiResponse::<Vec<Value>>::error(error))),
    }
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/rank_hurun",
        tag = "ak",
        params(HurunQuery),
        responses(
            (status = 200, description = "成功获取胡润排行榜"),
            (status = 400, description = "请求参数无效或上游数据源请求失败")
        )
    )
)]
pub async fn get_alternative_rank_hurun(query: web::Query<HurunQuery>) -> Result<HttpResponse> {
    match alternative_rank_hurun(&query.indicator, &query.year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::BadRequest().json(ApiResponse::<Vec<Value>>::error(error))),
    }
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/rank_fortune",
        tag = "ak",
        params(FortuneQuery),
        responses(
            (status = 200, description = "成功获取财富世界500强榜单"),
            (status = 400, description = "请求参数无效或上游数据源请求失败")
        )
    )
)]
pub async fn get_alternative_rank_fortune(query: web::Query<FortuneQuery>) -> Result<HttpResponse> {
    match alternative_rank_fortune(&query.year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::BadRequest().json(ApiResponse::<Vec<Value>>::error(error))),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/rank_forbes", web::get().to(get_alternative_rank_forbes))
        .route(
            "/billionaires_hist_bloomberg",
            web::get().to(get_alternative_billionaires_hist_bloomberg),
        )
        .route("/rank_hurun", web::get().to(get_alternative_rank_hurun))
        .route("/rank_fortune", web::get().to(get_alternative_rank_fortune));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fortune_table_is_fixed_and_numeric() {
        let rows = vec![
            vec![
                "排名".to_string(),
                "公司名称".to_string(),
                "营业收入".to_string(),
            ],
            vec!["1".to_string(), "Test Co".to_string(), "12,345".to_string()],
        ];
        let records = fortune_records(&rows, true);
        assert_eq!(records[0]["排名"], 1);
        assert_eq!(records[0]["公司名称"], "Test Co");
        assert_eq!(records[0]["营业收入"], 12345);
        assert_eq!(records[0]["国家"], Value::Null);
    }

    #[test]
    fn hurun_fixed_columns_and_names() {
        let row = serde_json::json!({
            "hs_Rank_Rich_Ranking": 1,
            "hs_Rank_Rich_Wealth": "100",
            "hs_Rank_Rich_ChaName_Cn": "张三",
            "hs_Rank_Rich_ComName_Cn": "公司",
            "hs_Rank_Rich_Industry_Cn": "行业"
        });
        let records = hurun_rename_and_select("胡润百富榜", &[row]);
        assert_eq!(records[0]["排名"], 1);
        assert_eq!(records[0]["财富"], "100");
        assert_eq!(records[0]["姓名"], "张三");
    }
}
