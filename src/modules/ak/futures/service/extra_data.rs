//! Supplementary futures reports not covered by the exchange-specific services.

use crate::modules::ak::macro_data::dto::MacroItem;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

fn item(data: Map<String, Value>) -> MacroItem {
    MacroItem {
        data: data.into_iter().collect(),
    }
}

async fn get_json(url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|error| format!("构建期货数据客户端失败: {error}"))?
        .get(url)
        .query(query)
        .send()
        .await
        .map_err(|error| format!("请求期货数据失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("期货数据接口 HTTP 状态码: {}", response.status()));
    }
    response
        .json()
        .await
        .map_err(|error| format!("解析期货数据 JSON 失败: {error}"))
}

fn parse_report_value(value: &Value) -> Result<Vec<Value>, String> {
    if let Some(values) = value.as_array() {
        return Ok(values.clone());
    }
    if let Some(text) = value.as_str() {
        if text.trim().is_empty() {
            return Ok(vec![json!(0), json!(0), json!(0)]);
        }
        let parsed: Value =
            serde_json::from_str(text).map_err(|error| format!("解析 CFTC 持仓值失败: {error}"))?;
        return parsed
            .as_array()
            .cloned()
            .ok_or_else(|| "CFTC 持仓值不是数组".to_string());
    }
    if value.is_null() {
        return Ok(vec![json!(0), json!(0), json!(0)]);
    }
    Err("CFTC 持仓值格式不受支持".to_string())
}

async fn cftc_report(report: &str) -> Result<Vec<MacroItem>, String> {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| format!("读取系统时间失败: {error}"))?
        .as_millis()
        .to_string();
    let url = format!("https://cdn.jin10.com/data_center/reports/{report}.json");
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|error| format!("构建 CFTC 客户端失败: {error}"))?
        .get(url)
        .query(&[("_", timestamp.as_str())])
        .send()
        .await
        .map_err(|error| format!("请求 CFTC 持仓报告失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("CFTC 接口 HTTP 状态码: {}", response.status()));
    }
    let body: Value = response
        .json()
        .await
        .map_err(|error| format!("解析 CFTC 持仓报告失败: {error}"))?;
    let labels = body
        .get("keys")
        .and_then(Value::as_array)
        .ok_or_else(|| "CFTC 报告缺少 keys".to_string())?
        .iter()
        .map(|value| {
            value
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| "CFTC 报告类别缺少名称".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let values = body
        .get("values")
        .and_then(Value::as_object)
        .ok_or_else(|| "CFTC 报告缺少 values".to_string())?;
    let mut instruments = values.keys().cloned().collect::<Vec<_>>();
    instruments.sort();
    let mut rows = Vec::with_capacity(instruments.len());
    for instrument in instruments {
        let dates = values[&instrument]
            .as_object()
            .ok_or_else(|| format!("CFTC {instrument} 的日期数据格式错误"))?;
        let mut data = Map::new();
        data.insert("日期".to_string(), Value::String(instrument));
        let mut date_keys = dates.keys().cloned().collect::<Vec<_>>();
        date_keys.sort();
        for date in date_keys {
            let report_values = parse_report_value(&dates[&date])?;
            for (index, label) in labels.iter().enumerate() {
                if let Some(value) = report_values.get(index) {
                    let number = value
                        .as_f64()
                        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
                        .map(Value::from)
                        .unwrap_or(Value::Null);
                    data.insert(format!("{date}-{label}"), number);
                }
            }
        }
        rows.push(item(data));
    }
    Ok(rows)
}

pub async fn futures_cftc_currency_noncommercial_holding_js() -> Result<Vec<MacroItem>, String> {
    cftc_report("cftc_4").await
}

pub async fn futures_cftc_commodity_noncommercial_holding_js() -> Result<Vec<MacroItem>, String> {
    cftc_report("cftc_2").await
}

pub async fn futures_cftc_currency_commercial_holding_js() -> Result<Vec<MacroItem>, String> {
    cftc_report("cftc_3").await
}

pub async fn futures_cftc_commodity_commercial_holding_js() -> Result<Vec<MacroItem>, String> {
    cftc_report("cftc_1").await
}

pub async fn futures_cme_metal_volume_js() -> Result<Vec<MacroItem>, String> {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| format!("读取系统时间失败: {error}"))?
        .as_millis()
        .to_string();
    let body = get_json(
        "https://cdn.jin10.com/data_center/reports/cme_3.json",
        &[("_", timestamp.as_str())],
    )
    .await?;
    let values = body
        .get("values")
        .and_then(Value::as_object)
        .ok_or_else(|| "CME 报告缺少 values".to_string())?;
    let mut rows = Vec::new();
    for (date, entries) in values {
        let entries = entries
            .as_array()
            .ok_or_else(|| format!("CME {date} 数据格式错误"))?;
        for entry in entries {
            let fields = entry
                .as_array()
                .ok_or_else(|| format!("CME {date} 行数据不是数组"))?;
            if fields.len() < 6 {
                return Err(format!("CME {date} 行字段不足"));
            }
            let mut data = Map::new();
            data.insert("日期".to_string(), Value::String(date.clone()));
            data.insert(
                "品种".to_string(),
                Value::String(format!("{}-{}", fields[0], fields[1])),
            );
            data.insert("成交量".to_string(), fields[5].clone());
            rows.push(item(data));
        }
    }
    rows.sort_by(|left, right| {
        left.data
            .get("日期")
            .and_then(Value::as_str)
            .cmp(&right.data.get("日期").and_then(Value::as_str))
    });
    Ok(rows)
}

async fn hog_data(url: &str, params: &[(&str, &str)]) -> Result<Value, String> {
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|error| format!("构建生猪数据客户端失败: {error}"))?
        .post(url)
        .query(params)
        .send()
        .await
        .map_err(|error| format!("请求生猪数据失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("生猪数据接口 HTTP 状态码: {}", response.status()));
    }
    response
        .json()
        .await
        .map_err(|error| format!("解析生猪数据失败: {error}"))
}

fn hog_row(row: &Value, columns: &[&str]) -> Result<MacroItem, String> {
    let mut data = HashMap::new();
    if let Some(object) = row.as_object() {
        for (key, value) in object {
            data.insert(key.clone(), value.clone());
        }
    } else if let Some(values) = row.as_array() {
        for (column, value) in columns.iter().zip(values) {
            data.insert((*column).to_string(), value.clone());
        }
    } else {
        return Err("生猪数据行既不是对象也不是数组".to_string());
    }
    Ok(MacroItem { data })
}

async fn hog_simple(
    symbol: &str,
    choices: &[(&str, &str, &str)],
    endpoint: &str,
) -> Result<Vec<MacroItem>, String> {
    let (param, field) = choices
        .iter()
        .find(|(choice, _, _)| *choice == symbol)
        .map(|(_, param, field)| (*param, *field))
        .ok_or_else(|| format!("不支持的 symbol: {symbol}"))?;
    let body = hog_data(
        endpoint,
        &[("ptype", param), ("areano", "-1"), ("datetype", "0")],
    )
    .await?;
    let rows = body
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "生猪数据接口缺少 data 数组".to_string())?;
    rows.iter()
        .map(|row| {
            let date = row
                .get("pricedate")
                .or_else(|| row.get("date"))
                .cloned()
                .unwrap_or(Value::Null);
            let value = row.get(field).cloned().unwrap_or(Value::Null);
            Ok(item(Map::from_iter([
                ("date".to_string(), date),
                ("value".to_string(), value),
            ])))
        })
        .collect()
}

