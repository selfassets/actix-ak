//! 真气网空气质量数据接口。

use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse};
use regex::Regex;
use scraper::{Html, Selector};
use serde_json::{json, Map, Value};

const BASE_URL: &str = "https://www.zq12369.com";
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36";
const APP_ID: &str = "a01901d3caba1f362d69474674ce477f";

async fn request_text(
    request: reqwest::RequestBuilder,
    description: &str,
) -> Result<String, String> {
    let response = request
        .send()
        .await
        .map_err(|err| format!("请求真气网{}失败: {}", description, err))?;
    if !response.status().is_success() {
        return Err(format!(
            "真气网{}返回 HTTP 状态码 {}",
            description,
            response.status()
        ));
    }
    response
        .text()
        .await
        .map_err(|err| format!("读取真气网{}响应失败: {}", description, err))
}

fn browser_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|err| format!("构建真气网 HTTP 客户端失败: {}", err))
}

async fn zhenqi_api_get(path: &str) -> Result<Value, String> {
    let client = browser_client()?;
    let token_response = client
        .get(format!("{BASE_URL}/api/token?scope=all"))
        .header("Referer", format!("{BASE_URL}/"))
        .send()
        .await
        .map_err(|err| format!("请求真气网访问令牌失败: {}", err))?;
    if !token_response.status().is_success() {
        return Err(format!(
            "真气网访问令牌接口返回 HTTP 状态码 {}",
            token_response.status()
        ));
    }
    let token_data: Value = token_response
        .json()
        .await
        .map_err(|err| format!("解析真气网访问令牌响应失败: {}", err))?;
    let token = token_data
        .get("token")
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())
        .ok_or_else(|| {
            format!(
                "真气网访问令牌获取失败: {}",
                token_data.get("error").unwrap_or(&token_data)
            )
        })?;

    let response = client
        .get(format!("{BASE_URL}{path}"))
        .header("Referer", format!("{BASE_URL}/"))
        .header("x-zq-token", token)
        .send()
        .await
        .map_err(|err| format!("请求真气网接口 {} 失败: {}", path, err))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|err| format!("读取真气网接口 {} 响应失败: {}", path, err))?;
    let data: Value = serde_json::from_str(&body)
        .map_err(|err| format!("真气网接口 {} 返回非 JSON 数据: {}", path, err))?;
    if !status.is_success() || data.get("ok") == Some(&Value::Bool(false)) {
        let message = data
            .get("error")
            .or_else(|| data.get("message"))
            .and_then(Value::as_str)
            .unwrap_or(&body);
        return Err(format!(
            "真气网接口 {} 返回错误（HTTP {}）：{}",
            path, status, message
        ));
    }
    Ok(data)
}

