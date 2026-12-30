use crate::modules::ak::cal::dto::{OhlcItem, RvMinuteQuery};
use crate::modules::ak::dto::FredItem;
use crate::modules::ak::service as ak;
use chrono::{NaiveDate, NaiveDateTime};
use regex::Regex;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::sync::{Arc, OnceLock};
use tokio::process::Command;
use tokio::sync::Mutex;
use url::Url;
use zip::ZipArchive;

const FRED_PAGE_URL: &str = "https://research.stlouisfed.org/econ/mccracken/fred-databases/";
const FRED_BASE_URL: &str = "https://www.stlouisfed.org";
const FF_HOME_URL: &str =
    "https://mba.tuck.dartmouth.edu/pages/faculty/ken.french/data_library.html";

#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct ResearchQuery {
    /// EPU/Risk Lab/行情标的代码
    pub symbol: Option<String>,
    /// FRED vintage 年月，格式 YYYY-MM
    pub date: Option<String>,
    /// 分钟行情开始时间
    pub start_date: Option<String>,
    /// 分钟行情结束时间
    pub end_date: Option<String>,
    /// 分钟周期：1、5、15、30 或 60
    pub period: Option<String>,
    /// 复权方式：空字符串、qfq 或 hfq
    pub adjust: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DailyRealizedVolatility {
    pub date: String,
    pub rv: f64,
}

pub fn is_supported_get(function: &str) -> bool {
    matches!(
        function,
        "research_epu_index"
            | "research_ff_crr"
            | "research_fred_md"
            | "research_fred_qd"
            | "research_rv_input_stock_em"
            | "research_rv_input_futures_sina"
            | "research_rv_rlab"
    )
}

pub async fn dispatch_get(function: &str, query: ResearchQuery) -> Result<Value, String> {
    match function {
        "research_epu_index" => to_value(ak::get_article_epu_index(query.symbol).await?),
        "research_ff_crr" => research_ff_crr().await,
        "research_fred_md" => {
            let date = query.date.as_deref().unwrap_or("2026-10");
            to_value(research_fred_vintage("md", date).await?)
        }
        "research_fred_qd" => {
            let date = query.date.as_deref().unwrap_or("2026-10");
            to_value(research_fred_vintage("qd", date).await?)
        }
        "research_rv_input_stock_em" => {
            let rows = research_rv_input_stock_em(query).await?;
            to_value(rows)
        }
        "research_rv_input_futures_sina" => {
            let rows =
                crate::modules::ak::cal::service::rv_from_futures_zh_minute_sina(RvMinuteQuery {
                    symbol: query.symbol,
                    period: query.period,
                    start_date: query.start_date,
                    end_date: query.end_date,
                    adjust: query.adjust,
                })
                .await?;
            to_value(rows)
        }
        "research_rv_rlab" => {
            let mut rows = ak::article_rlab_rv(query.symbol).await?;
            for row in &mut rows {
                if let Ok(date) = NaiveDate::parse_from_str(&row.date, "%Y%m%d") {
                    row.date = date.format("%Y-%m-%d").to_string();
                }
            }
            to_value(rows)
        }
        _ => Err(format!("不支持的 AkShare Research 接口: {function}")),
    }
}

fn to_value<T: Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| format!("序列化研究数据失败: {error}"))
}

async fn research_fred_vintage(kind: &str, date: &str) -> Result<Vec<FredItem>, String> {
    let key = vintage_key(&format!("{date}.csv"))
        .ok_or_else(|| format!("date 应为 YYYY-MM 格式，收到：{date}"))?;
    let folder = if kind == "md" { "monthly" } else { "quarterly" };
    let html = String::from_utf8_lossy(
        &fetch_fred_url(FRED_PAGE_URL, std::time::Duration::from_secs(30)).await?,
    )
    .into_owned();
    let links = fred_links(&html, kind, folder)?;

    let csv_bytes = if let Some(url) = links.csv.get(&key) {
        fetch_fred_url(url, std::time::Duration::from_secs(30)).await?
    } else {
        let archive_url = links
            .archive
            .ok_or_else(|| format!("FRED 数据库主页中未找到历史数据压缩包：{FRED_PAGE_URL}"))?;
        historical_fred_csv(&archive_url, &key).await?
    };

    let csv = String::from_utf8_lossy(&csv_bytes);
    ak::parse_fred_csv(&csv)
}