pub async fn futures_hog_core(symbol: &str) -> Result<Vec<MacroItem>, String> {
    hog_simple(
        symbol,
        &[
            ("外三元", "1", "pigprice"),
            ("内三元", "2", "pig_in"),
            ("土杂猪", "3", "pig_local"),
        ],
        "https://xt.yangzhu.vip/data/getzhujiahitsdata",
    )
    .await
}

pub async fn futures_hog_cost(symbol: &str) -> Result<Vec<MacroItem>, String> {
    match symbol {
        "玉米" | "豆粕" => {
            hog_simple(
                symbol,
                &[("玉米", "4", "maizeprice"), ("豆粕", "5", "bean")],
                "https://xt.yangzhu.vip/data/getzhujiahitsdata",
            )
            .await
        }
        "二元母猪价格" | "仔猪价格" => {
            let ptype = if symbol == "二元母猪价格" {
                "1"
            } else {
                "2"
            };
            let body = hog_data(
                "https://xt.yangzhu.vip/data/getmapdata",
                &[("ptype", ptype), ("areano", "-1")],
            )
            .await?;
            body.get("data")
                .and_then(Value::as_array)
                .ok_or_else(|| "生猪成本数据缺少 data 数组".to_string())?
                .iter()
                .map(|row| hog_row(row, &["date", "value"]))
                .collect()
        }
        _ => Err(format!("不支持的 symbol: {symbol}")),
    }
}

pub async fn futures_hog_supply(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let (ptype, columns) = match symbol {
        "猪肉批发价" => ("3", vec!["date", "item", "value"]),
        "储备冻猪肉" => ("4", vec!["date", "value"]),
        "饲料原料数据" => (
            "5",
            vec![
                "周期",
                "大豆进口金额",
                "大豆播种面积",
                "玉米进口金额",
                "玉米播种面积",
            ],
        ),
        "白条肉" => ("6", vec!["周期", "白条肉平均出厂价格", "环比", "同比"]),
        "生猪产能" => (
            "7",
            vec!["周期", "能繁母猪存栏", "猪肉产量", "生猪存栏", "生猪出栏"],
        ),
        "育肥猪" => ("9", vec!["date", "benzhou"]),
        "肉类价格指数" => ("10", vec!["date", "item", "value"]),
        "猪粮比价" => ("11", vec!["date", "value"]),
        _ => return Err(format!("不支持的 symbol: {symbol}")),
    };
    let body = hog_data(
        "https://xt.yangzhu.vip/data/getmapdata",
        &[("ptype", ptype), ("areano", "-1")],
    )
    .await?;
    let rows = body
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "生猪供应数据缺少 data 数组".to_string())?;
    rows.iter()
        .map(|row| {
            let mut item = hog_row(row, &columns)?;
            if matches!(symbol, "猪肉批发价" | "肉类价格指数") {
                item.data.remove("item");
            }
            if symbol == "育肥猪" {
                if let Some(value) = item.data.remove("benzhou") {
                    item.data.insert("value".to_string(), value);
                }
            }
            Ok(item)
        })
        .collect()
}