fn value_as_number(value: &Value) -> Value {
    match value {
        Value::Number(_) => value.clone(),
        Value::String(text) => text
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|number| number.is_finite())
            .map(|number| json!(number))
            .unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

fn object_row(entries: impl IntoIterator<Item = (String, Value)>) -> Value {
    Value::Object(entries.into_iter().collect::<Map<String, Value>>())
}

fn iso_date(date: &str) -> String {
    format!(
        "{}-{}-{}",
        date.get(0..4).unwrap_or(""),
        date.get(4..6).unwrap_or(""),
        date.get(6..).unwrap_or("")
    )
}

fn parse_json_table(text: &str, table_index: usize) -> Result<Vec<Vec<String>>, String> {
    let document = Html::parse_document(text);
    let table_selector =
        Selector::parse("table").map_err(|err| format!("创建 HTML 表格选择器失败: {}", err))?;
    let row_selector =
        Selector::parse("tr").map_err(|err| format!("创建 HTML 行选择器失败: {}", err))?;
    let cell_selector =
        Selector::parse("th, td").map_err(|err| format!("创建 HTML 单元格选择器失败: {}", err))?;
    let table = document
        .select(&table_selector)
        .nth(table_index)
        .ok_or_else(|| format!("真气网 HTML 响应中未找到第 {} 个表格", table_index + 1))?;
    Ok(table
        .select(&row_selector)
        .map(|row| {
            row.select(&cell_selector)
                .map(|cell| cell.text().collect::<String>().trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|row| !row.is_empty())
        .collect())
}

fn html_value(text: &str) -> Value {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        Value::Null
    } else if let Ok(number) = trimmed.parse::<f64>() {
        if number.is_finite() {
            json!(number)
        } else {
            Value::String(trimmed.to_string())
        }
    } else {
        Value::String(trimmed.to_string())
    }
}

async fn city_table() -> Result<Vec<Value>, String> {
    let client = browser_client()?;
    let text = request_text(
        client
            .get(format!("{BASE_URL}/environment.php"))
            .query(&[
                ("date", "2020-05-01"),
                ("tab", "rank"),
                ("order", "DESC"),
                ("type", "DAY"),
            ])
            .header("Referer", format!("{BASE_URL}/")),
        "全部城市列表",
    )
    .await?;
    let rows = parse_json_table(&text, 1)?;
    let headers = rows
        .first()
        .ok_or_else(|| "真气网城市表格没有表头".to_string())?;
    let columns = headers
        .iter()
        .enumerate()
        .filter(|(_, header)| header.as_str() != "降序")
        .map(|(index, header)| (index, header.as_str()))
        .collect::<Vec<_>>();
    let names = [
        "序号",
        "省份",
        "城市",
        "AQI",
        "空气质量",
        "PM2.5浓度",
        "首要污染物",
    ];
    let mut result = Vec::new();
    for (row_number, row) in rows.iter().skip(2).enumerate() {
        let mut values = vec![json!(row_number + 1)];
        values.extend(columns.iter().map(|(index, _)| {
            let value = row.get(*index).map(String::as_str).unwrap_or("");
            html_value(value)
        }));
        if values.len() > names.len() {
            values.truncate(names.len());
        }
        if values.len() < names.len() {
            values.resize(names.len(), Value::Null);
        }
        result.push(object_row(
            names.iter().map(|name| (*name).to_string()).zip(values),
        ));
    }
    Ok(result)
}

async fn rank(date: &str) -> Result<Vec<Value>, String> {
    let date = match date.len() {
        4 => date.to_string(),
        6 => format!(
            "{}-{}",
            date.get(0..4).unwrap_or(""),
            date.get(4..6).unwrap_or("")
        ),
        0 => "实时".to_string(),
        _ => iso_date(date),
    };
    let client = browser_client()?;
    let (params, table_index): (Vec<(&str, &str)>, usize) = if date == "实时" {
        (
            vec![("tab", "rank"), ("order", "DESC"), ("type", "MONTH")],
            0,
        )
    } else if date.matches('-').count() == 2 {
        (
            vec![
                ("date", date.as_str()),
                ("tab", "rank"),
                ("order", "DESC"),
                ("type", "DAY"),
            ],
            1,
        )
    } else if date.matches('-').count() == 1 {
        (
            vec![
                ("month", date.as_str()),
                ("tab", "rank"),
                ("order", "DESC"),
                ("type", "MONTH"),
            ],
            2,
        )
    } else {
        (
            vec![
                ("year", date.as_str()),
                ("tab", "rank"),
                ("order", "DESC"),
                ("type", "YEAR"),
            ],
            3,
        )
    };
    let text = request_text(
        client
            .get(format!("{BASE_URL}/environment.php"))
            .query(&params)
            .header("Referer", format!("{BASE_URL}/")),
        "空气质量排行榜",
    )
    .await?;
    let rows = parse_json_table(&text, table_index)?;
    let headers = rows
        .first()
        .ok_or_else(|| "真气网排行榜没有表头".to_string())?;
    Ok(rows
        .iter()
        .skip(2)
        .map(|row| {
            object_row(headers.iter().enumerate().map(|(index, header)| {
                (
                    header.clone(),
                    html_value(row.get(index).map(String::as_str).unwrap_or("")),
                )
            }))
        })
        .collect())
}

fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    let mut accumulator = 0u32;
    let mut bits = 0u8;
    for byte in input
        .bytes()
        .filter(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
    {
        if byte == b'=' {
            break;
        }
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => continue,
        };
        accumulator = (accumulator << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((accumulator >> bits) as u8);
            accumulator &= (1 << bits) - 1;
        }
    }
    Ok(output)
}

fn encode_base64(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::new();
    for chunk in input.chunks(3) {
        let first = chunk[0];
        let second = *chunk.get(1).unwrap_or(&0);
        let third = *chunk.get(2).unwrap_or(&0);
        output.push(ALPHABET[(first >> 2) as usize] as char);
        output.push(ALPHABET[(((first & 0x03) << 4) | (second >> 4)) as usize] as char);
        output.push(if chunk.len() > 1 {
            ALPHABET[(((second & 0x0f) << 2) | (third >> 6)) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            ALPHABET[(third & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    output
}

fn md5_hex(input: &[u8]) -> String {
    const SHIFT: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    let mut message = input.to_vec();
    let bit_length = (message.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_length.to_le_bytes());

    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for block in message.chunks_exact(64) {
        let mut words = [0u32; 16];
        for (index, bytes) in block.chunks_exact(4).enumerate() {
            words[index] = u32::from_le_bytes(bytes.try_into().unwrap());
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for index in 0..64 {
            let (function, word_index) = match index {
                0..=15 => ((b & c) | (!b & d), index),
                16..=31 => ((d & b) | (!d & c), (5 * index + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * index + 5) % 16),
                _ => (c ^ (b | !d), (7 * index) % 16),
            };
            let next = a
                .wrapping_add(function)
                .wrapping_add(K[index])
                .wrapping_add(words[word_index])
                .rotate_left(SHIFT[index])
                .wrapping_add(b);
            (a, b, c, d) = (d, next, b, c);
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    [a0, b0, c0, d0]
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

async fn watch_point(city: &str, start_date: &str, end_date: &str) -> Result<Vec<Value>, String> {
    let start_date = iso_date(start_date);
    let end_date = iso_date(end_date);
    let method = "GETCITYPOINTAVG";
    let city_param = encode_base64(city.as_bytes());
    let payload = [
        ("appId", APP_ID.to_string()),
        ("method", encode_base64(method.as_bytes())),
        ("city", city_param.clone()),
        ("startTime", encode_base64(start_date.as_bytes())),
        ("endTime", encode_base64(end_date.as_bytes())),
        (
            "secret",
            md5_hex(format!("{APP_ID}{method}{city_param}{start_date}{end_date}").as_bytes()),
        ),
    ];
    let response_text = request_text(
        browser_client()?
            .post(format!("{BASE_URL}/api/zhenqiapi.php"))
            .form(&payload)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/81.0.4044.122 Safari/537.36")
            .header("Referer", format!("{BASE_URL}/")),
        "监测点历史数据",
    )
    .await?;
    let first = decode_base64(&response_text)?;
    let second = decode_base64(
        std::str::from_utf8(&first).map_err(|err| format!("真气网响应解码失败: {}", err))?,
    )?;
    let third = decode_base64(
        std::str::from_utf8(&second).map_err(|err| format!("真气网响应解码失败: {}", err))?,
    )?;
    let decoded = String::from_utf8(third).map_err(|err| format!("真气网响应解码失败: {}", err))?;
    let data: Value = serde_json::from_str(&decoded)
        .map_err(|err| format!("解析真气网监测点数据失败: {}", err))?;
    let rows = data
        .get("rows")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(rows)
}

fn extract_rsc_value(text: &str, key: &str) -> Result<Value, String> {
    let marker = format!("\"{key}\":");
    let start = text
        .find(&marker)
        .ok_or_else(|| format!("真气网页面数据中未找到 {}", key))?
        + marker.len();
    serde_json::Deserializer::from_str(&text[start..])
        .into_iter::<Value>()
        .next()
        .ok_or_else(|| format!("解析真气网页面数据 {} 失败: 数据为空", key))?
        .map_err(|err| format!("解析真气网页面数据 {} 失败: {}", key, err))
}

fn extract_rsc_arrays(text: &str, key: &str) -> Vec<Vec<Value>> {
    let marker = format!("\"{key}\":");
    let mut search_from = 0;
    let mut arrays = Vec::new();
    while let Some(offset) = text[search_from..].find(&marker) {
        let value_start = search_from + offset + marker.len();
        if let Some(Ok(value)) = serde_json::Deserializer::from_str(&text[value_start..])
            .into_iter::<Value>()
            .next()
        {
            if let Some(array) = value.as_array() {
                arrays.push(array.clone());
            }
        }
        search_from = value_start;
        if search_from >= text.len() {
            break;
        }
    }
    arrays
}

async fn rsc_text(path: &str) -> Result<String, String> {
    let text = request_text(
        browser_client()?
            .get(format!("{BASE_URL}{path}"))
            .header("Referer", format!("{BASE_URL}/")),
        &format!("页面 {}", path),
    )
    .await?;
    let regex = Regex::new(r#"self\.__next_f\.push\(\[1,"(.*?)"\]\)"#)
        .map_err(|err| format!("创建真气网页面解析器失败: {}", err))?;
    let chunks = regex
        .captures_iter(&text)
        .filter_map(|capture| capture.get(1).map(|chunk| chunk.as_str()))
        .collect::<String>();
    if chunks.is_empty() {
        return Err(format!(
            "真气网页面 {} 中未找到页面数据，上游可能已改版",
            path
        ));
    }
    serde_json::from_str::<String>(&format!("\"{}\"", chunks))
        .map_err(|err| format!("解析真气网页面 {} 数据失败: {}", path, err))
}

fn map_realtime_row(item: &Value, time: &Value) -> Value {
    let weather = item.get("weather").filter(|value| value.is_object());
    let mut row = Map::new();
    for (name, key) in [
        ("数据时间", None),
        ("城市", Some("city")),
        ("拼音", Some("slug")),
        ("纬度", Some("lat")),
        ("经度", Some("lon")),
        ("AQI", Some("aqi")),
        ("空气质量等级", Some("level")),
        ("首要污染物", Some("primary")),
        ("PM2.5", Some("pm25")),
        ("PM10", Some("pm10")),
        ("SO2", Some("so2")),
        ("NO2", Some("no2")),
        ("CO", Some("co")),
        ("O3", Some("o3")),
    ] {
        row.insert(
            name.to_string(),
            if let Some(key) = key {
                item.get(key).cloned().unwrap_or(Value::Null)
            } else {
                time.clone()
            },
        );
    }
    for (name, key) in [
        ("温度", "temp"),
        ("风向", "wind"),
        ("风力", "windLevel"),
        ("天气", "text"),
    ] {
        row.insert(
            name.to_string(),
            weather
                .and_then(|weather| weather.get(key))
                .cloned()
                .unwrap_or(Value::Null),
        );
    }
    for column in [
        "纬度", "经度", "AQI", "PM2.5", "PM10", "SO2", "NO2", "CO", "O3", "温度", "风力",
    ] {
        if let Some(value) = row.get_mut(column) {
            *value = value_as_number(value);
        }
    }
    Value::Object(row)
}

async fn city_list() -> Result<Vec<Value>, String> {
    let data = zhenqi_api_get("/api/cities").await?;
    Ok(data
        .get("cities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|item| {
            let is_168 = match item.get("is168") {
                Some(Value::Bool(value)) => json!(value),
                Some(Value::Number(value)) => json!(value.as_i64().unwrap_or_default() != 0),
                Some(Value::String(value)) => json!(value == "true" || value == "1"),
                _ => json!(false),
            };
            json!({
                "城市": item.get("name").cloned().unwrap_or(Value::Null),
                "拼音": item.get("slug").cloned().unwrap_or(Value::Null),
                "省份": item.get("province").cloned().unwrap_or(Value::Null),
                "是否168城": is_168,
            })
        })
        .collect())
}

async fn point_data() -> Result<Vec<Value>, String> {
    const COLUMNS: [&str; 16] = [
        "站点名称",
        "城市",
        "区县",
        "纬度",
        "经度",
        "AQI",
        "PM2.5",
        "PM10",
        "SO2",
        "NO2",
        "CO",
        "O3",
        "首要污染物",
        "天气",
        "温度",
        "湿度",
    ];
    const NUMERIC: [&str; 11] = [
        "纬度", "经度", "AQI", "PM2.5", "PM10", "SO2", "NO2", "CO", "O3", "温度", "湿度",
    ];
    let data = zhenqi_api_get("/api/points").await?;
    let time = data.get("time").cloned().unwrap_or(Value::Null);
    let mut result = Vec::new();
    if let Some(rows) = data.get("rows").and_then(Value::as_array) {
        for (row_index, row) in rows.iter().enumerate() {
            let values = row
                .as_array()
                .ok_or_else(|| format!("真气网监测点第 {} 行不是数组", row_index + 1))?;
            if values.len() < COLUMNS.len() {
                return Err("真气网监测点接口返回的数据列数不足".to_string());
            }
            let mut record = Map::new();
            record.insert("数据时间".to_string(), time.clone());
            for (index, name) in COLUMNS.iter().enumerate() {
                let value = if NUMERIC.contains(name) {
                    value_as_number(&values[index])
                } else {
                    values[index].clone()
                };
                record.insert((*name).to_string(), value);
            }
            result.push(Value::Object(record));
        }
    }
    Ok(result)
}

async fn realtime_data() -> Result<Vec<Value>, String> {
    let text = rsc_text("/map").await?;
    let cities = extract_rsc_value(&text, "cities")?;
    let time = extract_rsc_value(&text, "time").unwrap_or(Value::Null);
    Ok(cities
        .as_array()
        .into_iter()
        .flatten()
        .map(|item| map_realtime_row(item, &time))
        .collect())
}

async fn forecast_data() -> Result<Vec<Value>, String> {
    let text = rsc_text("/forecast").await?;
    let dates = extract_rsc_value(&text, "dates")?;
    let labels = extract_rsc_value(&text, "labels")?;
    let rows_list = extract_rsc_arrays(&text, "rows");
    let dates = dates.as_array().cloned().unwrap_or_default();
    let labels = labels.as_array().cloned().unwrap_or_default();
    let mut result = Vec::new();
    for (day_index, rows) in rows_list.iter().enumerate() {
        for item in rows {
            let mut row = Map::new();
            for (name, key) in [
                ("城市", "city"),
                ("AQI下限", "min"),
                ("AQI上限", "max"),
                ("AQI均值", "mid"),
                ("空气质量等级", "level"),
                ("首要污染物", "primary"),
                ("天气", "weather"),
                ("风向", "wind"),
                ("风力", "windLevel"),
                ("温度", "temp"),
                ("纬度", "lat"),
                ("经度", "lon"),
            ] {
                row.insert(
                    name.to_string(),
                    item.get(key).cloned().unwrap_or(Value::Null),
                );
            }
            row.insert(
                "日期".to_string(),
                dates.get(day_index).cloned().unwrap_or(Value::Null),
            );
            row.insert(
                "标签".to_string(),
                labels.get(day_index).cloned().unwrap_or(Value::Null),
            );
            for column in ["AQI下限", "AQI上限", "AQI均值", "风力", "纬度", "经度"] {
                if let Some(value) = row.get_mut(column) {
                    *value = value_as_number(value);
                }
            }
            result.push(Value::Object(row));
        }
    }
    Ok(result)
}

async fn history_data(
    _city: &str,
    _period: &str,
    _start_date: &str,
    _end_date: &str,
) -> Result<Vec<Value>, String> {
    let has_embedded_scripts = ["crypto.js", "outcrypto.js"]
        .iter()
        .all(|name| crate::shared::data::akshare_assets::get(name).is_some());
    if !has_embedded_scripts {
        return Err("真气网历史空气质量接口缺少内置加解密脚本".to_string());
    }
    Err("真气网历史空气质量接口要求读取页面动态 akb33/akb34/akb35/akb36/akb48 并执行随站点变化的 AES/DES 加解密；crypto.js/outcrypto.js 已嵌入 Rust 服务，但当前没有 JavaScript 执行器，无法安全地产生接口参数或解密响应。".to_string())
}

fn json_response(data: Result<Vec<Value>, String>) -> HttpResponse {
    match data {
        Ok(rows) => HttpResponse::Ok().json(ApiResponse::success(rows)),
        Err(error) => HttpResponse::BadGateway().json(ApiResponse::<()>::error(error)),
    }
}

#[derive(serde::Deserialize)]
pub struct WatchPointQuery {
    #[serde(default = "default_city")]
    city: String,
    #[serde(default = "default_watch_start")]
    start_date: String,
    #[serde(default = "default_watch_end")]
    end_date: String,
}

#[derive(serde::Deserialize)]
pub struct HistoryQuery {
    #[serde(default = "default_city")]
    city: String,
    #[serde(default = "default_period")]
    period: String,
    #[serde(default = "default_history_start")]
    start_date: String,
    #[serde(default = "default_history_end")]
    end_date: String,
}

#[derive(serde::Deserialize)]
pub struct RankQuery {
    #[serde(default)]
    date: String,
}

fn default_city() -> String {
    "杭州".to_string()
}
fn default_watch_start() -> String {
    "20261112".to_string()
}
fn default_watch_end() -> String {
    "20261113".to_string()
}
fn default_period() -> String {
    "day".to_string()
}
fn default_history_start() -> String {
    "20260901".to_string()
}
fn default_history_end() -> String {
    "20261028".to_string()
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_air_city_table_zhenqi",
        tag = "ak",
        responses((status = 200, description = "成功获取真气网空气质量城市表"))
    )
)]
pub async fn get_alternative_air_city_table_zhenqi() -> actix_web::Result<HttpResponse> {
    Ok(json_response(city_table().await))
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_air_quality_watch_point_zhenqi",
        tag = "ak",
        params(
            ("city" = String, Query, description = "城市名称"),
            ("start_date" = String, Query, description = "开始日期，格式 YYYYMMDD"),
            ("end_date" = String, Query, description = "结束日期，格式 YYYYMMDD")
        ),
        responses((status = 200, description = "成功获取城市监测点历史数据"))
    )
)]
pub async fn get_alternative_air_quality_watch_point_zhenqi(
    query: web::Query<WatchPointQuery>,
) -> actix_web::Result<HttpResponse> {
    Ok(json_response(
        watch_point(&query.city, &query.start_date, &query.end_date).await,
    ))
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_air_quality_hist_zhenqi",
        tag = "ak",
        params(
            ("city" = String, Query, description = "城市名称"),
            ("period" = String, Query, description = "数据频率：hour、day 或 month"),
            ("start_date" = String, Query, description = "开始日期，格式 YYYYMMDD"),
            ("end_date" = String, Query, description = "结束日期，格式 YYYYMMDD")
        ),
        responses((status = 200, description = "成功获取城市空气质量历史数据"))
    )
)]
pub async fn get_alternative_air_quality_hist_zhenqi(
    query: web::Query<HistoryQuery>,
) -> actix_web::Result<HttpResponse> {
    Ok(json_response(
        history_data(
            &query.city,
            &query.period,
            &query.start_date,
            &query.end_date,
        )
        .await,
    ))
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_air_city_list_zhenqi",
        tag = "ak",
        responses((status = 200, description = "成功获取真气网城市列表"))
    )
)]
pub async fn get_alternative_air_city_list_zhenqi() -> actix_web::Result<HttpResponse> {
    Ok(json_response(city_list().await))
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_air_quality_point_zhenqi",
        tag = "ak",
        responses((status = 200, description = "成功获取全国监测点实时空气质量"))
    )
)]
pub async fn get_alternative_air_quality_point_zhenqi() -> actix_web::Result<HttpResponse> {
    Ok(json_response(point_data().await))
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_air_quality_realtime_zhenqi",
        tag = "ak",
        responses((status = 200, description = "成功获取全国城市实时空气质量"))
    )
)]
pub async fn get_alternative_air_quality_realtime_zhenqi() -> actix_web::Result<HttpResponse> {
    Ok(json_response(realtime_data().await))
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_air_quality_forecast_zhenqi",
        tag = "ak",
        responses((status = 200, description = "成功获取全国城市空气质量预报"))
    )
)]
pub async fn get_alternative_air_quality_forecast_zhenqi() -> actix_web::Result<HttpResponse> {
    Ok(json_response(forecast_data().await))
}

