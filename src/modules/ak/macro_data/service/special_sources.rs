use crate::modules::ak::macro_data::dto::MacroItem;
use chrono::NaiveDate;
use serde_json::Value;
use std::collections::HashMap;

pub async fn fetch_china_social_financing() -> Result<Vec<MacroItem>, String> {
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|error| format!("构建商务部 HTTP 客户端失败: {error}"))?
        .post("https://data.mofcom.gov.cn/datamofcom/front/gnmy/shrzgmQuery")
        .send()
        .await
        .map_err(|error| format!("请求商务部社会融资规模接口失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "商务部社会融资规模接口状态码: {}",
            response.status()
        ));
    }
    let value: Value = response
        .json()
        .await
        .map_err(|error| format!("解析商务部社会融资规模 JSON 失败: {error}"))?;
    let rows = value
        .as_array()
        .ok_or_else(|| "商务部社会融资规模接口未返回数组".to_string())?;
    let mut result = rows
        .iter()
        .map(|row| {
            let object = row
                .as_object()
                .ok_or_else(|| "商务部社会融资规模返回了非对象数据行".to_string())?;
            let mut data = HashMap::new();
            for (key, value) in object {
                let name = match key.as_str() {
                    "date" => "月份",
                    "ndbab" => "其中-未贴现银行承兑汇票",
                    "entrustloan" => "其中-委托贷款",
                    "forcloan" => "其中-委托贷款外币贷款",
                    "rmblaon" => "其中-人民币贷款",
                    "bibae" => "其中-企业债券",
                    "tiosfs" => "社会融资规模增量",
                    "sfinfe" => "其中-非金融企业境内股票融资",
                    "trustloan" => "其中-信托贷款",
                    _ => key,
                };
                data.insert(name.to_string(), value.clone());
            }
            Ok(MacroItem { data })
        })
        .collect::<Result<Vec<_>, String>>()?;
    result.sort_by(|left, right| {
        left.data
            .get("月份")
            .and_then(Value::as_str)
            .cmp(&right.data.get("月份").and_then(Value::as_str))
    });
    Ok(result)
}