pub async fn futures_hog_spot_price() -> Result<Vec<MacroItem>, String> {
    let body = get_json(
        "https://hqb.nxin.com/pigindex/getPigIndexChart.shtml",
        &[("regionId", "0")],
    )
    .await?;
    let rows = body
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "行情宝响应缺少 data 数组".to_string())?;
    let columns = [
        "日期",
        "指数",
        "4个月均线",
        "6个月均线",
        "12个月均线",
        "预售均价",
        "成交均价",
        "成交均重",
    ];
    rows.iter()
        .map(|row| {
            let values = row
                .as_array()
                .ok_or_else(|| "行情宝数据行不是数组".to_string())?;
            if values.len() < columns.len() {
                return Err("行情宝数据行字段不足".to_string());
            }
            let timestamp = values[0]
                .as_i64()
                .or_else(|| values[0].as_str().and_then(|value| value.parse().ok()))
                .ok_or_else(|| "行情宝日期不是毫秒时间戳".to_string())?;
            let offset = chrono::FixedOffset::east_opt(8 * 3600)
                .ok_or_else(|| "行情宝日期时区无效".to_string())?;
            let date = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(timestamp)
                .ok_or_else(|| "行情宝日期超出有效范围".to_string())?
                .with_timezone(&offset)
                .format("%Y-%m-%d")
                .to_string();
            let mut data = Map::new();
            data.insert(columns[0].to_string(), Value::String(date));
            for (column, value) in columns.iter().skip(1).zip(values.iter().skip(1)) {
                let number = value
                    .as_f64()
                    .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
                    .map(Value::from)
                    .unwrap_or(Value::Null);
                data.insert((*column).to_string(), number);
            }
            Ok(item(data))
        })
        .collect()
}

async fn eastmoney_contract_catalog() -> Result<Vec<Value>, String> {
    let url = "https://futsse-static.eastmoney.com/redis";
    let exchanges = get_json(url, &[("msgid", "gnweb")]).await?;
    let exchanges = exchanges
        .as_array()
        .ok_or_else(|| "东方财富期货品种表不是数组".to_string())?;
    let mut contracts = Vec::new();
    for exchange in exchanges {
        let market = exchange
            .get("mktid")
            .and_then(Value::as_i64)
            .ok_or_else(|| "东方财富期货品种表缺少市场代码".to_string())?
            .to_string();
        let market_data = get_json(url, &[("msgid", market.as_str())]).await?;
        let pages = market_data
            .as_array()
            .ok_or_else(|| format!("东方财富市场 {market} 品种目录不是数组"))?
            .len();
        for page in 1..=pages {
            let message = format!("{market}_{page}");
            let rows = get_json(url, &[("msgid", message.as_str())]).await?;
            if let Some(rows) = rows.as_array() {
                contracts.extend(rows.iter().cloned());
            }
        }
    }
    if contracts.is_empty() {
        return Err("东方财富期货品种表为空".to_string());
    }
    Ok(contracts)
}

pub async fn futures_hist_table_em() -> Result<Vec<MacroItem>, String> {
    let contracts = eastmoney_contract_catalog().await?;
    Ok(contracts
        .iter()
        .filter_map(|row| {
            let mut data = Map::new();
            data.insert("市场简称".to_string(), row.get("mktname")?.clone());
            data.insert("合约中文代码".to_string(), row.get("name")?.clone());
            data.insert("合约代码".to_string(), row.get("code")?.clone());
            Some(item(data))
        })
        .collect::<Vec<_>>())
}

fn number(value: &str) -> Value {
    value
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .map(Value::from)
        .unwrap_or(Value::Null)
}