#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_air_quality_rank_zhenqi",
        tag = "ak",
        params(("date" = String, Query, description = "日期：空、YYYYMMDD、YYYYMM 或 YYYY")),
        responses((status = 200, description = "成功获取真气网空气质量排行榜"))
    )
)]
pub async fn get_alternative_air_quality_rank_zhenqi(
    query: web::Query<RankQuery>,
) -> actix_web::Result<HttpResponse> {
    Ok(json_response(rank(&query.date).await))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/alternative_air_city_table_zhenqi",
        web::get().to(get_alternative_air_city_table_zhenqi),
    )
    .route(
        "/alternative_air_quality_watch_point_zhenqi",
        web::get().to(get_alternative_air_quality_watch_point_zhenqi),
    )
    .route(
        "/alternative_air_quality_hist_zhenqi",
        web::get().to(get_alternative_air_quality_hist_zhenqi),
    )
    .route(
        "/alternative_air_city_list_zhenqi",
        web::get().to(get_alternative_air_city_list_zhenqi),
    )
    .route(
        "/alternative_air_quality_point_zhenqi",
        web::get().to(get_alternative_air_quality_point_zhenqi),
    )
    .route(
        "/alternative_air_quality_realtime_zhenqi",
        web::get().to(get_alternative_air_quality_realtime_zhenqi),
    )
    .route(
        "/alternative_air_quality_forecast_zhenqi",
        web::get().to(get_alternative_air_quality_forecast_zhenqi),
    )
    .route(
        "/alternative_air_quality_rank_zhenqi",
        web::get().to(get_alternative_air_quality_rank_zhenqi),
    );
}

#[cfg(test)]
mod tests {
    use super::{decode_base64, encode_base64, extract_rsc_arrays, extract_rsc_value, md5_hex};

    #[test]
    fn base64_round_trips_utf8_data() {
        let encoded = encode_base64("杭州".as_bytes());
        assert_eq!(
            String::from_utf8(decode_base64(&encoded).unwrap()).unwrap(),
            "杭州"
        );
    }

    #[test]
    fn md5_matches_javascript_crypto_asset() {
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
    }

    #[test]
    fn extracts_rsc_json_values_and_repeated_arrays() {
        let data = r#"{"time":"2026-12-30","cities":[{"city":"杭州"}],"rows":[{"city":"杭州"}],"rows":[{"city":"北京"}]}"#;
        assert_eq!(
            extract_rsc_value(data, "time").unwrap(),
            serde_json::json!("2026-12-30")
        );
        assert_eq!(extract_rsc_arrays(data, "rows").len(), 2);
    }
}
