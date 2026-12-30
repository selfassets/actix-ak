use crate::modules::ak::forex::service as em;
use serde_json::{json, Map, Value};
use std::time::{SystemTime, UNIX_EPOCH};

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36",
        )
        .build()
        .map_err(|e| format!("构建外汇 HTTP 客户端失败: {e}"))
}

async fn china_money(path: &str) -> Result<Vec<Value>, String> {
    let url = format!("https://www.chinamoney.com.cn/r/cms/www/chinamoney/data/fx/{path}");
    let response = client()?
        .post(url)
        .header("Referer", "https://www.chinamoney.com.cn/")
        .form(&[("t", timestamp())])
        .send()
        .await
        .map_err(|e| format!("请求中国外汇交易中心失败: {e}"))?;
    let value: Value = response
        .error_for_status()
        .map_err(|e| format!("中国外汇交易中心响应失败: {e}"))?
        .json()
        .await
        .map_err(|e| format!("解析中国外汇交易中心响应失败: {e}"))?;
    value["records"]
        .as_array()
        .cloned()
        .ok_or_else(|| "中国外汇交易中心响应缺少 records".to_string())
}

fn timestamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .to_string()
}

fn row(fields: &[(&str, Value)]) -> Value {
    let mut out = Map::new();
    for (key, value) in fields {
        out.insert((*key).to_string(), value.clone());
    }
    Value::Object(out)
}

fn number(value: &Value) -> Value {
    value
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .map(|n| json!(n))
        .unwrap_or_else(|| value.clone())
}

pub async fn fx_spot_quote() -> Result<Vec<Value>, String> {
    Ok(china_money("rfx-sp-quot.json")
        .await?
        .iter()
        .map(|r| {
            row(&[
                ("货币对", r["ccyPair"].clone()),
                ("买报价", number(&r["bidPrc"])),
                ("卖报价", number(&r["askPrc"])),
            ])
        })
        .collect())
}

pub async fn fx_pair_quote() -> Result<Vec<Value>, String> {
    Ok(china_money("cpair-quot.json")
        .await?
        .iter()
        .map(|r| {
            row(&[
                ("货币对", r["ccyPair"].clone()),
                ("买报价", number(&r["bidPrc"])),
                ("卖报价", number(&r["askPrc"])),
            ])
        })
        .collect())
}

pub async fn fx_swap_quote() -> Result<Vec<Value>, String> {
    let map = [
        ("label_1W", "1周"),
        ("label_1M", "1月"),
        ("label_3M", "3月"),
        ("label_6M", "6月"),
        ("label_9M", "9月"),
        ("label_1Y", "1年"),
    ];
    Ok(china_money("rfx-sw-quot.json")
        .await?
        .iter()
        .map(|r| {
            let mut out = Map::new();
            out.insert("货币对".into(), r["ccyPair"].clone());
            for (source, target) in map {
                out.insert(target.into(), r[source].clone());
            }
            Value::Object(out)
        })
        .collect())
}

pub async fn fx_c_swap_cm() -> Result<Vec<Value>, String> {
    let url =
        "https://www.chinamoney.com.cn/r/cms/www/chinamoney/data/fx/fx-c-sw-curv-USD.CNY.json";
    let response = client()?
        .post(url)
        .form(&[("t", timestamp())])
        .send()
        .await
        .map_err(|e| format!("请求 C-Swap 定盘曲线失败: {e}"))?;
    let value: Value = response
        .error_for_status()
        .map_err(|e| format!("C-Swap 接口响应失败: {e}"))?
        .json()
        .await
        .map_err(|e| format!("解析 C-Swap 响应失败: {e}"))?;
    value["records"]
        .as_array()
        .ok_or_else(|| "C-Swap 响应缺少 records".to_string())
        .map(|records| {
            records
                .iter()
                .map(|r| {
                    row(&[
                        ("日期时间", r["curveTime"].clone()),
                        ("期限品种", r["tenor"].clone()),
                        ("掉期点(Pips)", number(&r["swapPnt"])),
                        ("掉期点数据源", r["dataSource"].clone()),
                        ("全价汇率", number(&r["swapAllPrc"])),
                    ])
                })
                .collect()
        })
}