async fn eastmoney_kline(
    secid: &str,
    period: &str,
    start_date: &str,
    end_date: &str,
    global: bool,
) -> Result<Vec<MacroItem>, String> {
    let period_code = match period {
        "daily" => "101",
        "weekly" => "102",
        "monthly" => "103",
        _ => return Err("period 应为 daily、weekly 或 monthly".into()),
    };
    let body = get_json(
        "https://push2his.eastmoney.com/api/qt/stock/kline/get",
        &[
            ("secid", secid),
            ("klt", period_code),
            ("fqt", "1"),
            ("lmt", "10000"),
            ("end", "20500000"),
            ("iscca", "1"),
            ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8"),
            (
                "fields2",
                "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61,f62,f63,f64",
            ),
            ("ut", "7eea3edcaed734bea9cbfc24409ed989"),
            ("forcect", "1"),
        ],
    )
    .await?;
    let result = body
        .pointer("/data")
        .ok_or_else(|| "东方财富期货行情缺少 data".to_string())?;
    let lines = result
        .get("klines")
        .and_then(Value::as_array)
        .ok_or_else(|| "东方财富期货行情缺少 klines".to_string())?;
    let code = result.get("code").cloned().unwrap_or(Value::Null);
    let name = result.get("name").cloned().unwrap_or(Value::Null);
    let mut output = Vec::new();
    for line in lines {
        let line = line
            .as_str()
            .ok_or_else(|| "东方财富 K 线行不是字符串".to_string())?;
        let fields = line.split(',').collect::<Vec<_>>();
        let min_fields = if global { 14 } else { 14 };
        if fields.len() < min_fields {
            return Err(format!("东方财富 K 线字段不足: {line}"));
        }
        let date = fields[0];
        let date_key = date.replace('-', "");
        let start_key = start_date.replace('-', "");
        let end_key = end_date.replace('-', "");
        if date_key < start_key || date_key > end_key {
            continue;
        }
        let mut data = Map::new();
        if global {
            data.insert("日期".to_string(), Value::String(date.to_string()));
            data.insert("代码".to_string(), code.clone());
            data.insert("名称".to_string(), name.clone());
            for (column, index) in [
                ("开盘", 1),
                ("最新价", 2),
                ("最高", 3),
                ("最低", 4),
                ("总量", 5),
                ("涨幅", 8),
                ("持仓", 12),
                ("日增", 13),
            ] {
                data.insert(column.to_string(), number(fields[index]));
            }
        } else {
            data.insert("时间".to_string(), Value::String(date.to_string()));
            for (column, index) in [
                ("开盘", 1),
                ("收盘", 2),
                ("最高", 3),
                ("最低", 4),
                ("成交量", 5),
                ("成交额", 6),
                ("涨跌幅", 8),
                ("涨跌", 9),
                ("持仓量", 12),
            ] {
                data.insert(column.to_string(), number(fields[index]));
            }
        }
        output.push(item(data));
    }
    Ok(output)
}

pub async fn futures_global_hist_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let base = symbol
        .chars()
        .take_while(|character| !character.is_ascii_digit())
        .collect::<String>()
        .to_ascii_uppercase();
    if base.is_empty() || symbol.len() <= base.len() {
        return Err("symbol 应为国际期货代码，例如 HG00Y".into());
    }
    if !symbol.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Err("symbol 只能包含英文字母和数字".into());
    }
    let market = if ["HG", "GC", "SI", "QI", "QO", "MGC", "LTH"].contains(&base.as_str()) {
        101
    } else if ["CL", "NG", "RB", "HO", "PA", "PL", "QM"].contains(&base.as_str()) {
        102
    } else if ["SB", "CT", "SF"].contains(&base.as_str()) {
        108
    } else if base.starts_with('J') {
        111
    } else {
        103
    };
    eastmoney_kline(
        &format!("{market}.{symbol}"),
        "daily",
        "00000000",
        "99999999",
        true,
    )
    .await
}

pub async fn futures_hist_em(
    symbol: &str,
    period: &str,
    start_date: &str,
    end_date: &str,
) -> Result<Vec<MacroItem>, String> {
    for (name, value) in [("start_date", start_date), ("end_date", end_date)] {
        if value.len() != 8 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(format!("{name} 格式应为 YYYYMMDD"));
        }
        chrono::NaiveDate::parse_from_str(value, "%Y%m%d")
            .map_err(|_| format!("{name} 必须为有效日期"))?;
    }
    let catalog = eastmoney_contract_catalog().await?;
    let mut secid = catalog.iter().find_map(|row| {
        let name = row.get("name").and_then(Value::as_str)?;
        let code = row.get("code").and_then(Value::as_str)?;
        let market = row.get("mktid")?;
        (name == symbol || code == symbol)
            .then(|| format!("{}.{}", market.as_i64().unwrap_or_default(), code))
    });
    if secid.is_none() {
        let base = symbol
            .chars()
            .take_while(|character| !character.is_ascii_digit())
            .collect::<String>();
        if base.is_empty() {
            return Err("未找到该东方财富期货合约".into());
        }
        let market = catalog
            .iter()
            .find(|row| row.get("vcode").and_then(Value::as_str) == Some(base.as_str()))
            .or_else(|| {
                catalog
                    .iter()
                    .find(|row| row.get("vname").and_then(Value::as_str) == Some(base.as_str()))
            })
            .and_then(|row| row.get("mktid"))
            .and_then(Value::as_i64)
            .ok_or_else(|| format!("无法确定 {symbol} 的交易所市场"))?;
        secid = Some(format!("{market}.{symbol}"));
    }
    eastmoney_kline(
        secid.as_deref().unwrap_or_default(),
        period,
        start_date,
        end_date,
        false,
    )
    .await
}

