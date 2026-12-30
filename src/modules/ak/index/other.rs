use crate::modules::ak::index::dto::IndexQuery;
use calamine::{open_workbook_auto_from_rs, Data, Reader};
use serde_json::{json, Map, Number, Value};
use std::io::Cursor;

const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

type DataResult = Result<Vec<Value>, String>;

async fn get_bytes(url: &str, query: &[(&str, &str)]) -> DataResultWithBytes {
    let response = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| format!("构建 HTTP 客户端失败: {error}"))?
        .get(url)
        .query(query)
        .send()
        .await
        .map_err(|error| format!("请求上游数据失败: {error}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("上游接口返回状态码: {status}"));
    }
    response
        .bytes()
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|error| format!("读取上游响应失败: {error}"))
}

type DataResultWithBytes = Result<Vec<u8>, String>;

async fn get_json(url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let bytes = get_bytes(url, query).await?;
    serde_json::from_slice(&bytes).map_err(|error| format!("解析上游 JSON 失败: {error}"))
}

async fn post_json(url: &str, form: &[(&str, &str)], referer: &str) -> Result<Value, String> {
    let response = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| format!("构建 HTTP 客户端失败: {error}"))?
        .post(url)
        .header("Origin", "http://index.0256.cn")
        .header("Referer", referer)
        .form(form)
        .send()
        .await
        .map_err(|error| format!("请求中国公路物流运价指数失败: {error}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("中国公路物流运价指数返回状态码: {status}"));
    }
    response
        .json()
        .await
        .map_err(|error| format!("解析中国公路物流运价指数失败: {error}"))
}

fn rows_at(value: &Value, path: &[&str]) -> Vec<Value> {
    let mut current = value;
    for key in path {
        let Some(next) = current.get(*key) else {
            return Vec::new();
        };
        current = next;
    }
    current.as_array().cloned().unwrap_or_default()
}

fn records_from_xls(bytes: Vec<u8>) -> DataResult {
    records_from_xls_with_headers(bytes, None)
}

fn records_from_xls_with_headers(bytes: Vec<u8>, override_headers: Option<&[&str]>) -> DataResult {
    let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes))
        .map_err(|error| format!("打开上游 Excel 文件失败: {error}"))?;
    let sheet = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| "上游 Excel 文件没有工作表".to_string())?;
    let range = workbook
        .worksheet_range(&sheet)
        .map_err(|error| format!("读取上游 Excel 工作表失败: {error}"))?;
    let mut rows = range.rows();
    let first_row = rows
        .next()
        .ok_or_else(|| "上游 Excel 文件没有数据行".to_string())?;
    let headers: Vec<String> = override_headers
        .map(|headers| headers.iter().map(|header| (*header).to_string()).collect())
        .unwrap_or_else(|| {
            first_row
                .iter()
                .enumerate()
                .map(|(index, cell)| {
                    let value = cell_to_value(cell);
                    value
                        .as_str()
                        .filter(|text| !text.trim().is_empty())
                        .map(str::to_owned)
                        .unwrap_or_else(|| format!("列{}", index + 1))
                })
                .collect()
        });
    Ok(rows
        .filter(|row| row.iter().any(|cell| !matches!(cell, Data::Empty)))
        .map(|row| {
            let mut record = Map::new();
            for (index, header) in headers.iter().enumerate() {
                record.insert(
                    header.clone(),
                    row.get(index).map(cell_to_value).unwrap_or(Value::Null),
                );
            }
            Value::Object(record)
        })
        .collect())
}

fn cell_to_value(cell: &Data) -> Value {
    match cell {
        Data::Int(value) => json!(value),
        Data::Float(value) if value.is_finite() => Number::from_f64(*value)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        Data::String(value) => json!(value.trim()),
        Data::Bool(value) => json!(value),
        Data::DateTime(value) => json!(value.to_string()),
        Data::DateTimeIso(value) | Data::DurationIso(value) => json!(value),
        Data::Error(error) => json!(format!("{error:?}")),
        Data::Float(_) | Data::Empty => Value::Null,
    }
}

#[cfg(test)]
fn records_from_values(headers: &[&str], rows: &[Vec<Value>]) -> Vec<Value> {
    rows.iter()
        .map(|row| {
            let mut object = Map::new();
            for (index, header) in headers.iter().enumerate() {
                object.insert(
                    (*header).to_string(),
                    row.get(index).cloned().unwrap_or(Value::Null),
                );
            }
            Value::Object(object)
        })
        .collect()
}

fn text_value(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Null => String::new(),
        _ => value.to_string(),
    }
}

fn numeric_value(value: &Value) -> Value {
    let text = text_value(value).replace(',', "").replace('%', "");
    text.parse::<f64>()
        .ok()
        .and_then(Number::from_f64)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

fn cflp_type(symbol: &str, volume: bool) -> Result<&'static str, String> {
    match symbol {
        "周指数" if !volume => Ok("2"),
        "月指数" => Ok("3"),
        "季度指数" => Ok("4"),
        "年度指数" => Ok("5"),
        _ => Err(format!(
            "不支持的 symbol: {symbol}，可用值为 {}",
            if volume {
                "月指数、季度指数、年度指数"
            } else {
                "周指数、月指数、季度指数、年度指数"
            }
        )),
    }
}