async fn fetch_fred_url(url: &str, timeout: std::time::Duration) -> Result<Vec<u8>, String> {
    let parsed = Url::parse(url).map_err(|error| format!("FRED URL 无效: {error}"))?;
    if parsed.scheme() != "https"
        || !matches!(
            parsed.host_str(),
            Some("research.stlouisfed.org" | "www.stlouisfed.org")
        )
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(format!("拒绝非受信任的 FRED URL: {url}"));
    }

    let timeout = timeout.as_secs().to_string();
    let output = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-redirs",
            "5",
            "--max-time",
        ])
        .arg(timeout)
        .args([
            "--max-filesize",
            "60000000",
            "--write-out",
            "\n__AK_FINAL_URL__%{url_effective}",
            "--",
        ])
        .arg(url)
        .output()
        .await
        .map_err(|error| format!("启动 curl 获取 FRED 数据失败: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "curl 获取 FRED 数据失败: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }

    let marker = b"\n__AK_FINAL_URL__";
    let marker_index = output
        .stdout
        .windows(marker.len())
        .rposition(|window| window == marker)
        .ok_or_else(|| "curl 响应缺少最终 URL 元数据".to_string())?;
    let final_url = std::str::from_utf8(&output.stdout[marker_index + marker.len()..])
        .map_err(|error| format!("解析 FRED 最终 URL 失败: {error}"))?
        .trim();
    let final_url =
        Url::parse(final_url).map_err(|error| format!("FRED 最终 URL 无效: {error}"))?;
    if final_url.scheme() != "https"
        || !matches!(
            final_url.host_str(),
            Some("research.stlouisfed.org" | "www.stlouisfed.org")
        )
    {
        return Err(format!("FRED 请求重定向到非受信任主机: {final_url}"));
    }
    Ok(output.stdout[..marker_index].to_vec())
}

struct FredLinks {
    csv: HashMap<String, String>,
    archive: Option<String>,
}

fn fred_links(html: &str, kind: &str, folder: &str) -> Result<FredLinks, String> {
    let document = Html::parse_document(html);
    let selector =
        Selector::parse("a[href]").map_err(|error| format!("构建 FRED 链接选择器失败: {error}"))?;
    let base = Url::parse(FRED_BASE_URL).map_err(|error| error.to_string())?;
    let mut links = FredLinks {
        csv: HashMap::new(),
        archive: None,
    };

    for anchor in document.select(&selector) {
        let Some(href) = anchor.value().attr("href") else {
            continue;
        };
        let Ok(url) = base.join(href) else {
            continue;
        };
        if url.host_str() != Some("www.stlouisfed.org") {
            continue;
        }
        let path = url.path();
        let name = path.rsplit('/').next().unwrap_or_default();
        if path.contains(&format!("/fred-md/{folder}/")) && name.ends_with(".csv") {
            if let Some(key) = vintage_key(name) {
                links.csv.insert(key, url.to_string());
            }
        } else if name.starts_with(&format!("historical-vintages-of-fred-{kind}-"))
            && name.ends_with(".zip")
        {
            links.archive = Some(url.to_string());
        }
    }
    Ok(links)
}

type FredArchiveCache = HashMap<String, HashMap<String, Arc<Vec<u8>>>>;
static FRED_ARCHIVE_CACHE: OnceLock<Mutex<FredArchiveCache>> = OnceLock::new();