pub async fn futures_contract_detail_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    if symbol.is_empty() || !symbol.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Err("symbol 只能包含英文字母和数字".into());
    }
    let response = reqwest::get(format!("https://quote.eastmoney.com/qihuo/{symbol}.html"))
        .await
        .map_err(|error| format!("请求东方财富合约详情页失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "东方财富合约详情页 HTTP 状态码: {}",
            response.status()
        ));
    }
    let html = response
        .text()
        .await
        .map_err(|error| format!("读取东方财富合约详情页失败: {error}"))?;
    let document = scraper::Html::parse_document(&html);
    let selector = scraper::Selector::parse("div.sidertabbox_tsplit div.onet a")
        .map_err(|error| format!("解析东方财富详情页选择器失败: {error}"))?;
    let inner_symbol = document
        .select(&selector)
        .filter_map(|element| element.value().attr("href"))
        .find_map(|href| {
            href.split('#')
                .next_back()
                .and_then(|value| value.strip_prefix("futures_"))
        })
        .ok_or_else(|| "东方财富详情页缺少合约信息标识".to_string())?;
    let url = "https://futsse-static.eastmoney.com/redis";
    let message = format!("{inner_symbol}_info");
    let data = get_json(url, &[("msgid", message.as_str())]).await?;
    let labels = [
        ("vname", "交易品种"),
        ("vcode", "交易代码"),
        ("jydw", "交易单位"),
        ("bjdw", "报价单位"),
        ("market", "上市交易所"),
        ("zxbddw", "最小变动价格"),
        ("zdtbfd", "跌涨停板幅度"),
        ("hyjgyf", "合约交割月份"),
        ("jysj", "交易时间"),
        ("zhjyr", "最后交易日"),
        ("zhjgr", "最后交割日"),
        ("jgpj", "交割品级"),
        ("zcjybzj", "最初交易保证金"),
        ("jgfs", "交割方式"),
    ];
    let object = data
        .as_object()
        .ok_or_else(|| "东方财富合约详情不是 JSON 对象".to_string())?;
    let mut result = Vec::new();
    for (field, label) in labels {
        if let Some(value) = object.get(field) {
            result.push(item(Map::from_iter([
                ("item".to_string(), Value::String(label.to_string())),
                ("value".to_string(), value.clone()),
            ])));
        }
    }
    if result.is_empty() {
        return Err("东方财富合约详情没有可识别字段".into());
    }
    Ok(result)
}

pub async fn futures_fee_js(date: &str) -> Result<Vec<MacroItem>, String> {
    if date.len() != 8 || !date.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("date 格式应为 YYYYMMDD".into());
    }
    let parsed = chrono::NaiveDate::parse_from_str(date, "%Y%m%d")
        .map_err(|_| "date 必须为有效日期".to_string())?;
    let date = parsed.format("%Y-%m-%d").to_string();
    let search = serde_json::to_string(&serde_json::json!({
        "range,date": format!("{date},{date}"),
        "status": 1
    }))
    .map_err(|error| format!("构造手续费查询参数失败: {error}"))?;
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/107.0.0.0 Safari/537.36")
        .build()
        .map_err(|error| format!("构建金十手续费客户端失败: {error}"))?
        .get("https://mp-api.jin10.com/api/dynamic-data/child")
        .header("x-app-id", "fiXF2nOnDycGutVA")
        .header("x-version", "1.0")
        .header("referer", "https://www.jin10.com/")
        .header("origin", "https://www.jin10.com")
        .query(&[
            ("tb_name", "_vir_26"),
            ("search", search.as_str()),
            ("order", "date,desc"),
        ])
        .send()
        .await
        .map_err(|error| format!("请求金十手续费数据失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("金十手续费接口 HTTP 状态码: {}", response.status()));
    }
    let body: Value = response
        .json()
        .await
        .map_err(|error| format!("解析金十手续费数据失败: {error}"))?;
    let rows = body
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "金十手续费接口缺少 data 数组".to_string())?;
    let columns = [
        ("date", "日期"),
        ("heyue_name", "合约品种"),
        ("heyue_code", "合约代码"),
        ("pub_date_commission", "手续费公布时间"),
        ("pub_date_price", "价格公布时间"),
        ("heyue_price", "现价"),
        ("up_limit_num", "涨停板"),
        ("down_limit_num", "跌停板"),
        ("buy_ratio", "保证金/买开"),
        ("sell_ratio", "保证金/卖开"),
        ("per_lot_price", "保证金/每手"),
        ("per_ratio", "每手跳数"),
        ("buy_commission", "开仓"),
        ("sell_yesterday_commission", "平昨"),
        ("sell_cur_commission", "平今"),
        ("per_commission_price", "每跳毛利"),
        ("per_net_profit", "每跳净利"),
        ("jys", "交易所"),
    ];
    rows.iter()
        .map(|row| {
            let object = row
                .as_object()
                .ok_or_else(|| "金十手续费数据行不是对象".to_string())?;
            let mut data = Map::new();
            for (source, target) in columns {
                if let Some(value) = object.get(source) {
                    if ![
                        "heyue_name",
                        "heyue_code",
                        "pub_date_commission",
                        "pub_date_price",
                        "jys",
                    ]
                    .contains(&source)
                    {
                        let number = value
                            .as_f64()
                            .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
                            .map(Value::from)
                            .unwrap_or(Value::Null);
                        data.insert(target.to_string(), number);
                    } else {
                        data.insert(target.to_string(), value.clone());
                    }
                }
            }
            Ok(item(data))
        })
        .collect()
}