pub async fn fx_realtime_em() -> Result<Vec<Value>, String> {
    em::forex_spot_em().await
}

pub async fn fx_hist_em(symbol: &str) -> Result<Vec<Value>, String> {
    em::forex_hist_em(symbol).await
}

fn currency_code(symbol: &str) -> Option<&'static str> {
    match symbol {
        "美元" => Some("USD"),
        "英镑" => Some("GBP"),
        "欧元" => Some("EUR"),
        "澳门元" => Some("MOP"),
        "泰国铢" => Some("THB"),
        "菲律宾比索" => Some("PHP"),
        "港币" => Some("HKD"),
        "瑞士法郎" => Some("CHF"),
        "新加坡元" => Some("SGD"),
        "瑞典克朗" => Some("SEK"),
        "丹麦克朗" => Some("DKK"),
        "挪威克朗" => Some("NOK"),
        "日元" => Some("JPY"),
        "加拿大元" => Some("CAD"),
        "澳大利亚元" => Some("AUD"),
        "新西兰元" => Some("NZD"),
        "韩国元" => Some("KRW"),
        _ => None,
    }
}

fn ymd(value: &str) -> Result<String, String> {
    let date = chrono::NaiveDate::parse_from_str(value, "%Y%m%d")
        .map_err(|_| format!("日期格式应为有效的 YYYYMMDD 日期，收到: {value}"))?;
    Ok(date.format("%Y-%m-%d").to_string())
}

fn html_table_rows(html: &str) -> Result<Vec<Value>, String> {
    let doc = scraper::Html::parse_document(html);
    let tr = scraper::Selector::parse("tr").map_err(|e| e.to_string())?;
    let cell = scraper::Selector::parse("th, td").map_err(|e| e.to_string())?;
    let rows: Vec<Vec<String>> = doc
        .select(&tr)
        .map(|r| {
            r.select(&cell)
                .map(|c| c.text().collect::<String>().trim().to_string())
                .collect()
        })
        .filter(|r: &Vec<String>| !r.is_empty())
        .collect();
    let Some(headers) = rows.first() else {
        return Ok(Vec::new());
    };
    let aliases = [
        ("中行汇买价(元)", "中行汇买价"),
        ("中行钞买价(元)", "中行钞买价"),
    ];
    Ok(rows
        .iter()
        .skip(1)
        .filter(|r| r.len() == headers.len())
        .map(|r| {
            let mut out = Map::new();
            for (h, v) in headers.iter().zip(r) {
                let key = aliases
                    .iter()
                    .find(|(source, _)| *source == h)
                    .map(|(_, target)| *target)
                    .unwrap_or(h);
                let value = v
                    .parse::<f64>()
                    .map(Value::from)
                    .unwrap_or_else(|_| Value::String(v.clone()));
                out.insert(key.to_string(), value);
            }
            Value::Object(out)
        })
        .collect())
}