async fn cflp_data(symbol: &str, volume: bool) -> DataResult {
    let kind = cflp_type(symbol, volume)?;
    let (url, form) = if volume {
        (
            "http://index.0256.cn/volume_query.action",
            vec![
                ("type", "1"),
                ("marketId", "1"),
                ("expTypeId", kind),
                ("startDate1", ""),
                ("endDate1", ""),
                ("city", ""),
                ("startDate3", ""),
                ("endDate3", ""),
            ],
        )
    } else {
        (
            "http://index.0256.cn/expcenter_trend.action",
            vec![
                ("marketId", "1"),
                ("attribute1", "5"),
                ("exponentTypeId", kind),
                ("cateId", "2"),
                ("attribute2", "华北"),
                ("city", ""),
                ("startLine", ""),
                ("endLine", ""),
            ],
        )
    };
    let data = post_json(url, &form, "http://index.0256.cn/expx.htm").await?;
    let dates = rows_at(&data, &["chart1", "xLebal"]);
    let base = rows_at(&data, &["chart1", "yLebal"]);
    let mom = rows_at(&data, &["chart2", "yLebal"]);
    let yoy = rows_at(&data, &["chart3", "yLebal"]);
    if dates.is_empty() && data.get("chart1").is_none() {
        return Err("中国公路物流运价指数响应格式异常".to_string());
    }
    Ok((0..dates.len())
        .map(|index| {
            json!({
                "日期": dates[index],
                "定基指数": base.get(index).map(numeric_value).unwrap_or(Value::Null),
                "环比指数": mom.get(index).map(numeric_value).unwrap_or(Value::Null),
                "同比指数": yoy.get(index).map(numeric_value).unwrap_or(Value::Null),
            })
        })
        .collect())
}

pub async fn index_price_cflp(symbol: &str) -> DataResult {
    cflp_data(symbol, false).await
}

pub async fn index_volume_cflp(symbol: &str) -> DataResult {
    cflp_data(symbol, true).await
}

pub async fn index_all_cni() -> DataResult {
    let data = get_json(
        "https://www.cnindex.com.cn/index/indexList",
        &[("channelCode", "-1"), ("rows", "2000"), ("pageNum", "1")],
    )
    .await?;
    let mut output = Vec::new();
    for row in rows_at(&data, &["data", "rows"]) {
        let mut item = Map::new();
        for (source, target) in [
            ("indexcode", "指数代码"),
            ("indexname", "指数简称"),
            ("samplesize", "样本数"),
            ("closeingPoint", "收盘点位"),
            ("percent", "涨跌幅"),
            ("peDynamic", "PE滚动"),
            ("volume", "成交量"),
            ("amount", "成交额"),
            ("totalMarketValue", "总市值"),
            ("freeMarketValue", "自由流通市值"),
        ] {
            let mut value = row.get(source).cloned().unwrap_or(Value::Null);
            if ["volume", "amount", "totalMarketValue", "freeMarketValue"].contains(&source) {
                let divisor = if source == "volume" {
                    100000.0
                } else {
                    100000000.0
                };
                if let Some(number) = numeric_value(&value).as_f64() {
                    value = json!(number / divisor);
                }
            }
            item.insert(target.to_string(), value);
        }
        output.push(Value::Object(item));
    }
    if data.pointer("/data/rows").is_none() {
        return Err("中证指数列表响应格式异常".to_string());
    }
    Ok(output)
}

fn compact_date(value: &str) -> Result<String, String> {
    if value.len() == 8 && value.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(format!("{}-{}-{}", &value[..4], &value[4..6], &value[6..]))
    } else {
        Err(format!("日期格式应为 YYYYMMDD: {value}"))
    }
}

pub async fn index_hist_cni(symbol: &str, start_date: &str, end_date: &str) -> DataResult {
    let start = compact_date(start_date)?;
    let end = compact_date(end_date)?;
    let data = get_json(
        "http://hq.cnindex.com.cn/market/market/getIndexDailyDataWithDataFormat",
        &[
            ("indexCode", symbol),
            ("startDate", &start),
            ("endDate", &end),
            ("frequency", "day"),
        ],
    )
    .await?;
    let Some(rows) = data.pointer("/data/data").and_then(Value::as_array) else {
        return Err("中证指数历史行情响应格式异常".to_string());
    };
    Ok(rows
        .iter()
        .filter_map(Value::as_array)
        .map(|row| {
            json!({
                "日期": row.first().cloned().unwrap_or(Value::Null),
                "开盘价": row.get(3).map(numeric_value).unwrap_or(Value::Null),
                "最高价": row.get(2).map(numeric_value).unwrap_or(Value::Null),
                "最低价": row.get(4).map(numeric_value).unwrap_or(Value::Null),
                "收盘价": row.get(5).map(numeric_value).unwrap_or(Value::Null),
                "涨跌幅": row.get(7).map(|value| numeric_value(value).as_f64().map(|number| json!(number / 100.0)).unwrap_or(Value::Null)).unwrap_or(Value::Null),
                "成交量": row.get(9).map(numeric_value).unwrap_or(Value::Null),
                "成交额": row.get(8).map(numeric_value).unwrap_or(Value::Null),
            })
        })
        .collect())
}