pub async fn futures_rule_change_cec(symbol: &str) -> Result<Vec<MacroItem>, String> {
    const REQUIRED: [&str; 10] = [
        "trade_date",
        "previous_date",
        "exchange",
        "product",
        "contract",
        "field",
        "old",
        "old_unit",
        "new",
        "new_unit",
    ];
    let response =
        reqwest::get("https://chinaexchangecirculars.com/data/margin-limit-fee-changes.csv")
            .await
            .map_err(|error| format!("请求 CEC 参数变更 CSV 失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "CEC 参数变更接口 HTTP 状态码: {}",
            response.status()
        ));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("读取 CEC 参数变更 CSV 失败: {error}"))?;
    let mut reader = csv::Reader::from_reader(bytes.as_ref());
    let headers = reader
        .headers()
        .map_err(|error| format!("解析 CEC CSV 表头失败: {error}"))?
        .clone();
    let missing = REQUIRED
        .iter()
        .filter(|column| !headers.iter().any(|header| header == **column))
        .copied()
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return Err(format!("CEC 参数变更数据缺少字段: {}", missing.join(", ")));
    }
    let field_names = [
        ("margin_spec", "投机保证金"),
        ("margin_spec_long", "投机保证金-多头"),
        ("margin_spec_short", "投机保证金-空头"),
        ("margin_hedge", "套保保证金"),
        ("price_limit_up", "涨停板幅度"),
        ("price_limit_down", "跌停板幅度"),
        ("fee_open", "开仓手续费"),
        ("fee_close", "平仓手续费"),
        ("fee_close_today", "平今仓手续费"),
        ("trade_limit", "日内开仓限额"),
    ];
    let mut output = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|error| format!("解析 CEC CSV 数据行失败: {error}"))?;
        let field = record
            .get(
                headers
                    .iter()
                    .position(|v| v == "field")
                    .unwrap_or_default(),
            )
            .unwrap_or_default();
        let product = record
            .get(
                headers
                    .iter()
                    .position(|v| v == "product")
                    .unwrap_or_default(),
            )
            .unwrap_or_default();
        if !symbol.is_empty() && symbol != "全部" && !product.eq_ignore_ascii_case(symbol) {
            continue;
        }
        let fee = field.starts_with("fee_");
        let mut data = Map::new();
        for (source, target) in [
            ("trade_date", "交易日期"),
            ("previous_date", "对比日期"),
            ("exchange", "交易所"),
            ("product", "品种代码"),
            ("contract", "合约代码"),
        ] {
            let index = headers
                .iter()
                .position(|header| header == source)
                .unwrap_or_default();
            data.insert(
                target.to_string(),
                Value::String(record.get(index).unwrap_or_default().to_string()),
            );
        }
        let field_label = field_names
            .iter()
            .find_map(|(source, target)| (*source == field).then_some(*target))
            .unwrap_or(field);
        data.insert("参数".to_string(), Value::String(field_label.to_string()));
        for (source, target, unit_key) in
            [("old", "变更前", "old_unit"), ("new", "变更后", "new_unit")]
        {
            let index = headers
                .iter()
                .position(|header| header == source)
                .unwrap_or_default();
            let unit_index = headers
                .iter()
                .position(|header| header == unit_key)
                .unwrap_or_default();
            let raw = record.get(index).unwrap_or_default();
            let unit = record.get(unit_index).unwrap_or_default();
            let scale = if unit == "ratio" {
                if fee {
                    10000.0
                } else {
                    100.0
                }
            } else {
                1.0
            };
            let parsed = raw
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .map(|value| Value::from((value * scale * 1_000_000.0).round() / 1_000_000.0))
                .unwrap_or(Value::Null);
            data.insert(target.to_string(), parsed);
            let unit_label = match (unit, fee) {
                ("ratio", true) => "万分之",
                ("ratio", false) => "%",
                ("CNY_per_lot", _) => "元/手",
                ("lots", _) => "手",
                _ => unit,
            };
            data.insert(
                format!("{target}单位"),
                Value::String(unit_label.to_string()),
            );
        }
        output.push(item(data));
    }
    Ok(output)
}