async fn historical_fred_csv(url: &str, key: &str) -> Result<Vec<u8>, String> {
    let cache = FRED_ARCHIVE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(csv) = cache
        .lock()
        .await
        .get(url)
        .and_then(|vintages| vintages.get(key))
        .cloned()
    {
        return Ok((*csv).clone());
    }

    let bytes = fetch_fred_url(url, std::time::Duration::from_secs(600)).await?;
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| format!("解析 FRED 历史 ZIP 失败: {error}"))?;
    let mut vintages = HashMap::new();
    for index in 0..archive.len() {
        let mut file = archive
            .by_index(index)
            .map_err(|error| format!("读取 FRED ZIP 条目失败: {error}"))?;
        let Some(vintage) = vintage_key(file.name()) else {
            continue;
        };
        let mut content = Vec::new();
        file.read_to_end(&mut content)
            .map_err(|error| format!("解压 FRED vintage {vintage} 失败: {error}"))?;
        vintages.insert(vintage, Arc::new(content));
    }
    let selected = vintages
        .get(key)
        .cloned()
        .ok_or_else(|| format!("FRED vintage {key} 不存在于历史数据包中"))?;
    cache.lock().await.insert(url.to_string(), vintages);
    Ok((*selected).clone())
}

fn vintage_key(name: &str) -> Option<String> {
    static VINTAGE_PATTERN: OnceLock<Regex> = OnceLock::new();
    let pattern = VINTAGE_PATTERN
        .get_or_init(|| Regex::new(r"(\d{4})(?:-rev-|-|m)(\d{1,2})\D*\.csv$").unwrap());
    let captures = pattern.captures(name)?;
    let year = captures.get(1)?.as_str();
    let month: u8 = captures.get(2)?.as_str().parse().ok()?;
    if !(1..=12).contains(&month) {
        return None;
    }
    Some(format!("{year}-{month:02}"))
}

async fn research_ff_crr() -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| format!("构建 Fama-French HTTP 客户端失败: {error}"))?;
    let response = client
        .get(FF_HOME_URL)
        .send()
        .await
        .map_err(|error| format!("请求 Fama-French 数据失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "请求 Fama-French 数据失败，HTTP 状态码: {}",
            response.status()
        ));
    }
    let html = response
        .text()
        .await
        .map_err(|error| format!("读取 Fama-French 页面失败: {error}"))?;
    parse_ff_crr(&html)
}