async fn cni_components(symbol: &str) -> DataResult {
    let bytes = get_bytes(
        "https://www.cnindex.com.cn/sample-detail/download-history",
        &[("indexcode", symbol)],
    )
    .await?;
    let mut rows = records_from_xls(bytes)?;
    for row in &mut rows {
        if let Some(object) = row.as_object_mut() {
            if let Some(code) = object.get_mut("样本代码") {
                *code = json!(format!("{:0>6}", text_value(code)));
            }
            if let Some(value) = object.remove("总市值(亿元)") {
                object.insert("总市值".into(), numeric_value(&value));
            }
            if let Some(value) = object.remove("权重（%）") {
                object.insert("权重".into(), numeric_value(&value));
            }
        }
    }
    let columns = ["日期", "样本代码", "样本简称", "所属行业", "总市值", "权重"];
    Ok(rows
        .into_iter()
        .map(|row| {
            let mut output = Map::new();
            for key in columns {
                output.insert(
                    key.to_string(),
                    row.get(key).cloned().unwrap_or(Value::Null),
                );
            }
            Value::Object(output)
        })
        .collect())
}

pub async fn index_detail_cni(symbol: &str) -> DataResult {
    cni_components(symbol).await
}

pub async fn index_detail_hist_cni(symbol: &str) -> DataResult {
    cni_components(symbol).await
}

pub async fn index_hist_csindex(symbol: &str, start_date: &str, end_date: &str) -> DataResult {
    let data = get_json(
        "https://www.csindex.com.cn/csindex-home/perf/index-perf",
        &[
            ("indexCode", symbol),
            ("startDate", start_date),
            ("endDate", end_date),
        ],
    )
    .await?;
    let columns = [
        ("tradeDate", "日期"),
        ("indexCode", "指数代码"),
        ("indexNameCnAll", "指数中文全称"),
        ("indexNameCn", "指数中文简称"),
        ("indexNameEnAll", "指数英文全称"),
        ("indexNameEn", "指数英文简称"),
        ("open", "开盘"),
        ("high", "最高"),
        ("low", "最低"),
        ("close", "收盘"),
        ("change", "涨跌"),
        ("changePct", "涨跌幅"),
        ("tradingVol", "成交量"),
        ("tradingValue", "成交金额"),
        ("consNumber", "样本数量"),
        ("peg", "滚动市盈率"),
    ];
    let rows = data
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "中证指数历史行情响应格式异常".to_string())?;
    Ok(rows
        .iter()
        .map(|row| {
            let mut output = Map::new();
            for (source, target) in columns {
                let mut value = row.get(source).cloned().unwrap_or(Value::Null);
                if [
                    "open",
                    "high",
                    "low",
                    "close",
                    "change",
                    "changePct",
                    "tradingVol",
                    "tradingValue",
                    "consNumber",
                    "peg",
                ]
                .contains(&source)
                {
                    value = numeric_value(&value);
                }
                output.insert(target.into(), value);
            }
            Value::Object(output)
        })
        .collect())
}

pub async fn index_value_csindex(symbol: &str) -> DataResult {
    let url = format!(
        "https://oss-ch.csindex.com.cn/static/html/csindex/public/uploads/file/autofile/indicator/{symbol}indicator.xls"
    );
    let mut rows = records_from_xls_with_headers(
        get_bytes(&url, &[]).await?,
        Some(&[
            "日期",
            "指数代码",
            "指数中文全称",
            "指数中文简称",
            "指数英文全称",
            "指数英文简称",
            "市盈率1",
            "市盈率2",
            "股息率1",
            "股息率2",
        ]),
    )?;
    for row in &mut rows {
        if let Some(object) = row.as_object_mut() {
            for key in ["市盈率1", "市盈率2", "股息率1", "股息率2"] {
                if let Some(value) = object.get_mut(key) {
                    *value = numeric_value(value);
                }
            }
        }
    }
    Ok(rows)
}

pub async fn index_all_csindex() -> DataResult {
    let url = "https://www.csindex.com.cn/csindex-home/exportExcel/indexAll/CH";
    records_from_xls(get_bytes(url, &[]).await?)
}

pub async fn index_stock_cons_csindex(symbol: &str) -> DataResult {
    let url = format!(
        "https://oss-ch.csindex.com.cn/static/html/csindex/public/uploads/file/autofile/cons/{symbol}cons.xls"
    );
    csindex_constituents(get_bytes(&url, &[]).await?, false)
}