pub async fn fx_boc_rate_sina(symbol: &str, start: &str, end: &str) -> Result<Vec<Value>, String> {
    let code = currency_code(symbol).ok_or_else(|| format!("不支持的中行币种: {symbol}"))?;
    let start = ymd(start)?;
    let end = ymd(end)?;
    let client = client()?;
    let fetch_page = |page: String| {
        let client = client.clone();
        let start = start.clone();
        let end = end.clone();
        async move {
            let response = client
                .get("https://biz.finance.sina.com.cn/forex/forex.php")
                .query(&[
                    ("money_code", code),
                    ("type", "0"),
                    ("startdate", start.as_str()),
                    ("enddate", end.as_str()),
                    ("page", page.as_str()),
                    ("call_type", "ajax"),
                ])
                .send()
                .await
                .map_err(|e| format!("请求中行牌价历史失败: {e}"))?;
            let bytes = response
                .error_for_status()
                .map_err(|e| e.to_string())?
                .bytes()
                .await
                .map_err(|e| e.to_string())?;
            let (html, _, _) = encoding_rs::GBK.decode(&bytes);
            Ok::<String, String>(html.into_owned())
        }
    };
    let first = fetch_page("1".to_string()).await?;
    let doc = scraper::Html::parse_document(&first);
    let selector = scraper::Selector::parse("a.page").map_err(|e| e.to_string())?;
    let pages: Vec<usize> = doc
        .select(&selector)
        .filter_map(|a| a.text().collect::<String>().trim().parse().ok())
        .collect();
    let last_page = pages
        .iter()
        .rev()
        .nth(1)
        .copied()
        .unwrap_or(1)
        .clamp(1, 200);
    let mut result = html_table_rows(&first)?;
    for page in 2..=last_page {
        result.extend(html_table_rows(&fetch_page(page.to_string()).await?)?);
    }
    result.sort_by(|a, b| a["日期"].as_str().cmp(&b["日期"].as_str()));
    Ok(result)
}