fn parse_ff_crr(html: &str) -> Result<Value, String> {
    let document = Html::parse_document(html);
    let table_selector =
        Selector::parse("table").map_err(|error| format!("构建表格选择器失败: {error}"))?;
    let tables: Vec<_> = document.select(&table_selector).collect();
    let table = tables
        .get(4)
        .ok_or_else(|| "Fama-French 页面缺少研究组合数据表".to_string())?;
    let row_selector =
        Selector::parse("tr").map_err(|error| format!("构建行选择器失败: {error}"))?;
    let cell_selector =
        Selector::parse("td, th").map_err(|error| format!("构建单元格选择器失败: {error}"))?;
    let rows: Vec<Vec<String>> = table
        .select(&row_selector)
        .map(|row| {
            row.select(&cell_selector)
                .map(|cell| {
                    cell.text()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect()
        })
        .filter(|row: &Vec<String>| !row.is_empty())
        .collect();
    if rows.len() < 4 || rows[0].len() < 4 {
        return Err("Fama-French 研究组合表格结构已变化".to_string());
    }
    let periods = [
        rows[0][1].as_str(),
        rows[0][2].as_str(),
        rows[0][3].as_str(),
    ];
    let mut result = Vec::new();

    for row in rows.iter().take(3).skip(1) {
        if row.len() < 4 {
            return Err("Fama-French 因子数据列数不足".to_string());
        }
        let (group, names) = factor_names(&row[0])?;
        result.push(ff_group_row(&group));
        let values = [
            parse_numbers(&row[1])?,
            parse_numbers(&row[2])?,
            parse_numbers(&row[3])?,
        ];
        if values.iter().any(|items| items.len() != names.len()) {
            return Err(format!("Fama-French 因子列与标签数量不一致: {group}"));
        }
        for (index, name) in names.iter().enumerate() {
            result.push(ff_data_row(
                name,
                periods,
                [values[0][index], values[1][index], values[2][index]],
            ));
        }
    }

    let portfolio_row = rows
        .get(3)
        .filter(|row| row.len() >= 4)
        .ok_or_else(|| "Fama-French 组合收益数据缺失".to_string())?;
    result.push(ff_group_row("Fama/French Research Portfolios"));
    let groups = [
        (
            "Size and Book-to-Market Portfolios",
            "Size and Operating Profitability Portfolios",
        ),
        (
            "Size and Operating Profitability Portfolios",
            "Size and Investment Portfolios",
        ),
        ("Size and Investment Portfolios", ""),
    ];
    let names = portfolio_names(&portfolio_row[0], &groups)?;
    let values = [
        parse_numbers(&portfolio_row[1])?,
        parse_numbers(&portfolio_row[2])?,
        parse_numbers(&portfolio_row[3])?,
    ];
    let name_count = names.iter().map(Vec::len).sum::<usize>();
    if values.iter().any(|items| items.len() != name_count) {
        return Err(format!(
            "Fama-French 组合列与标签数量不一致: {} 个标签，三个数据列分别为 {}、{}、{} 个值",
            name_count,
            values[0].len(),
            values[1].len(),
            values[2].len()
        ));
    }
    for (group_index, (group, _)) in groups.iter().enumerate() {
        result.push(ff_group_row(group));
        for (index, name) in names[group_index].iter().enumerate() {
            let value_index = group_index * 6 + index;
            result.push(ff_data_row(
                name,
                periods,
                [
                    values[0][value_index],
                    values[1][value_index],
                    values[2][value_index],
                ],
            ));
        }
    }
    Ok(Value::Array(result))
}

fn factor_names(label: &str) -> Result<(String, Vec<String>), String> {
    let (group, factors) = label
        .split_once("Factors")
        .ok_or_else(|| format!("无法解析 Fama-French 因子标签: {label}"))?;
    let names: Vec<_> = factors
        .split_whitespace()
        .filter(|name| !name.starts_with('(') && *name != ")")
        .map(str::to_string)
        .collect();
    if names.is_empty() {
        return Err(format!("Fama-French 因子标签为空: {label}"));
    }
    Ok((format!("{group}Factors").trim().to_string(), names))
}

fn portfolio_names(label: &str, groups: &[(&str, &str); 3]) -> Result<Vec<Vec<String>>, String> {
    groups
        .iter()
        .map(|(heading, next)| {
            let start = label
                .find(heading)
                .map(|index| index + heading.len())
                .ok_or_else(|| format!("Fama-French 页面缺少组合分类: {heading}"))?;
            let tail = &label[start..];
            let end = if next.is_empty() {
                tail.len()
            } else {
                tail.find(next)
                    .ok_or_else(|| format!("Fama-French 页面缺少组合分类: {next}"))?
            };
            let words: Vec<_> = tail[..end].split_whitespace().collect();
            if words.len() != 12 {
                return Err(format!("Fama-French 组合分类列数变化: {heading}"));
            }
            Ok(words
                .chunks_exact(2)
                .map(|pair| format!("{} {}", pair[0], pair[1]))
                .collect())
        })
        .collect()
}

fn parse_numbers(input: &str) -> Result<Vec<f64>, String> {
    input
        .split_whitespace()
        .map(|item| {
            item.parse::<f64>()
                .map_err(|error| format!("解析 Fama-French 数值 {item:?} 失败: {error}"))
        })
        .collect()
}

fn ff_group_row(group: &str) -> Value {
    json!({
        "item": group,
        "latest_period": null,
        "latest": null,
        "last_3_months": null,
        "last_12_months": null
    })
}

fn ff_data_row(item: &str, periods: [&str; 3], values: [f64; 3]) -> Value {
    json!({
        "item": item,
        "latest_period": periods[0],
        "latest": values[0],
        "last_3_months": values[1],
        "last_12_months": values[2]
    })
}

async fn research_rv_input_stock_em(query: ResearchQuery) -> Result<Vec<OhlcItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "000001".to_string());
    let start_date = query
        .start_date
        .unwrap_or_else(|| "2021-10-20 09:30:00".to_string());
    let end_date = query
        .end_date
        .unwrap_or_else(|| "2024-11-01 15:00:00".to_string());
    let period = query.period.unwrap_or_else(|| "1".to_string());
    let adjust = query.adjust.unwrap_or_else(|| "hfq".to_string());
    if !matches!(period.as_str(), "1" | "5" | "15" | "30" | "60") {
        return Err(format!("不支持的分钟周期: {period}"));
    }
    let adjust_code = match adjust.as_str() {
        "" => "0",
        "qfq" => "1",
        "hfq" => "2",
        _ => return Err(format!("不支持的复权方式: {adjust}")),
    };
    let start = parse_datetime(&start_date)?;
    let end = parse_datetime(&end_date)?;
    if start > end {
        return Err("start_date 不能晚于 end_date".to_string());
    }
    let market = if symbol.starts_with('6') { "1" } else { "0" };
    let secid = format!("{market}.{symbol}");
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|error| format!("构建东方财富 HTTP 客户端失败: {error}"))?;
    let url = if period == "1" {
        "https://push2his.eastmoney.com/api/qt/stock/trends2/get"
    } else {
        "https://push2his.eastmoney.com/api/qt/stock/kline/get"
    };
    let response = if period == "1" {
        client
            .get(url)
            .query(&[
                ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f11,f12,f13"),
                ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58"),
                ("ut", "7eea3edcaed734bea9cbfc24409ed989"),
                ("ndays", "5"),
                ("iscr", "0"),
                ("secid", secid.as_str()),
            ])
            .send()
            .await
    } else {
        client
            .get(url)
            .query(&[
                ("fields1", "f1,f2,f3,f4,f5,f6"),
                ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
                ("ut", "7eea3edcaed734bea9cbfc24409ed989"),
                ("klt", period.as_str()),
                ("fqt", adjust_code),
                ("secid", secid.as_str()),
                ("beg", "0"),
                ("end", "20500000"),
            ])
            .send()
            .await
    }
    .map_err(|error| format!("请求东方财富分钟行情失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("东方财富分钟行情接口状态码: {}", response.status()));
    }
    let data: Value = response
        .json()
        .await
        .map_err(|error| format!("解析东方财富分钟行情 JSON 失败: {error}"))?;
    let rows = if period == "1" {
        data["data"]["trends"].as_array()
    } else {
        data["data"]["klines"].as_array()
    }
    .ok_or_else(|| "东方财富响应缺少分钟行情数据".to_string())?;

    let mut result = Vec::new();
    for row in rows {
        let Some(raw) = row.as_str() else {
            continue;
        };
        let fields: Vec<_> = raw.split(',').collect();
        if fields.len() < 5 {
            continue;
        }
        let Ok(timestamp) = parse_datetime(fields[0]) else {
            continue;
        };
        if timestamp < start || timestamp > end {
            continue;
        }
        let open = fields[1].parse::<f64>().unwrap_or(0.0);
        let close = fields[2].parse::<f64>().unwrap_or(0.0);
        let high = fields[3].parse::<f64>().unwrap_or(0.0);
        let low = fields[4].parse::<f64>().unwrap_or(0.0);
        if open <= 0.0 || close <= 0.0 || high <= 0.0 || low <= 0.0 {
            continue;
        }
        result.push(OhlcItem {
            date: fields[0].to_string(),
            open,
            high,
            low,
            close,
        });
    }
    Ok(result)
}