pub async fn index_stock_cons_weight_csindex(symbol: &str) -> DataResult {
    let url = format!(
        "https://oss-ch.csindex.com.cn/static/html/csindex/public/uploads/file/autofile/closeweight/{symbol}closeweight.xls"
    );
    csindex_constituents(get_bytes(&url, &[]).await?, true)
}

fn csindex_constituents(bytes: Vec<u8>, with_weight: bool) -> DataResult {
    let mut headers = vec![
        "日期",
        "指数代码",
        "指数名称",
        "指数英文名称",
        "成分券代码",
        "成分券名称",
        "成分券英文名称",
        "交易所",
        "交易所英文名称",
    ];
    if with_weight {
        headers.push("权重");
    }
    let mut rows = records_from_xls_with_headers(bytes, Some(&headers))?;
    for row in &mut rows {
        if let Some(object) = row.as_object_mut() {
            for key in ["指数代码", "成分券代码"] {
                if let Some(value) = object.get_mut(key) {
                    *value = json!(format!("{:0>6}", text_value(value)));
                }
            }
            if with_weight {
                if let Some(value) = object.get_mut("权重") {
                    *value = numeric_value(value);
                }
            }
        }
    }
    Ok(rows)
}

async fn sina_json(url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let bytes = get_bytes(url, query).await?;
    let text = encoding_rs::GBK.decode(&bytes).0;
    let start = text
        .find(['[', '{'])
        .ok_or_else(|| "新浪响应不是 JSON".to_string())?;
    let end = text
        .rfind([']', '}'])
        .ok_or_else(|| "新浪响应 JSON 格式异常".to_string())?;
    serde_json::from_str(&text[start..=end]).map_err(|error| format!("解析新浪 JSON 失败: {error}"))
}

pub async fn index_stock_cons_sina(symbol: &str) -> DataResult {
    let is_hs300 = symbol == "000300";
    let node = if is_hs300 {
        "hs300".to_string()
    } else {
        format!("zhishu_{symbol}")
    };
    let url = if is_hs300 {
        "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData"
    } else {
        "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeDataSimple"
    };
    if !is_hs300 {
        let query = [
            ("page", "1"),
            ("num", "3000"),
            ("sort", "symbol"),
            ("asc", "1"),
            ("node", node.as_str()),
            ("_s_r_a", "setlen"),
        ];
        return sina_json(url, &query)
            .await?
            .as_array()
            .cloned()
            .ok_or_else(|| "新浪成份股响应格式异常".to_string());
    }

    let count_bytes = get_bytes(
        "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeStockCountSimple",
        &[("node", "hs300")],
    )
    .await?;
    let count_data: Value = serde_json::from_slice(&count_bytes)
        .map_err(|error| format!("解析新浪沪深300成份股数量失败: {error}"))?;
    let count = count_data
        .as_u64()
        .or_else(|| count_data.as_str().and_then(|value| value.parse().ok()))
        .ok_or_else(|| "新浪沪深300成份股数量响应格式异常".to_string())?;
    let page_count = (count + 79) / 80;
    let mut output = Vec::new();
    for page in 1..=page_count {
        let page_string = page.to_string();
        let query = [
            ("page", page_string.as_str()),
            ("num", "80"),
            ("sort", "symbol"),
            ("asc", "1"),
            ("node", "hs300"),
            ("symbol", ""),
            ("_s_r_a", "init"),
        ];
        let rows = sina_json(url, &query).await?;
        output.extend(
            rows.as_array()
                .cloned()
                .ok_or_else(|| "新浪沪深300成份股响应格式异常".to_string())?,
        );
    }
    Ok(output)
}