pub async fn fetch_china_freight_index() -> Result<Vec<MacroItem>, String> {
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|error| format!("构建新浪 HTTP 客户端失败: {error}"))?
        .get("https://quotes.sina.cn/mac/view/vMacExcle.php")
        .query(&[
            ("cate", "industry"),
            ("event", "22"),
            ("from", "0"),
            ("num", "5000"),
            ("condition", ""),
        ])
        .send()
        .await
        .map_err(|error| format!("请求新浪航贸运价指数失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("新浪航贸运价指数状态码: {}", response.status()));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("读取新浪航贸运价指数响应失败: {error}"))?;
    let text = encoding_rs::GBK.decode(&bytes).0;
    parse_freight_csv(&text)
}

fn parse_freight_csv(text: &str) -> Result<Vec<MacroItem>, String> {
    let lines = text.lines().collect::<Vec<_>>();
    let header = lines
        .get(2)
        .ok_or_else(|| "新浪航贸运价指数缺少列名行".to_string())?;
    let mut columns = header
        .split(", ")
        .map(str::trim)
        .map(str::to_string)
        .collect::<Vec<_>>();
    if columns.len() < 2 {
        return Err("新浪航贸运价指数列名格式无效".to_string());
    }
    columns.pop();

    let mut result = Vec::new();
    for line in lines.iter().skip(3).filter(|line| !line.trim().is_empty()) {
        let mut values = line
            .split(", ")
            .map(str::trim)
            .map(str::to_string)
            .collect::<Vec<_>>();
        if values.len() < columns.len() {
            return Err("新浪航贸运价指数数据行列数不足".to_string());
        }
        values.truncate(columns.len());
        let mut data = HashMap::new();
        for (index, (column, value)) in columns.iter().zip(values).enumerate() {
            let value = if index == 0 {
                Value::String(value)
            } else {
                value
                    .parse::<f64>()
                    .ok()
                    .and_then(serde_json::Number::from_f64)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            };
            data.insert(column.clone(), value);
        }
        result.push(MacroItem { data });
    }
    Ok(result)
}

pub async fn fetch_usa_crude_production() -> Result<Vec<MacroItem>, String> {
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|error| format!("构建金十 HTTP 客户端失败: {error}"))?
        .get("https://cdn.jin10.com/data_center/reports/usa_oil.json")
        .query(&[("_", chrono::Utc::now().timestamp_millis())])
        .send()
        .await
        .map_err(|error| format!("请求美国原油产量数据失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("美国原油产量接口状态码: {}", response.status()));
    }
    let value: Value = response
        .json()
        .await
        .map_err(|error| format!("解析美国原油产量 JSON 失败: {error}"))?;
    let rows = value
        .get("values")
        .and_then(Value::as_object)
        .ok_or_else(|| "美国原油产量接口缺失 values 对象".to_string())?;
    let measures = [
        ("美国国内原油总量", "美国国内原油总量"),
        ("美国本土48州原油产量", "美国本土48州原油产量"),
        ("美国阿拉斯加州原油产量", "美国阿拉斯加州原油产量"),
    ];
    let mut result = Vec::with_capacity(rows.len());
    for (date, row) in rows {
        let mut data = HashMap::new();
        data.insert("日期".to_string(), Value::String(date.clone()));
        for (source_name, label) in measures {
            let values = row
                .get(source_name)
                .and_then(Value::as_array)
                .ok_or_else(|| format!("美国原油产量数据缺少 {source_name}"))?;
            for (index, column) in ["产量", "变化"].iter().enumerate() {
                let value = values.get(index).unwrap_or(&Value::Null);
                data.insert(format!("{label}-{column}"), numeric_json_value(value));
            }
        }
        result.push(MacroItem { data });
    }
    result.sort_by(|left, right| left.data["日期"].as_str().cmp(&right.data["日期"].as_str()));
    Ok(result)
}

pub async fn fetch_baidu_macro_calendar(date: &str) -> Result<Vec<MacroItem>, String> {
    let date = NaiveDate::parse_from_str(date, "%Y%m%d")
        .map_err(|_| "百度经济日历日期必须为 YYYYMMDD".to_string())?;
    let formatted_date = date.format("%Y-%m-%d").to_string();
    let client = reqwest::Client::builder()
        .cookie_store(true)
        .build()
        .map_err(|error| format!("构建百度 HTTP 客户端失败: {error}"))?;
    let landing = baidu_headers(client.get("https://finance.baidu.com/calendar"))
        .send()
        .await
        .map_err(|error| format!("获取百度日历 Cookie 失败: {error}"))?;
    if !landing.status().is_success() {
        return Err(format!("百度日历首页状态码: {}", landing.status()));
    }
    let mut cookies = HashMap::new();
    for cookie in landing.cookies() {
        cookies.insert(cookie.name().to_string(), cookie.value().to_string());
    }
    let html = landing
        .text()
        .await
        .map_err(|error| format!("读取百度日历首页失败: {error}"))?;
    let hm_url = extract_hm_url(&html)?;
    let hm_response = baidu_headers(client.get(&hm_url))
        .send()
        .await
        .map_err(|error| format!("获取百度日历 HMAC Cookie 失败: {error}"))?;
    if !hm_response.status().is_success() {
        return Err(format!("百度 HMAC 脚本状态码: {}", hm_response.status()));
    }
    for cookie in hm_response.cookies() {
        cookies.insert(cookie.name().to_string(), cookie.value().to_string());
    }
    let cookie = ["BAIDUID", "BAIDUID_BFESS", "HMACCOUNT", "HMACCOUNT_BFESS"]
        .iter()
        .map(|name| {
            cookies
                .get(*name)
                .map(|value| format!("{name}={value}"))
                .ok_or_else(|| format!("百度风控未下发 {name} Cookie"))
        })
        .collect::<Result<Vec<_>, _>>()?
        .join("; ");
    let endpoint = "https://finance.pae.baidu.com/sapi/v1/financecalendar";
    let mut rows = Vec::new();
    let mut total = 0usize;
    let mut page = 0usize;
    loop {
        let response = baidu_headers(client.get(endpoint))
            .header(reqwest::header::ORIGIN, "https://finance.baidu.com")
            .header(reqwest::header::COOKIE, &cookie)
            .query(&[
                ("start_date", formatted_date.as_str()),
                ("end_date", formatted_date.as_str()),
                ("pn", &page.to_string()),
                ("rn", "100"),
                ("cate", "economic_data"),
                ("finClientType", "pc"),
            ])
            .send()
            .await
            .map_err(|error| format!("请求百度经济日历失败: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("百度经济日历接口状态码: {}", response.status()));
        }
        let value: Value = response
            .json()
            .await
            .map_err(|error| format!("解析百度经济日历 JSON 失败: {error}"))?;
        let calendar = value
            .get("Result")
            .and_then(|result| result.get("calendarInfo"))
            .and_then(Value::as_array)
            .ok_or_else(|| "百度经济日历缺失 Result.calendarInfo".to_string())?;
        for item in calendar.iter().filter(|item| {
            item.get("date").and_then(Value::as_str) == Some(formatted_date.as_str())
        }) {
            if let Some(count) = item.get("total").and_then(parse_usize) {
                total = count;
            }
            if let Some(list) = item.get("list").and_then(Value::as_array) {
                rows.extend(list.iter().map(map_baidu_calendar_row));
            }
        }
        if page + 1 >= total.div_ceil(100).max(1) {
            break;
        }
        page += 1;
    }
    Ok(rows)
}

fn extract_hm_url(html: &str) -> Result<String, String> {
    let (marker, prefix) = if html.contains("https://hm.baidu.com/hm.js?") {
        ("https://hm.baidu.com/hm.js?", "")
    } else {
        ("//hm.baidu.com/hm.js?", "https:")
    };
    let start = html
        .find(marker)
        .ok_or_else(|| "百度日历首页未包含 hm.js 地址".to_string())?;
    let url_end = html[start..]
        .find(|character: char| matches!(character, '"' | '\'' | '<' | ' ' | ')'))
        .map(|offset| start + offset)
        .unwrap_or(html.len());
    Ok(format!("{prefix}{}", &html[start..url_end]))
}

fn baidu_headers(request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    request
        .header(
            reqwest::header::ACCEPT,
            "application/vnd.finance-web.v1+json",
        )
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36",
        )
        .header(reqwest::header::REFERER, "https://finance.baidu.com/")
}

fn map_baidu_calendar_row(row: &Value) -> MacroItem {
    let fields = [
        ("日期", "date"),
        ("时间", "time"),
        ("国家", "country"),
        ("地区", "region"),
        ("事件", "title"),
        ("统计周期", "timePeriod"),
        ("公布", "pubVal"),
        ("预期", "indicateVal"),
        ("前值", "formerVal"),
        ("重要性", "star"),
    ];
    let mut data = HashMap::new();
    for (name, source) in fields {
        if let Some(value) = row.get(source) {
            let value = if matches!(source, "pubVal" | "indicateVal" | "formerVal" | "star") {
                numeric_json_value(value)
            } else {
                value.clone()
            };
            data.insert(name.to_string(), value);
        }
    }
    MacroItem { data }
}

fn numeric_json_value(value: &Value) -> Value {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|value| value.parse::<f64>().ok()))
        .and_then(serde_json::Number::from_f64)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

fn parse_usize(value: &Value) -> Option<usize> {
    value
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_freight_index_rows() {
        let parsed = parse_freight_csv("title\nline\n日期, BCI, 忽略\n2024-01, 1.5, x\n").unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].data["BCI"], Value::from(1.5));
        assert!(!parsed[0].data.contains_key("忽略"));
    }

    #[test]
    fn maps_baidu_calendar_fields() {
        let row = map_baidu_calendar_row(&serde_json::json!({
            "date": "2025-01-01",
            "pubVal": "2.1",
            "title": "CPI"
        }));
        assert_eq!(row.data["日期"], "2025-01-01");
        assert_eq!(row.data["公布"], 2.1);
        assert_eq!(row.data["事件"], "CPI");
    }
}