fn parse_datetime(value: &str) -> Result<NaiveDateTime, String> {
    for format in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M", "%Y%m%d", "%Y-%m-%d"] {
        if let Ok(datetime) = NaiveDateTime::parse_from_str(value, format) {
            return Ok(datetime);
        }
        if let Ok(date) = NaiveDate::parse_from_str(value, format) {
            return date
                .and_hms_opt(0, 0, 0)
                .ok_or_else(|| format!("无效日期: {value}"));
        }
    }
    Err(format!(
        "无法解析日期时间 {value:?}，请使用 YYYY-MM-DD HH:MM:SS 或 YYYYMMDD"
    ))
}

pub fn research_yz_rv(data: &[OhlcItem]) -> Result<Vec<DailyRealizedVolatility>, String> {
    if data.len() < 3 {
        return Err("计算逐日 Yang-Zhang 波动率至少需要 3 条 OHLC 数据".to_string());
    }
    let mut groups: HashMap<String, Vec<(f64, f64, f64)>> = HashMap::new();
    for index in 1..data.len() {
        let previous = &data[index - 1];
        let current = &data[index];
        if [
            previous.close,
            current.open,
            current.high,
            current.low,
            current.close,
        ]
        .iter()
        .any(|price| !price.is_finite() || *price <= 0.0)
        {
            return Err("OHLC 价格必须为有限正数".to_string());
        }
        let day = ohlc_day(&current.date)?;
        let overnight = (current.open / previous.close).ln();
        let close_open = (current.close / current.open).ln();
        let up = (current.high / current.open).ln();
        let down = (current.low / current.open).ln();
        let rs = up * (up - close_open) + down * (down - close_open);
        groups
            .entry(day)
            .or_default()
            .push((overnight, close_open, rs));
    }
    if groups.is_empty() {
        return Err("缺少可用于计算的日内 OHLC 数据".to_string());
    }
    let n = (data.len() - 1) / groups.len();
    if n <= 1 {
        return Err("每日样本数不足，无法计算 Yang-Zhang 波动率".to_string());
    }
    let n = n as f64;
    let k = 0.34 / (1.34 + (n + 1.0) / (n - 1.0));
    let mut result = Vec::new();
    let mut days: Vec<_> = groups.into_iter().collect();
    days.sort_by(|left, right| left.0.cmp(&right.0));
    for (date, values) in days {
        if values.len() < 2 {
            continue;
        }
        let overnight: Vec<_> = values.iter().map(|value| value.0).collect();
        let close_open: Vec<_> = values.iter().map(|value| value.1).collect();
        let rs_mean = values.iter().map(|value| value.2).sum::<f64>() / values.len() as f64;
        let variance = |samples: &[f64]| {
            let mean = samples.iter().sum::<f64>() / samples.len() as f64;
            samples
                .iter()
                .map(|sample| (sample - mean).powi(2))
                .sum::<f64>()
                / (samples.len() - 1) as f64
        };
        let volatility_squared =
            (1.0 - k) * rs_mean + variance(&overnight) + k * variance(&close_open);
        if !volatility_squared.is_finite() || volatility_squared < -1e-14 {
            return Err(format!("日期 {date} 的 Yang-Zhang 方差无效"));
        }
        result.push(DailyRealizedVolatility {
            date,
            rv: volatility_squared.max(0.0).sqrt(),
        });
    }
    Ok(result)
}