pub async fn fx_central_parity_safe(start: &str, end: &str) -> Result<Vec<Value>, String> {
    let start = if start.contains('-') {
        start.to_string()
    } else {
        ymd(start)?
    };
    let end = if end.contains('-') {
        end.to_string()
    } else {
        ymd(end)?
    };
    let response = client()?
        .post("https://www.safe.gov.cn/AppStructured/hlw/RMBQuery.do")
        .form(&[
            ("startDate", start.as_str()),
            ("endDate", end.as_str()),
            ("queryYN", "true"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求 SAFE 中间价失败: {e}"))?;
    let text = response
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    html_table_rows(&text)
}

pub async fn fx_sentiment(start: &str, end: &str) -> Result<Vec<Value>, String> {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let format_date = |value: &str| -> Result<String, String> {
        if value.is_empty() {
            return Ok(today.clone());
        }
        if value.contains('-') {
            return Ok(value.to_string());
        }
        ymd(value)
    };
    let start = format_date(start)?;
    let end = format_date(end)?;
    let response = client()?
        .get("https://datacenter-api.jin10.com/sentiment/datas")
        .query(&[
            ("start_date", start.as_str()),
            ("end_date", end.as_str()),
            ("currency_pair", ""),
        ])
        .header("Origin", "https://datacenter.jin10.com")
        .header(
            "Referer",
            "https://datacenter.jin10.com/reportType/dc_ssi_trends",
        )
        .header("x-app-id", "rU6QIu7JHe2gOUeR")
        .header("x-version", "1.0.0")
        .send()
        .await
        .map_err(|e| format!("请求金十外汇情绪数据失败: {e}"))?;
    let body: Value = response
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    if body["status"] != 200 {
        return Err(format!("金十未返回所请求日期数据: {}", body["message"]));
    }
    let values = &body["data"]["values"];
    let object = values.as_object().ok_or("金十响应缺少 data.values")?;
    Ok(object
        .iter()
        .map(|(date, value)| {
            let mut item = value.as_object().cloned().unwrap_or_default();
            item.insert("date".into(), Value::String(date.clone()));
            Value::Object(item)
        })
        .collect())
}

pub async fn fx_pair_map_investing(symbol: &str) -> Result<Vec<Value>, String> {
    let headers = [
        (
            "Referer",
            "https://cn.investing.com/currencies/single-currency-crosses",
        ),
        ("X-Requested-With", "XMLHttpRequest"),
    ];
    let mut found = None;
    for region_id in ["4", "1", "8", "7", "6"] {
        let response = client()?
            .get("https://cn.investing.com/currencies/Service/region")
            .query(&[("region_ID", region_id), ("currency_ID", "false")])
            .header(headers[0].0, headers[0].1)
            .header(headers[1].0, headers[1].1)
            .send()
            .await
            .map_err(|e| format!("请求 Investing 币种目录失败: {e}"))?;
        let text = response
            .error_for_status()
            .map_err(|e| format!("Investing 请求被拒绝或失败: {e}"))?
            .text()
            .await
            .map_err(|e| e.to_string())?;
        let doc = scraper::Html::parse_document(&text);
        let selector =
            scraper::Selector::parse("[data-sml-id][continentid]").map_err(|e| e.to_string())?;
        for item in doc.select(&selector) {
            let name = item.text().collect::<String>().trim().to_string();
            if name == symbol {
                if let Some(continent) = item.value().attr("continentid") {
                    found = Some(format!("{continent}-{region_id}"));
                    break;
                }
            }
        }
        if found.is_some() {
            break;
        }
    }
    let region = found.ok_or_else(|| format!("Investing 目录中未找到币种: {symbol}"))?;
    let (currency_id, region_id) = region.split_once('-').ok_or("Investing 币种区域编码无效")?;
    let response = client()?
        .get("https://cn.investing.com/currencies/Service/currency")
        .query(&[("region_ID", region_id), ("currency_ID", currency_id)])
        .header(headers[0].0, headers[0].1)
        .header(headers[1].0, headers[1].1)
        .send()
        .await
        .map_err(|e| format!("请求 Investing 货币对失败: {e}"))?;
    let text = response
        .error_for_status()
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    let doc = scraper::Html::parse_document(&text);
    let links = scraper::Selector::parse("a[href]").map_err(|e| e.to_string())?;
    Ok(doc.select(&links).filter_map(|a| {
        let code = a.value().attr("href")?.rsplit('/').next()?;
        Some(json!({"name": a.value().attr("title").unwrap_or("").replace(' ', "-"), "code": code}))
    }).collect())
}

pub async fn fx_quote_baidu(symbol: &str, token: &str) -> Result<Vec<Value>, String> {
    let kind = match symbol {
        "人民币" => "rmb",
        "美元" => "dollar",
        _ => return Err("百度股市通 symbol 仅支持人民币或美元".into()),
    };
    let client = client()?;
    let mut output = Vec::new();
    for page in (0..1000).step_by(20) {
        let response = client
            .get("https://finance.pae.baidu.com/api/getforeignrank")
            .query(&[
                ("type", kind),
                ("pn", &page.to_string()),
                ("rn", "20"),
                ("finClientType", "pc"),
            ])
            .header("Origin", "https://finance.baidu.com")
            .header("Referer", "https://finance.baidu.com/")
            .header("acs-token", token)
            .send()
            .await
            .map_err(|e| format!("请求百度外汇榜单失败: {e}"))?;
        let body: Value = response
            .error_for_status()
            .map_err(|e| format!("百度外汇榜单请求失败: {e}"))?
            .json()
            .await
            .map_err(|e| e.to_string())?;
        if body["Result"]["code"] == 403 {
            return Err("百度风控拒绝请求，请提供浏览器最新 acs-token".into());
        }
        if body["ResultCode"] != "0" {
            return Err(format!("百度返回异常: {}", body["ResultCode"]));
        }
        let rows = body["Result"].as_array().cloned().unwrap_or_default();
        if rows.is_empty() {
            break;
        }
        let len = rows.len();
        output.extend(rows);
        if len < 20 {
            break;
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_sina_date_format() {
        assert_eq!(ymd("20261230").unwrap(), "2026-12-30");
        assert!(ymd("2026-12-30").is_err());
        assert!(ymd("20261301").is_err());
    }

    #[test]
    fn maps_sina_boc_table_headers_and_numeric_values() {
        let rows = html_table_rows(
            "<table><tr><th>日期</th><th>中行汇买价(元)</th><th>中行钞买价(元)</th></tr><tr><td>2026-12-30</td><td>700.5</td><td>699.5</td></tr></table>",
        )
        .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["中行汇买价"], 700.5);
        assert_eq!(rows[0]["中行钞买价"], 699.5);
    }

    #[test]
    fn rejects_unknown_boc_currency() {
        assert!(currency_code("未知货币").is_none());
    }
}