fn html_rows(html: &str, table_index: usize) -> Vec<Vec<String>> {
    let document = scraper::Html::parse_document(html);
    let Ok(tables) = scraper::Selector::parse("table") else {
        return Vec::new();
    };
    let Some(table) = document.select(&tables).nth(table_index) else {
        return Vec::new();
    };
    let Ok(rows) = scraper::Selector::parse("tr") else {
        return Vec::new();
    };
    let Ok(cells) = scraper::Selector::parse("th, td") else {
        return Vec::new();
    };
    table
        .select(&rows)
        .map(|row| {
            row.select(&cells)
                .map(|cell| cell.text().collect::<String>().trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|row| !row.is_empty())
        .collect()
}

pub async fn index_stock_info() -> DataResult {
    let bytes = get_bytes("https://www.joinquant.com/data/dict/indexData", &[]).await?;
    let html = String::from_utf8_lossy(&bytes);
    let rows = html_rows(&html, 0);
    if rows.len() < 2 {
        return Err("聚宽指数目录页面未找到预期的 HTML 表格".to_string());
    }
    Ok(rows
        .into_iter()
        .skip(1)
        .filter(|row| row.len() >= 3)
        .map(|row| {
            json!({
                "index_code": row[0].split('.').next().unwrap_or(&row[0]),
                "display_name": row[1],
                "publish_date": row[2],
            })
        })
        .collect())
}

pub async fn index_stock_cons(symbol: &str) -> DataResult {
    let url = format!(
        "https://vip.stock.finance.sina.com.cn/corp/go.php/vII_NewestComponent/indexid/{symbol}.phtml"
    );
    let bytes = get_bytes(&url, &[]).await?;
    let html = encoding_rs::GBK.decode(&bytes).0;
    let document = scraper::Html::parse_document(&html);
    let link_selector = scraper::Selector::parse("table.table2 a")
        .map_err(|error| format!("解析新浪成份股分页选择器失败: {error}"))?;
    let page_count = document
        .select(&link_selector)
        .filter_map(|anchor| anchor.value().attr("href"))
        .filter_map(|href| {
            href.split("page=")
                .nth(1)
                .and_then(|value| value.split('&').next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .max()
        .unwrap_or(0);

    let mut pages = Vec::new();
    if page_count > 0 {
        for page in 1..=page_count {
            let page_url = format!(
                "https://vip.stock.finance.sina.com.cn/corp/view/vII_NewestComponent.php?page={page}&indexid={symbol}"
            );
            let bytes = get_bytes(&page_url, &[]).await?;
            pages.push(encoding_rs::GBK.decode(&bytes).0.into_owned());
        }
    } else {
        pages.push(html.into_owned());
    }

    let mut output = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for page in pages {
        for item in parse_sina_component_rows(&page)? {
            let code = item["品种代码"].as_str().unwrap_or_default().to_string();
            if seen.insert(code) {
                output.push(item);
            }
        }
    }
    Ok(output)
}

fn parse_sina_component_rows(html: &str) -> Result<Vec<Value>, String> {
    let rows = html_rows(html, 3);
    if rows.is_empty() {
        return Err("新浪指数成份股页面未找到成份股表格".to_string());
    }
    let header_index = rows
        .iter()
        .position(|row| row.iter().any(|cell| cell.trim() == "品种代码"))
        .ok_or_else(|| "新浪指数成份股表格没有品种代码表头".to_string())?;
    let headers = &rows[header_index];
    let code = headers.iter().position(|name| name.trim() == "品种代码");
    let name = headers.iter().position(|name| name.trim() == "品种名称");
    let date = headers.iter().position(|name| name.trim() == "纳入日期");
    let (Some(code), Some(name), Some(date)) = (code, name, date) else {
        return Err("新浪指数成份股表格缺少品种代码、品种名称或纳入日期列".to_string());
    };
    Ok(rows
        .into_iter()
        .skip(header_index + 1)
        .filter_map(|row| {
            let code = row.get(code)?.trim();
            if code.is_empty() {
                return None;
            }
            Some(json!({
                "品种代码": format!("{:0>6}", code),
                "品种名称": row.get(name).cloned().unwrap_or_default(),
                "纳入日期": row.get(date).cloned().unwrap_or_default(),
            }))
        })
        .collect())
}

pub async fn index_commodity_price_sina(symbol: &str) -> DataResult {
    let code = match symbol {
        "波罗的海干散货指数" => "BDI",
        "钢坯价格指数" => "GP",
        "澳大利亚粉矿价格" => "PB",
        _ => {
            return Err(format!(
                "不支持的 symbol: {symbol}，可选值为 波罗的海干散货指数、钢坯价格指数、澳大利亚粉矿价格"
            ))
        }
    };
    let bytes = get_bytes(
        "https://stock.finance.sina.com.cn/futures/api/openapi.php/GoodsIndexService.get_goods_index",
        &[("symbol", code), ("table", "0")],
    )
    .await?;
    let text = encoding_rs::GBK.decode(&bytes).0;
    let data: Value =
        serde_json::from_str(&text).map_err(|error| format!("解析新浪指数响应失败: {error}"))?;
    Ok(rows_at(&data, &["result", "data", "data"])
        .iter()
        .map(|row| {
            json!({
                "日期": row.get("opendate").cloned().unwrap_or(Value::Null),
                "指数": row.get("price").map(numeric_value).unwrap_or(Value::Null),
                "涨跌额": row.get("zde").map(numeric_value).unwrap_or(Value::Null),
                "涨跌幅": row.get("zdf").map(numeric_value).unwrap_or(Value::Null),
            })
        })
        .collect())
}

pub async fn index_wci_drewry(symbol: &str) -> DataResult {
    let series = match symbol {
        "composite" => 0,
        "shanghai-rotterdam" => 1,
        "rotterdam-shanghai" => 2,
        "shanghai-los angeles" => 3,
        "los angeles-shanghai" => 4,
        "shanghai-genoa" => 5,
        "new york-rotterdam" => 6,
        "rotterdam-new york" => 7,
        _ => {
            return Err(format!("不支持的 Drewry WCI symbol: {symbol}"));
        }
    };
    let bytes = get_bytes(
        "https://infogram.com/world-container-index-1h17493095xl4zj",
        &[],
    )
    .await?;
    let html = String::from_utf8_lossy(&bytes);
    let script = html
        .split("window.infographicData")
        .nth(1)
        .and_then(|part| part.find('=').map(|offset| &part[offset + 1..]))
        .and_then(|part| part.split(';').next())
        .map(str::trim)
        .ok_or_else(|| "Drewry 页面未找到 WCI 数据".to_string())?;
    let data: Value = serde_json::from_str(script)
        .map_err(|error| format!("解析 Drewry 页面数据失败: {error}"))?;
    let values = data
        .pointer("/elements/content/content/entities/7a55585f-3fb3-44e6-9b54-beea1cd20b4d/data")
        .and_then(Value::as_array)
        .and_then(|series_data| series_data.get(series))
        .and_then(Value::as_array)
        .ok_or_else(|| "Drewry 页面 WCI 数据结构已变化".to_string())?;
    Ok(values
        .iter()
        .skip(1)
        .filter_map(|row| {
            let date = row.get(0)?.get("value")?.as_str()?;
            let date = chrono::NaiveDate::parse_from_str(date, "%d-%b-%y")
                .map(|date| date.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|_| date.to_string());
            let value = row.get(1)?.get("value")?.clone();
            Some(json!({"date": date, "wci": numeric_value(&value)}))
        })
        .collect())
}

const KQ_SYMBOLS: &[(&str, &str)] = &[
    ("柯桥时尚指数", "root"),
    ("时尚创意指数", "01"),
    ("时尚设计人才数", "0101"),
    ("新花型推出数", "0102"),
    ("创意产品成交数", "0103"),
    ("创意企业数量", "0104"),
    ("时尚活跃度指数", "02"),
    ("电商运行数", "0201"),
    ("时尚平台拓展数", "0201"),
    ("新产品销售额占比", "0201"),
    ("企业合作占比", "0201"),
    ("品牌传播费用", "0201"),
    ("时尚推广度指数", "03"),
    ("国际交流合作次数", "0301"),
    ("企业参展次数", "0302"),
    ("外商驻点数量变化", "0302"),
    ("时尚评价指数", "04"),
];

pub async fn index_kq_fashion(symbol: &str) -> DataResult {
    let code = KQ_SYMBOLS
        .iter()
        .find(|(name, _)| *name == symbol)
        .map(|(_, code)| *code)
        .ok_or_else(|| format!("不支持的 柯桥时尚指数 symbol: {symbol}"))?;
    let data = get_json(
        "http://api.idx365.com/index/project/34/data",
        &[("structCode", code)],
    )
    .await?;
    let rows = data
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "柯桥时尚指数响应格式异常".to_string())?;
    let mut points = rows
        .iter()
        .map(|row| {
            (
                row.get("publishTime").cloned().unwrap_or(Value::Null),
                row.get("indexValue")
                    .map(numeric_value)
                    .unwrap_or(Value::Null),
            )
        })
        .collect::<Vec<_>>();
    points.sort_by(|left, right| left.0.as_str().cmp(&right.0.as_str()));
    let mut previous: Option<f64> = None;
    Ok(points
        .into_iter()
        .map(|(date, value)| {
            let current = value.as_f64();
            let change = current.zip(previous).map(|(current, old)| current - old);
            let change_rate = current
                .zip(previous)
                .and_then(|(current, old)| (old != 0.0).then_some(current / old - 1.0));
            previous = current;
            json!({
                "日期": date,
                "指数": value,
                "涨跌值": change.map(|value| json!(value)).unwrap_or(Value::Null),
                "涨跌幅": change_rate.map(|value| json!(value)).unwrap_or(Value::Null),
            })
        })
        .collect())
}

pub async fn index_us_sox_em() -> DataResult {
    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get";
    let base = [
        ("sortColumns", "REPORT_DATE"),
        ("sortTypes", "-1"),
        ("pageSize", "500"),
        ("pageNumber", "1"),
        ("reportName", "RPT_INDUSTRY_INDEX"),
        (
            "columns",
            "REPORT_DATE,INDICATOR_VALUE,CHANGE_RATE,CHANGERATE_3M,CHANGERATE_6M,CHANGERATE_1Y,CHANGERATE_2Y,CHANGERATE_3Y",
        ),
        ("filter", "(INDICATOR_ID=\"EMI00055562\")"),
        ("source", "WEB"),
        ("client", "WEB"),
    ];
    let first = get_json(url, &base).await?;
    let pages = first
        .pointer("/result/pages")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .min(100) as usize;
    let mut all = Vec::new();
    for page in 1..=pages {
        let page_string = page.to_string();
        let mut query = base.to_vec();
        query[3] = ("pageNumber", &page_string);
        let data = if page == 1 {
            first.clone()
        } else {
            get_json(url, &query).await?
        };
        all.extend(rows_at(&data, &["result", "data"]));
    }
    let columns = [
        ("REPORT_DATE", "日期"),
        ("INDICATOR_VALUE", "最新值"),
        ("CHANGE_RATE", "涨跌幅"),
        ("CHANGERATE_3M", "近3月涨跌幅"),
        ("CHANGERATE_6M", "近6月涨跌幅"),
        ("CHANGERATE_1Y", "近1年涨跌幅"),
        ("CHANGERATE_2Y", "近2年涨跌幅"),
        ("CHANGERATE_3Y", "近3年涨跌幅"),
    ];
    let mut seen = std::collections::HashSet::new();
    let mut output = Vec::new();
    for row in all {
        let identity = row.to_string();
        if !seen.insert(identity) {
            continue;
        }
        let mut item = Map::new();
        for (source, target) in columns {
            let value = row.get(source).cloned().unwrap_or(Value::Null);
            item.insert(
                target.into(),
                if target == "日期" {
                    value
                } else {
                    numeric_value(&value)
                },
            );
        }
        output.push(Value::Object(item));
    }
    output.sort_by(|left, right| left["日期"].as_str().cmp(&right["日期"].as_str()));
    Ok(output)
}

pub async fn index_us_sp500_min(year: &str) -> DataResult {
    let year_num = year
        .parse::<u16>()
        .map_err(|_| format!("S&P 500 分钟数据年份无效: {year}"))?;
    if !(2012..=2018).contains(&year_num) {
        return Err(format!(
            "S&P 500 分钟数据上游仅提供 2012 至 2018 年，暂不支持 {year}"
        ));
    }
    let url = format!(
        "https://github.com/FutureSharks/financial-data/raw/master/pyfinancialdata/data/stocks/histdata/SPXUSD/DAT_ASCII_SPXUSD_M1_{year}.csv"
    );
    let bytes = get_bytes(&url, &[]).await?;
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b';')
        .has_headers(false)
        .from_reader(bytes.as_slice());
    let mut rows = Vec::new();
    for row in reader.records() {
        let row = row.map_err(|error| format!("解析 S&P 500 分钟 CSV 失败: {error}"))?;
        if row.len() < 6 {
            continue;
        }
        rows.push(json!({
            "date": row.get(0).unwrap_or_default(),
            "open": row.get(1).and_then(|value| value.parse::<f64>().ok()).map(|value| json!(value)).unwrap_or(Value::Null),
            "high": row.get(2).and_then(|value| value.parse::<f64>().ok()).map(|value| json!(value)).unwrap_or(Value::Null),
            "low": row.get(3).and_then(|value| value.parse::<f64>().ok()).map(|value| json!(value)).unwrap_or(Value::Null),
            "close": row.get(4).and_then(|value| value.parse::<f64>().ok()).map(|value| json!(value)).unwrap_or(Value::Null),
            "price": row.get(5).and_then(|value| value.parse::<f64>().ok()).map(|value| json!(value)).unwrap_or(Value::Null),
        }));
    }
    Ok(rows)
}

async fn msweet_frame(url: &str, query: &[(&str, &str)], columns: &[&str]) -> DataResult {
    let data = get_json(url, query).await?;
    let dates = data
        .get("category")
        .and_then(Value::as_array)
        .ok_or_else(|| "沐甜数据中心缺少日期分类".to_string())?;
    let values = data
        .get("data")
        .and_then(Value::as_object)
        .ok_or_else(|| "沐甜数据中心缺少指标数据".to_string())?;
    for column in columns {
        if !values.contains_key(*column) {
            return Err(format!("沐甜数据中心响应缺少指标列: {column}"));
        }
    }
    Ok(dates
        .iter()
        .enumerate()
        .map(|(index, date)| {
            let mut row = Map::new();
            row.insert("日期".into(), json!(text_value(date).replace('/', "-")));
            for column in columns {
                let value = values
                    .get(*column)
                    .and_then(Value::as_array)
                    .and_then(|series| series.get(index))
                    .map(|value| {
                        let text = text_value(value).trim().replace("..", ".");
                        numeric_value(&json!(text))
                    })
                    .unwrap_or(Value::Null);
                row.insert((*column).into(), value);
            }
            Value::Object(row)
        })
        .collect())
}

pub async fn index_sugar_msweet() -> DataResult {
    msweet_frame(
        "https://www.msweet.com.cn/eportal/ui",
        &[
            ("struts.portlet.action", "/portlet/price!getSTZSJson.action"),
            ("moduleId", "cb752447cfe24b44b18c7a7e9abab048"),
        ],
        &["综合价格", "原糖价格", "现货价格"],
    )
    .await
}

pub async fn index_inner_quota_sugar_msweet() -> DataResult {
    msweet_frame(
        "https://www.msweet.com.cn/datacenterapply/datacenter/json/JinKongTang.json",
        &[],
        &[
            "利润空间",
            "泰国糖",
            "泰国MA5",
            "巴西MA5",
            "利润MA5",
            "巴西MA10",
            "巴西糖",
            "柳州现货价",
            "广州现货价",
            "泰国MA10",
            "利润MA30",
            "利润MA10",
        ],
    )
    .await
}

pub async fn index_outer_quota_sugar_msweet() -> DataResult {
    msweet_frame(
        "https://www.msweet.com.cn/datacenterapply/datacenter/json/Jkpewlr.json",
        &[],
        &[
            "巴西糖进口成本",
            "泰国糖进口利润空间",
            "巴西糖进口利润空间",
            "泰国糖进口成本",
            "日照现货价",
        ],
    )
    .await
}

pub async fn dispatch(function: &str, query: IndexQuery) -> Option<Result<Vec<Value>, String>> {
    let symbol = query.symbol.unwrap_or_default();
    let response = match function {
        "index_price_cflp" => {
            index_price_cflp(if symbol.is_empty() {
                "周指数"
            } else {
                &symbol
            })
            .await
        }
        "index_volume_cflp" => {
            index_volume_cflp(if symbol.is_empty() {
                "月指数"
            } else {
                &symbol
            })
            .await
        }
        "index_all_cni" => index_all_cni().await,
        "index_hist_cni" => {
            index_hist_cni(
                if symbol.is_empty() { "399001" } else { &symbol },
                query.start_date.as_deref().unwrap_or("20230114"),
                query.end_date.as_deref().unwrap_or("20240114"),
            )
            .await
        }
        "index_detail_cni" => {
            index_detail_cni(if symbol.is_empty() { "399001" } else { &symbol }).await
        }
        "index_detail_hist_cni" => {
            index_detail_hist_cni(if symbol.is_empty() { "399001" } else { &symbol }).await
        }
        "index_hist_csindex" => {
            let end = query
                .end_date
                .unwrap_or_else(|| chrono::Utc::now().format("%Y%m%d").to_string());
            index_hist_csindex(
                if symbol.is_empty() { "000928" } else { &symbol },
                query.start_date.as_deref().unwrap_or("20180526"),
                &end,
            )
            .await
        }
        "index_value_csindex" => {
            index_value_csindex(if symbol.is_empty() { "H30374" } else { &symbol }).await
        }
        "index_all_csindex" => index_all_csindex().await,
        "index_stock_cons_sina" => {
            index_stock_cons_sina(if symbol.is_empty() { "000300" } else { &symbol }).await
        }
        "index_stock_info" => index_stock_info().await,
        "index_stock_cons" => {
            index_stock_cons(if symbol.is_empty() { "399639" } else { &symbol }).await
        }
        "index_stock_cons_csindex" => {
            index_stock_cons_csindex(if symbol.is_empty() { "000300" } else { &symbol }).await
        }
        "index_stock_cons_weight_csindex" => {
            index_stock_cons_weight_csindex(if symbol.is_empty() { "000300" } else { &symbol })
                .await
        }
        "index_commodity_price_sina" => {
            index_commodity_price_sina(if symbol.is_empty() {
                "波罗的海干散货指数"
            } else {
                &symbol
            })
            .await
        }
        "index_wci_drewry" => {
            index_wci_drewry(if symbol.is_empty() {
                "composite"
            } else {
                &symbol
            })
            .await
        }
        "index_kq_fashion" => {
            index_kq_fashion(if symbol.is_empty() {
                "时尚创意指数"
            } else {
                &symbol
            })
            .await
        }
        "index_us_sox_em" => index_us_sox_em().await,
        "index_us_sp500_min" => index_us_sp500_min(query.year.as_deref().unwrap_or("2017")).await,
        "index_sugar_msweet" => index_sugar_msweet().await,
        "index_inner_quota_sugar_msweet" => index_inner_quota_sugar_msweet().await,
        "index_outer_quota_sugar_msweet" => index_outer_quota_sugar_msweet().await,
        _ => return None,
    };
    Some(response)
}

#[cfg(test)]
mod tests {
    use super::{cflp_type, compact_date, records_from_values};
    use serde_json::json;

    #[test]
    fn validates_cflp_symbols_by_source_variant() {
        assert_eq!(cflp_type("周指数", false).unwrap(), "2");
        assert!(cflp_type("周指数", true).is_err());
        assert_eq!(cflp_type("年度指数", true).unwrap(), "5");
    }

    #[test]
    fn normalizes_cni_dates_and_rejects_malformed_input() {
        assert_eq!(compact_date("20230114").unwrap(), "2023-01-14");
        assert!(compact_date("2023-01-14").is_err());
    }

    #[test]
    fn creates_rows_with_nulls_for_missing_cells() {
        let rows = records_from_values(&["date", "price"], &[vec![json!("2025-01-01")]]);
        assert_eq!(rows[0]["date"], json!("2025-01-01"));
        assert!(rows[0]["price"].is_null());
    }
}