pub async fn futures_spot_sys(symbol: &str, indicator: &str) -> Result<Vec<MacroItem>, String> {
    let table_index = match indicator {
        "市场价格" => 1,
        "基差率" => 2,
        "主力基差" => 3,
        _ => return Err("indicator 应为市场价格、基差率或主力基差".into()),
    };
    let page = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/132.0.0.0 Safari/537.36")
        .build()
        .map_err(|error| format!("构建生意社客户端失败: {error}"))?
        .get("https://www.100ppi.com/sf/792.html")
        .send()
        .await
        .map_err(|error| format!("请求生意社品种列表失败: {error}"))?;
    if !page.status().is_success() {
        return Err(format!("生意社品种列表 HTTP 状态码: {}", page.status()));
    }
    let document = scraper::Html::parse_document(
        &page
            .text()
            .await
            .map_err(|error| format!("读取生意社品种列表失败: {error}"))?,
    );
    let link_selector = scraper::Selector::parse("div.q8 li a")
        .map_err(|error| format!("解析生意社品种链接选择器失败: {error}"))?;
    let href = document
        .select(&link_selector)
        .find_map(|link| {
            let name = link.text().collect::<String>().trim().to_string();
            (name == symbol)
                .then(|| link.value().attr("href"))
                .flatten()
        })
        .ok_or_else(|| format!("生意社没有 {symbol} 的现期图数据"))?;
    let href = if href.starts_with("http") {
        href.to_string()
    } else {
        format!("https://www.100ppi.com{href}")
    };
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/132.0.0.0 Safari/537.36")
        .build()
        .map_err(|error| format!("构建生意社客户端失败: {error}"))?
        .get(href)
        .send()
        .await
        .map_err(|error| format!("请求生意社现期图失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("生意社现期图 HTTP 状态码: {}", response.status()));
    }
    let html = response
        .text()
        .await
        .map_err(|error| format!("读取生意社现期图失败: {error}"))?;
    let document = scraper::Html::parse_document(&html);
    let table_selector = scraper::Selector::parse("table")
        .map_err(|error| format!("解析生意社表格选择器失败: {error}"))?;
    let row_selector = scraper::Selector::parse("tr")
        .map_err(|error| format!("解析生意社行选择器失败: {error}"))?;
    let cell_selector = scraper::Selector::parse("th, td")
        .map_err(|error| format!("解析生意社单元格选择器失败: {error}"))?;
    let table = document
        .select(&table_selector)
        .nth(table_index)
        .ok_or_else(|| format!("生意社页面缺少 {indicator} 表格"))?;
    let rows = table
        .select(&row_selector)
        .map(|row| {
            row.select(&cell_selector)
                .map(|cell| cell.text().collect::<String>().trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|row| !row.is_empty())
        .collect::<Vec<_>>();
    let header = rows.first().ok_or_else(|| "生意社表格为空".to_string())?;
    if header.len() < 2 {
        return Err("生意社表格缺少日期列".into());
    }
    let mut output = Vec::new();
    for column in 1..header.len() {
        let mut data = Map::new();
        data.insert("日期".to_string(), Value::String(header[column].clone()));
        for row in rows.iter().skip(1) {
            let (Some(name), Some(value)) = (row.first(), row.get(column)) else {
                continue;
            };
            if !name.is_empty() {
                data.insert(name.clone(), Value::String(value.clone()));
            }
        }
        output.push(item(data));
    }
    if output.is_empty() {
        return Err("生意社没有返回现期图数据行".into());
    }
    Ok(output)
}

pub async fn futures_contract_info(exchange: &str, date: &str) -> Result<Vec<MacroItem>, String> {
    let rows = match exchange {
        "SHFE" | "INE" => {
            if date.len() != 8 || !date.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err("date 格式应为 YYYYMMDD".into());
            }
            chrono::NaiveDate::parse_from_str(date, "%Y%m%d")
                .map_err(|_| "date 必须为有效日期".to_string())?;
            let host = if exchange == "SHFE" {
                "https://www.shfe.com.cn"
            } else {
                "https://www.ine.cn"
            };
            let response = get_json(
                &format!("{host}/data/busiparamdata/future/ContractBaseInfo{date}.dat"),
                if exchange == "INE" {
                    &[("rnd", "0.8312696798757147")]
                } else {
                    &[]
                },
            )
            .await?;
            let source = response
                .get("ContractBaseInfo")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("{exchange} 合约信息缺少 ContractBaseInfo"))?;
            source
                .iter()
                .map(|row| map_contract_info(row, exchange))
                .collect::<Result<_, _>>()?
        }
        "DCE" => {
            let response = reqwest::Client::builder()
                .user_agent("Mozilla/5.0")
                .build()
                .map_err(|error| error.to_string())?
                .post("http://www.dce.com.cn/dcereport/publicweb/tradepara/contractInfo")
                .json(&json!({"lang":"zh","tradeType":"1","varietyId":"all"}))
                .send()
                .await
                .map_err(|error| format!("请求大商所合约信息失败: {error}"))?;
            if !response.status().is_success() {
                return Err(format!("大商所合约信息 HTTP 状态码: {}", response.status()));
            }
            let body: Value = response.json().await.map_err(|error| error.to_string())?;
            body.get("data")
                .and_then(Value::as_array)
                .ok_or_else(|| "大商所合约信息缺少 data".to_string())?
                .iter()
                .map(|row| map_contract_info(row, exchange))
                .collect::<Result<_, _>>()?
        }
        "GFEX" => {
            let response = reqwest::Client::builder()
                .user_agent("Mozilla/5.0")
                .build()
                .map_err(|error| error.to_string())?
                .post("http://www.gfex.com.cn/u/interfacesWebTtQueryContractInfo/loadList")
                .query(&[("variety", ""), ("trade_type", "0")])
                .send()
                .await
                .map_err(|error| format!("请求广期所合约信息失败: {error}"))?;
            if !response.status().is_success() {
                return Err(format!("广期所合约信息 HTTP 状态码: {}", response.status()));
            }
            let body: Value = response.json().await.map_err(|error| error.to_string())?;
            body.get("data")
                .and_then(Value::as_array)
                .ok_or_else(|| "广期所合约信息缺少 data".to_string())?
                .iter()
                .map(|row| map_contract_info(row, exchange))
                .collect::<Result<_, _>>()?
        }
        "CFFEX" | "CZCE" => {
            if date.len() != 8 || !date.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err("date 格式应为 YYYYMMDD".into());
            }
            chrono::NaiveDate::parse_from_str(date, "%Y%m%d")
                .map_err(|_| "date 必须为有效日期".to_string())?;
            let url = if exchange == "CFFEX" {
                format!(
                    "http://www.cffex.com.cn/sj/jycs/{}/{}/index.xml",
                    &date[..6],
                    &date[6..]
                )
            } else {
                format!(
                    "http://www.czce.com.cn/cn/DFSStaticFiles/Future/{}/{}/FutureDataReferenceData.xml",
                    &date[..4],
                    date
                )
            };
            let response = reqwest::get(url)
                .await
                .map_err(|error| format!("请求交易所合约信息失败: {error}"))?;
            if !response.status().is_success() {
                return Err(format!("交易所合约信息 HTTP 状态码: {}", response.status()));
            }
            let xml = response.text().await.map_err(|error| error.to_string())?;
            parse_contract_xml(
                &xml,
                if exchange == "CFFEX" {
                    "INDEX"
                } else {
                    "Contract"
                },
                exchange,
            )?
        }
        _ => return Err("exchange 应为 CFFEX、CZCE、DCE、GFEX、INE 或 SHFE".into()),
    };
    Ok(rows)
}