fn ohlc_day(value: &str) -> Result<String, String> {
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        return Ok(date.format("%Y-%m-%d").to_string());
    }
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y%m%d") {
        return Ok(date.format("%Y-%m-%d").to_string());
    }
    for format in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M"] {
        if let Ok(datetime) = NaiveDateTime::parse_from_str(value, format) {
            return Ok(datetime.date().format("%Y-%m-%d").to_string());
        }
    }
    Err(format!("无法从 OHLC 日期解析交易日: {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn fred_fetch_rejects_untrusted_hosts() {
        let error = fetch_fred_url(
            "https://example.com/data.csv",
            std::time::Duration::from_secs(1),
        )
        .await
        .expect_err("untrusted FRED host must be rejected");
        assert!(error.contains("非受信任的 FRED URL"));
    }

    #[test]
    fn research_yz_rv_returns_one_row_per_day() {
        let data = vec![
            OhlcItem {
                date: "2024-01-02 09:30:00".to_string(),
                open: 100.0,
                high: 101.0,
                low: 99.0,
                close: 100.5,
            },
            OhlcItem {
                date: "2024-01-02 09:35:00".to_string(),
                open: 100.5,
                high: 102.0,
                low: 100.0,
                close: 101.0,
            },
            OhlcItem {
                date: "2024-01-02 09:40:00".to_string(),
                open: 101.0,
                high: 102.0,
                low: 100.5,
                close: 101.2,
            },
            OhlcItem {
                date: "2024-01-03 09:30:00".to_string(),
                open: 101.0,
                high: 102.0,
                low: 100.5,
                close: 101.5,
            },
            OhlcItem {
                date: "2024-01-03 09:35:00".to_string(),
                open: 101.5,
                high: 103.0,
                low: 101.0,
                close: 102.0,
            },
            OhlcItem {
                date: "2024-01-03 09:40:00".to_string(),
                open: 102.0,
                high: 103.0,
                low: 101.5,
                close: 102.5,
            },
        ];
        let result = research_yz_rv(&data).expect("daily RV should compute");
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].date, "2024-01-02");
        assert!(result.iter().all(|row| row.rv.is_finite()));
    }

    #[test]
    fn vintage_key_accepts_upstream_filename_variants() {
        assert_eq!(vintage_key("2020-01.csv").as_deref(), Some("2020-01"));
        assert_eq!(
            vintage_key("FRED-MD-2025m08.csv").as_deref(),
            Some("2025-08")
        );
        assert_eq!(
            vintage_key("2026-rev-08-md.csv").as_deref(),
            Some("2026-08")
        );
        assert_eq!(vintage_key("2026-13.csv"), None);
    }

    #[test]
    fn fred_links_separates_direct_vintages_and_history_archives() {
        let html = r#"
          <a href="/media/fred-md/monthly/2026-01-md.csv">current</a>
          <a href="/media/historical-vintages-of-fred-md-2025.zip">history</a>
        "#;
        let links = fred_links(html, "md", "monthly").expect("FRED links should parse");
        assert!(links.csv.contains_key("2026-01"));
        assert!(links
            .archive
            .unwrap()
            .ends_with("historical-vintages-of-fred-md-2025.zip"));
    }

    #[test]
    fn ff_parser_expands_factor_and_portfolio_rows() {
        let html = r#"
        <table></table><table></table><table></table><table></table>
        <table>
          <tr><td></td><td>October 2026</td><td>Last 3 Months</td><td>Last 12 Months</td></tr>
          <tr><td>Fama/French 3 Research Factors Rm-Rf SMB HML</td><td>1 2 3</td><td>4 5 6</td><td>7 8 9</td></tr>
          <tr><td>Fama/French 5 Research Factors (2x3) Rm-Rf SMB HML RMW CMA</td><td>1 2 3 4 5</td><td>4 5 6 7 8</td><td>7 8 9 10 11</td></tr>
          <tr><td>Fama/French Research Portfolios Size and Book-to-Market Portfolios Small Value Small Neutral Small Growth Big Value Big Neutral Big Growth Size and Operating Profitability Portfolios Small Robust Small Neutral Small Weak Big Robust Big Neutral Big Weak Size and Investment Portfolios Small Conservative Small Neutral Small Aggressive Big Conservative Big Neutral Big Aggressive</td><td>1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18</td><td>1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18</td><td>1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18</td></tr>
        </table>"#;
        let parsed = parse_ff_crr(html).expect("FF table should parse");
        assert_eq!(parsed.as_array().unwrap().len(), 32);
        assert_eq!(parsed[1]["item"], "Rm-Rf");
        assert_eq!(parsed[1]["latest"], 1.0);
        assert_eq!(parsed[12]["item"], "Small Value");
    }
}