fn map_contract_info(row: &Value, exchange: &str) -> Result<MacroItem, String> {
    let source = row
        .as_object()
        .ok_or_else(|| "交易所合约信息行不是对象".to_string())?;
    let mut data = Map::new();
    for (key, value) in source {
        let target = match (exchange, key.as_str()) {
            ("DCE", "contractId") | ("GFEX", "contractId") | (_, "INSTRUMENTID") => "合约代码",
            ("DCE", "variety") | ("GFEX", "variety") => "品种",
            ("DCE", "unit") | ("GFEX", "unit") => "交易单位",
            ("DCE", "tick") | ("GFEX", "tick") => "最小变动价位",
            ("DCE", "startTradeDate") | ("GFEX", "startTradeDate") => "开始交易日",
            ("DCE", "endTradeDate") | ("GFEX", "endTradeDate") => "最后交易日",
            ("DCE", "endDeliveryDate") | ("GFEX", "endDeliveryDate0") => "最后交割日",
            (_, "BASISPRICE") => "挂牌基准价",
            (_, "ENDDELIVDATE") => "最后交割日",
            (_, "EXPIREDATE") => "到期日",
            (_, "OPENDATE") => "上市日",
            (_, "STARTDELIVDATE") => "开始交割日",
            (_, "TRADINGDAY") => "交易日",
            _ => key.as_str(),
        };
        data.insert(target.to_string(), value.clone());
    }
    Ok(item(data))
}

fn parse_contract_xml(
    xml: &str,
    record_name: &str,
    exchange: &str,
) -> Result<Vec<MacroItem>, String> {
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut buffer = Vec::new();
    let mut record = None;
    let mut field = None;
    let mut text = String::new();
    let mut output = Vec::new();
    loop {
        match reader
            .read_event_into(&mut buffer)
            .map_err(|error| format!("解析 {exchange} 合约 XML 失败: {error}"))?
        {
            quick_xml::events::Event::Start(element) => {
                let name = String::from_utf8_lossy(element.name().as_ref()).to_string();
                if name == record_name {
                    record = Some(Map::new());
                } else if record.is_some() {
                    field = Some(name);
                    text.clear();
                }
            }
            quick_xml::events::Event::Text(value) => {
                if field.is_some() {
                    text.push_str(
                        &value
                            .unescape()
                            .map_err(|error| format!("解码 {exchange} 合约 XML 失败: {error}"))?,
                    );
                }
            }
            quick_xml::events::Event::End(element) => {
                let name = String::from_utf8_lossy(element.name().as_ref()).to_string();
                if name == record_name {
                    if let Some(record) = record.take() {
                        output.push(item(record));
                    }
                } else if let (Some(record), Some(field_name)) = (record.as_mut(), field.take()) {
                    record.insert(field_name, Value::String(text.trim().to_string()));
                }
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
        buffer.clear();
    }
    Ok(output)
}
