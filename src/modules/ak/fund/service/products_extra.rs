//! Additional fund product and history services.

use crate::modules::ak::macro_data::dto::MacroItem;
use quick_xml::events::Event;
use quick_xml::Reader;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;

fn item(map: impl IntoIterator<Item = (String, Value)>) -> MacroItem {
    MacroItem {
        data: map.into_iter().collect::<HashMap<_, _>>(),
    }
}

fn value(v: &Value) -> Value {
    v.clone()
}

fn parse_num(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
}

fn epoch_millis_date(v: &Value) -> Value {
    let Some(timestamp) = v
        .as_i64()
        .or_else(|| v.as_str().and_then(|text| text.parse::<i64>().ok()))
    else {
        return value(v);
    };
    let Some(date) = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(timestamp) else {
        return Value::Null;
    };
    let Some(offset) = chrono::FixedOffset::east_opt(8 * 60 * 60) else {
        return Value::Null;
    };
    Value::String(date.with_timezone(&offset).format("%Y-%m-%d").to_string())
}

fn clean_text(v: &str) -> String {
    v.trim().replace(['\u{feff}', '\r', '\n'], "")
}

fn validate_six_digit_fund_code(symbol: &str, name: &str) -> Result<(), String> {
    if symbol.len() != 6 || !symbol.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("{name} 应为 6 位数字基金代码"));
    }
    Ok(())
}

fn validate_yyyymmdd(date: &str, name: &str) -> Result<String, String> {
    let digits = date
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .collect::<String>();
    if digits.len() != 8 || chrono::NaiveDate::parse_from_str(&digits, "%Y%m%d").is_err() {
        return Err(format!("{name} 格式应为有效的 YYYYMMDD 日期"));
    }
    Ok(format!(
        "{}-{}-{}",
        &digits[..4],
        &digits[4..6],
        &digits[6..8]
    ))
}

async fn get_json(
    url: &str,
    query: &[(&str, &str)],
    referer: Option<&str>,
) -> Result<Value, String> {
    let b = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {e}"))?;
    let mut rb = b.get(url).query(query);
    if let Some(r) = referer {
        rb = rb.header("Referer", r);
    }
    let res = rb.send().await.map_err(|e| format!("HTTP 请求失败: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("接口 HTTP 状态码: {}", res.status()));
    }
    res.json::<Value>()
        .await
        .map_err(|e| format!("接口返回的不是有效 JSON: {e}"))
}

fn market_id(symbol: &str) -> i32 {
    if symbol.starts_with('5') || symbol.starts_with('6') {
        1
    } else {
        0
    }
}

fn strip_market(symbol: &str) -> &str {
    symbol
        .strip_prefix("sh")
        .or_else(|| symbol.strip_prefix("sz"))
        .unwrap_or(symbol)
}

async fn eastmoney_kline_rows(
    symbol: &str,
    period: &str,
    adjust: &str,
    start: &str,
    end: &str,
    sino: bool,
) -> Result<Vec<MacroItem>, String> {
    let code = strip_market(symbol);
    validate_six_digit_fund_code(code, "symbol")?;
    if !["", "qfq", "hfq"].contains(&adjust) {
        return Err(format!("不支持的复权参数: {adjust}"));
    }
    if ![
        "1", "5", "15", "30", "60", "101", "daily", "weekly", "monthly",
    ]
    .contains(&period)
    {
        return Err(format!("不支持的周期参数: {period}"));
    }
    let klt = match period {
        "1" => "1",
        "5" => "5",
        "15" => "15",
        "30" => "30",
        "60" => "60",
        "weekly" => "102",
        "monthly" => "103",
        _ => "101",
    };
    let fqt = match adjust {
        "qfq" => "1",
        "hfq" => "2",
        _ => "0",
    };
    let secid = format!("{}.{}", market_id(code), code);
    let url = "https://push2his.eastmoney.com/api/qt/stock/kline/get";
    let json = get_json(
        url,
        &[
            ("secid", secid.as_str()),
            ("klt", klt),
            ("fqt", fqt),
            ("lmt", "100000"),
            ("beg", start),
            ("end", end),
            ("fields1", "f1,f2,f3,f4,f5,f6"),
            ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
            ("ut", "7eea3edcaed734bea9cbfc24409ed989"),
        ],
        None,
    )
    .await?;
    let klines = json
        .pointer("/data/klines")
        .and_then(Value::as_array)
        .ok_or_else(|| "东方财富 K线接口缺少 data.klines 数组".to_string())?;
    let mut out = Vec::new();
    for row in klines {
        let s = row
            .as_str()
            .ok_or_else(|| "东方财富 K线行不是字符串".to_string())?;
        let p = s.split(',').collect::<Vec<_>>();
        if p.len() < 11 {
            return Err(format!("东方财富 K线行字段不足: {s}"));
        }
        let names = [
            "时间",
            "开盘",
            "收盘",
            "最高",
            "最低",
            "成交量",
            "成交额",
            "振幅",
            "涨跌幅",
            "涨跌额",
            "换手率",
        ];
        let mut m = HashMap::new();
        for (i, n) in names.iter().enumerate() {
            if i == 0 {
                m.insert((*n).into(), Value::String(p[i].into()));
            } else {
                m.insert(
                    (*n).into(),
                    parse_num(&json!(p[i]))
                        .map(Value::from)
                        .unwrap_or(Value::Null),
                );
            }
        }
        if sino {
            let date = m.remove("时间").unwrap_or(Value::Null);
            m.insert("日期".into(), date);
        }
        out.push(MacroItem { data: m });
    }
    Ok(out)
}

async fn eastmoney_lsjz(
    fund: &str,
    columns: &[(&str, &str)],
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> Result<Vec<MacroItem>, String> {
    let referer = format!("https://fundf10.eastmoney.com/jjjz_{fund}.html");
    let now = chrono::Utc::now().timestamp_millis().to_string();
    let mut out = Vec::new();
    let mut page_count = None;
    for page in 1usize..=5000 {
        let pi = page.to_string();
        let json = get_json(
            "https://api.fund.eastmoney.com/f10/lsjz",
            &[
                ("fundCode", fund),
                ("pageIndex", pi.as_str()),
                ("pageSize", "20"),
                ("startDate", start_date.unwrap_or("")),
                ("endDate", end_date.unwrap_or("")),
                ("_", now.as_str()),
            ],
            Some(&referer),
        )
        .await?;
        if let Some(err) = json.get("ErrCode").and_then(Value::as_i64) {
            if err != 0 {
                return Err(format!(
                    "场外基金净值接口错误: {}",
                    json.get("ErrMsg").map(Value::to_string).unwrap_or_default()
                ));
            }
        }
        let total = json
            .get("TotalCount")
            .and_then(Value::as_u64)
            .or_else(|| {
                json.get("TotalCount")
                    .and_then(Value::as_str)
                    .and_then(|value| value.parse::<u64>().ok())
            })
            .ok_or("场外基金净值接口缺少有效 TotalCount")?;
        let pages = total.div_ceil(20) as usize;
        if pages > 5000 {
            return Err(format!("基金净值记录页数过大: {pages}"));
        }
        page_count = Some(pages);
        let list = json
            .pointer("/Data/LSJZList")
            .and_then(Value::as_array)
            .ok_or_else(|| "场外基金净值接口缺少 Data.LSJZList".to_string())?;
        for row in list {
            let mut data = HashMap::new();
            for (source, target) in columns {
                let raw = row.get(*source).cloned().unwrap_or(Value::Null);
                let parsed = match *target {
                    "单位净值" | "累计净值" | "日增长率" | "每万份收益" | "7日年化收益率" => {
                        parse_num(&raw)
                            .and_then(serde_json::Number::from_f64)
                            .map(Value::Number)
                            .unwrap_or(Value::Null)
                    }
                    _ => raw,
                };
                data.insert((*target).to_string(), parsed);
            }
            out.push(MacroItem { data });
        }
        if list.is_empty() || page >= pages {
            break;
        }
        if page == 5000 {
            return Err("基金净值接口超过最大分页限制".to_string());
        }
    }
    if page_count.is_none() {
        return Err("基金净值接口没有返回分页数据".to_string());
    }
    out.sort_by(|a, b| {
        a.data
            .get("净值日期")
            .and_then(Value::as_str)
            .cmp(&b.data.get("净值日期").and_then(Value::as_str))
    });
    Ok(out)
}

pub async fn fund_etf_dividend_sina(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let code = symbol
        .strip_prefix("sh")
        .or_else(|| symbol.strip_prefix("sz"))
        .ok_or_else(|| "symbol 应使用 sh/sz 市场前缀，例如 sh510050".to_string())?;
    validate_six_digit_fund_code(code, "symbol")?;
    let url = format!("https://finance.sina.com.cn/realstock/company/{symbol}/hfq.js");
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| e.to_string())?;
    let text = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求新浪累计分红失败: {e}"))?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    if !text.trim_start().starts_with("var") {
        return Ok(Vec::new());
    }
    let eq = text.find('=').ok_or("新浪分红数据缺少赋值符")?;
    let rest = text[eq + 1..].trim().trim_end_matches(';');
    let json: Value =
        serde_json::from_str(rest).map_err(|e| format!("解析新浪累计分红 JSON 失败: {e}"))?;
    let arr = json
        .get("data")
        .and_then(Value::as_array)
        .ok_or("新浪累计分红缺少 data 数组")?;
    let mut out = Vec::new();
    for r in arr {
        let date = r
            .get("d")
            .and_then(Value::as_str)
            .or_else(|| r.as_array().and_then(|a| a.first()).and_then(Value::as_str));
        let u = r.get("u").or_else(|| r.as_array().and_then(|a| a.get(3)));
        if let (Some(date), Some(u)) = (date, u) {
            if date == "1900-01-01" {
                continue;
            }
            out.push(item([
                ("日期".into(), Value::String(date.into())),
                (
                    "累计分红".into(),
                    parse_num(u)
                        .and_then(serde_json::Number::from_f64)
                        .map(Value::Number)
                        .unwrap_or(Value::Null),
                ),
            ]));
        }
    }
    Ok(out)
}

fn validate_sina_etf_symbol(symbol: &str) -> Result<(), String> {
    let (market, code) = if let Some(code) = symbol.strip_prefix("sh") {
        (1, code)
    } else if let Some(code) = symbol.strip_prefix("sz") {
        (0, code)
    } else {
        return Err("symbol 应使用 sh/sz 市场前缀，例如 sh510050".to_string());
    };
    validate_six_digit_fund_code(code, "symbol")?;
    if market_id(code) != market {
        return Err("symbol 的市场前缀与基金代码不匹配".to_string());
    }
    Ok(())
}

pub async fn fund_etf_hist_sina(symbol: &str) -> Result<Vec<MacroItem>, String> {
    validate_sina_etf_symbol(symbol)?;
    eastmoney_kline_rows(symbol, "daily", "", "19700101", "20500101", true).await
}

pub async fn fund_etf_hist_min_em(
    symbol: &str,
    start_date: &str,
    end_date: &str,
    period: &str,
    adjust: &str,
) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(symbol, "symbol")?;
    eastmoney_kline_rows(symbol, period, adjust, "0", "20500000", false)
        .await
        .map(|rows| {
            rows.into_iter()
                .filter(|r| {
                    let t = r.data.get("时间").and_then(Value::as_str).unwrap_or("");
                    t >= start_date && t <= end_date
                })
                .collect()
        })
}

pub async fn fund_etf_pcf(symbol: &str) -> Result<Vec<MacroItem>, String> {
    if symbol.len() != 6
        || !symbol.chars().all(|c| c.is_ascii_digit())
        || !(symbol.starts_with('5') || symbol.starts_with("15"))
    {
        return Err(format!(
            "请输入沪市 5 开头或深市 15 开头的六位 ETF 代码: {symbol}"
        ));
    }
    let url;
    let text;
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| e.to_string())?;
    if symbol.starts_with("15") {
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let year_ago = (chrono::Utc::now() - chrono::Duration::days(365))
            .format("%Y-%m-%d")
            .to_string();
        url = "https://www.szse.cn/api/report/ShowReport/data".to_string();
        let res = client
            .get(&url)
            .query(&[
                ("SHOWTYPE", "JSON"),
                ("CATALOGID", "sgshqd"),
                ("TABKEY", "tab1"),
                ("txtJCorDH", symbol),
                ("txtStart", year_ago.as_str()),
                ("txtEnd", today.as_str()),
            ])
            .send()
            .await
            .map_err(|e| format!("请求深交所申赎清单失败: {e}"))?;
        if !res.status().is_success() {
            return Err(format!("深交所申赎清单 HTTP 状态码: {}", res.status()));
        }
        let v: Value = res.json().await.map_err(|e| e.to_string())?;
        let s = v.to_string();
        let re = Regex::new(&format!(r"pcf_{symbol}_([0-9]{{8}})")).map_err(|e| e.to_string())?;
        let date = re
            .captures_iter(&s)
            .filter_map(|c| c.get(1))
            .map(|m| m.as_str())
            .max()
            .ok_or_else(|| format!("{symbol} 未找到申购赎回清单公告"))?;
        let dl =
            format!("https://reportdocs.static.szse.cn/files/text/ETFDown/pcf_{symbol}_{date}.xml");
        let response = client.get(dl).send().await.map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!(
                "深交所申赎清单 XML HTTP 状态码: {}",
                response.status()
            ));
        }
        let bytes = response.bytes().await.map_err(|e| e.to_string())?;
        text = decode_pcf_xml(&bytes);
    } else {
        url = "https://query.sse.com.cn/etfDownload/downloadETF2Bulletin.do".to_string();
        let res = client
            .get(&url)
            .query(&[("fundCode", symbol)])
            .header("Referer", "https://www.sse.com.cn/")
            .send()
            .await
            .map_err(|e| format!("请求上交所申赎清单失败: {e}"))?;
        if !res.status().is_success() {
            return Err(format!("上交所申赎清单 HTTP 状态码: {}", res.status()));
        }
        let bytes = res.bytes().await.map_err(|e| e.to_string())?;
        text = decode_pcf_xml(&bytes);
    }
    parse_pcf_xml(&text, symbol, symbol.starts_with("15"))
}

fn decode_pcf_xml(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => encoding_rs::GB18030.decode(bytes).0.into_owned(),
    }
}

fn parse_pcf_xml(text: &str, symbol: &str, szse: bool) -> Result<Vec<MacroItem>, String> {
    let mut reader = Reader::from_str(text);
    reader.trim_text(true);
    let mut stack = Vec::<String>::new();
    let mut component: Option<HashMap<String, Value>> = None;
    let mut metadata = HashMap::<String, String>::new();
    let mut out = Vec::new();
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref())
                    .rsplit(':')
                    .next()
                    .unwrap_or_default()
                    .to_string();
                if name == "Component" {
                    component = Some(HashMap::new());
                }
                stack.push(name);
            }
            Ok(Event::Empty(e)) => {
                let n = String::from_utf8_lossy(e.name().as_ref())
                    .rsplit(':')
                    .next()
                    .unwrap_or_default()
                    .to_string();
                if n == "Component" {
                    component = Some(HashMap::new());
                    if let Some(row) = component.take() {
                        out.push(row);
                    }
                }
            }
            Ok(Event::Text(e)) => {
                let value = e.unescape().map_err(|x| x.to_string())?.into_owned();
                if let Some(last) = stack.last() {
                    if let Some(c) = component.as_mut() {
                        c.insert(last.clone(), Value::String(clean_text(&value)));
                    } else {
                        metadata.insert(last.clone(), clean_text(&value));
                    }
                }
            }
            Ok(Event::End(e)) => {
                let n = String::from_utf8_lossy(e.name().as_ref())
                    .rsplit(':')
                    .next()
                    .unwrap_or_default()
                    .to_string();
                if n == "Component" {
                    if let Some(component) = component.take() {
                        out.push(component);
                    }
                }
                stack.pop();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("解析申赎清单 XML 失败: {e}")),
            _ => {}
        }
        buf.clear();
    }
    let expected_code = if szse {
        "SecurityID"
    } else {
        "FundInstrumentID"
    };
    if metadata.get(expected_code).map(String::as_str) != Some(symbol) {
        return Err("申购赎回清单基金代码与请求代码不符".into());
    }
    if out.is_empty()
        || out
            .iter()
            .any(|r| r.get("UnderlyingSecurityID").is_none() && r.get("InstrumentID").is_none())
    {
        return Err("申赎清单 XML 中没有 Component 数据".into());
    }
    let trading_day = metadata
        .get("TradingDay")
        .and_then(|date| chrono::NaiveDate::parse_from_str(date, "%Y%m%d").ok())
        .ok_or_else(|| "申购赎回清单交易日期缺失或格式错误".to_string())?
        .format("%Y-%m-%d")
        .to_string();
    let root_fields = if szse {
        [
            ("CreationRedemptionUnit", "申赎单位"),
            ("NAVperCU", "申赎单位净值"),
            ("CashComponent", "现金差额"),
            ("EstimateCashComponent", "预估现金差额"),
        ]
    } else {
        [
            ("CreationRedemptionUnit", "申赎单位"),
            ("NAVperCU", "申赎单位净值"),
            ("PreCashComponent", "现金差额"),
            ("EstimatedCashComponent", "预估现金差额"),
        ]
    };
    let mut result = Vec::with_capacity(out.len());
    for row in out {
        let source_fields = if szse {
            [
                ("UnderlyingSecurityID", "证券代码"),
                ("UnderlyingSymbol", "证券简称"),
                ("UnderlyingSecurityIDSource", "市场代码"),
                ("ComponentShare", "证券数量"),
                ("SubstituteFlag", "现金替代标志"),
                ("PremiumRatio", "申购溢价比例"),
                ("DiscountRatio", "赎回折价比例"),
                ("CreationCashSubstitute", "申购替代金额"),
                ("RedemptionCashSubstitute", "赎回替代金额"),
            ]
        } else {
            [
                ("InstrumentID", "证券代码"),
                ("InstrumentName", "证券简称"),
                ("UnderlyingSecurityID", "市场代码"),
                ("Quantity", "证券数量"),
                ("SubstitutionFlag", "现金替代标志"),
                ("CreationPremiumRate", "申购溢价比例"),
                ("RedemptionDiscountRate", "赎回折价比例"),
                ("SubstitutionCashAmount", "申购替代金额"),
                ("SubstitutionCashAmount", "赎回替代金额"),
            ]
        };
        let mut data = HashMap::new();
        for (src, dst) in source_fields {
            let raw = row
                .get(src)
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            let value = if [
                "证券数量",
                "申购溢价比例",
                "赎回折价比例",
                "申购替代金额",
                "赎回替代金额",
            ]
            .contains(&dst)
            {
                raw.parse::<f64>()
                    .ok()
                    .and_then(serde_json::Number::from_f64)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            } else {
                Value::String(raw)
            };
            data.insert(dst.to_string(), value);
        }
        data.insert("基金代码".into(), Value::String(symbol.into()));
        data.insert("交易日期".into(), Value::String(trading_day.clone()));
        let is_cash = szse && data.get("证券代码").and_then(Value::as_str) == Some("159900");
        data.insert("申赎现金".into(), Value::Bool(is_cash));
        for (src, dst) in root_fields {
            let raw = metadata.get(src).map(String::as_str).unwrap_or("");
            let value = raw
                .parse::<f64>()
                .ok()
                .and_then(serde_json::Number::from_f64)
                .map(Value::Number)
                .unwrap_or(Value::Null);
            data.insert(dst.into(), value);
        }
        let component_code = data
            .get("证券代码")
            .and_then(Value::as_str)
            .filter(|code| !code.is_empty())
            .ok_or_else(|| "申购赎回清单证券明细缺少证券代码".to_string())?;
        let quantity = data
            .get("证券数量")
            .and_then(parse_num)
            .filter(|quantity| quantity.is_finite() && *quantity >= 0.0)
            .ok_or_else(|| format!("证券 {component_code} 数量应为非负数"))?;
        data.insert(
            "证券数量".into(),
            serde_json::Number::from_f64(quantity)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
        result.push(MacroItem { data });
    }
    Ok(result)
}

pub async fn fund_etf_holdings_tx(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let pcf = fund_etf_pcf(symbol).await?;
    let mut positions = Vec::new();
    let mut quote_symbols = Vec::new();
    let mut currencies = std::collections::BTreeSet::new();

    for row in pcf {
        if row.data.get("申赎现金").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let code = row
            .data
            .get("证券代码")
            .and_then(Value::as_str)
            .ok_or("PCF 缺少证券代码")?;
        let quantity = row
            .data
            .get("证券数量")
            .and_then(parse_num)
            .ok_or_else(|| format!("证券 {code} 缺少有效数量"))?;
        if !quantity.is_finite() || quantity < 0.0 {
            return Err(format!("证券 {code} 数量无效"));
        }
        let fixed_cash = row.data.get("现金替代标志").and_then(Value::as_str) == Some("2");
        let fixed_value = if fixed_cash {
            Some(
                row.data
                    .get("申购替代金额")
                    .and_then(parse_num)
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .ok_or_else(|| format!("必须现金替代证券 {code} 的申购替代金额缺失或无效"))?,
            )
        } else {
            None
        };
        let market = row
            .data
            .get("市场代码")
            .and_then(Value::as_str)
            .unwrap_or("");
        let (prefix, currency) = match market {
            "101" => ("sh", "CNY"),
            "102" => ("sz", "CNY"),
            "103" => ("hk", "HKD"),
            "104" | "106" => ("bj", "CNY"),
            "9999" => ("us", "USD"),
            _ => return Err(format!("证券市场代码缺少对应行情来源: {market}")),
        };
        let quote_code = if prefix == "us" {
            code.replace('.', "_")
        } else if prefix == "hk" {
            format!("{code:0>5}")
        } else {
            format!("{code:0>6}")
        };
        let quote_symbol = format!("{prefix}{quote_code}");
        currencies.insert(currency);
        if !fixed_cash && quantity > 0.0 {
            quote_symbols.push(quote_symbol.clone());
        }
        positions.push((
            row,
            quote_symbol,
            currency,
            quantity,
            fixed_cash,
            fixed_value,
        ));
    }

    quote_symbols.sort();
    quote_symbols.dedup();
    let prices = fetch_tx_quotes(&quote_symbols).await?;
    let foreign_currencies: Vec<&str> = currencies
        .iter()
        .copied()
        .filter(|currency| *currency != "CNY")
        .collect();
    let fx_symbols: Vec<String> = foreign_currencies
        .iter()
        .map(|currency| format!("wh{currency}CNY"))
        .collect();
    let fx = fetch_tx_quotes(&fx_symbols).await?;

    let mut rates = HashMap::from([("CNY", 1.0)]);
    for currency in foreign_currencies {
        let symbol = format!("wh{currency}CNY");
        let rate = fx
            .get(&symbol)
            .copied()
            .filter(|rate| rate.is_finite() && *rate > 0.0)
            .ok_or_else(|| format!("{currency}/CNY 汇率缺失"))?;
        rates.insert(currency, rate);
    }

    let mut output = Vec::with_capacity(positions.len());
    for (row, quote_symbol, currency, quantity, fixed_cash, fixed_value) in positions {
        let price = if fixed_cash || quantity == 0.0 {
            None
        } else {
            Some(
                prices
                    .get(&quote_symbol)
                    .copied()
                    .filter(|price| price.is_finite() && *price > 0.0)
                    .ok_or_else(|| format!("证券最新行情缺失: {quote_symbol}"))?,
            )
        };
        let rate = *rates
            .get(currency)
            .ok_or_else(|| format!("{currency}/CNY 汇率缺失"))?;
        let market_value = fixed_value.unwrap_or_else(|| quantity * price.unwrap_or(0.0) * rate);
        let mut data = row.data;
        data.insert(
            "最新价".into(),
            price
                .and_then(serde_json::Number::from_f64)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
        data.insert("币种".into(), Value::String(currency.into()));
        data.insert(
            "人民币汇率".into(),
            serde_json::Number::from_f64(rate)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
        data.insert(
            "市值".into(),
            serde_json::Number::from_f64(market_value)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
        data.insert(
            "估值方式".into(),
            Value::String(if fixed_cash { "现金替代" } else { "行情" }.into()),
        );
        output.push(MacroItem { data });
    }

    let total: f64 = output
        .iter()
        .filter_map(|row| row.data.get("市值").and_then(parse_num))
        .sum();
    if !total.is_finite() || total <= 0.0 {
        return Err("证券篮子总市值应大于零".into());
    }
    for row in &mut output {
        let market_value = row.data.get("市值").and_then(parse_num).unwrap_or(0.0);
        let ratio = market_value / total * 100.0;
        row.data.insert(
            "市值占比".into(),
            serde_json::Number::from_f64(ratio)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
    }
    output.sort_by(|left, right| {
        right
            .data
            .get("市值占比")
            .and_then(parse_num)
            .partial_cmp(&left.data.get("市值占比").and_then(parse_num))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    Ok(output)
}

async fn fetch_tx_quotes(symbols: &[String]) -> Result<HashMap<String, f64>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建腾讯行情 HTTP 客户端失败: {e}"))?;
    let mut prices = HashMap::new();
    for chunk in symbols.chunks(50) {
        if chunk.is_empty() {
            continue;
        }
        let url = format!("https://qt.gtimg.cn/q={}", chunk.join(","));
        let response = client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("请求腾讯行情失败: {e}"))?;
        if !response.status().is_success() {
            return Err(format!("腾讯行情接口 HTTP 状态码: {}", response.status()));
        }
        let text = response
            .text()
            .await
            .map_err(|e| format!("读取腾讯行情失败: {e}"))?;
        for line in text.split(';').filter(|line| !line.trim().is_empty()) {
            let Some((name, quoted)) = line.split_once("=\"") else {
                continue;
            };
            let Some(symbol) = name.trim().strip_prefix("v_") else {
                continue;
            };
            let payload = quoted.trim().trim_end_matches('"');
            let Some(price) = payload
                .split('~')
                .nth(3)
                .and_then(|price| price.parse::<f64>().ok())
                .filter(|price| price.is_finite() && *price > 0.0)
            else {
                continue;
            };
            prices.insert(symbol.to_string(), price);
        }
    }
    Ok(prices)
}

pub async fn fund_etf_spot_ths(date: &str) -> Result<Vec<MacroItem>, String> {
    let inner_date = if date.is_empty() {
        "0".to_string()
    } else if date.len() == 8 {
        validate_yyyymmdd(date, "date")?
    } else {
        let digits = date
            .chars()
            .filter(|ch| ch.is_ascii_digit())
            .collect::<String>();
        if digits.len() != 8 || date.len() != 10 {
            return Err("date 格式应为 YYYYMMDD 或 YYYY-MM-DD".into());
        }
        validate_yyyymmdd(date, "date")?
    };
    let url = format!("https://fund.10jqka.com.cn/data/Net/info/ETF_rate_desc_{inner_date}_0_1_9999_0_0_0_jsonp_g.html");
    let res = reqwest::get(url)
        .await
        .map_err(|e| format!("请求同花顺 ETF 行情失败: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("同花顺 ETF 行情 HTTP 状态码: {}", res.status()));
    }
    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("同花顺 ETF 行情缺少 JSON 内容")?;
    let end = text.rfind('}').ok_or("同花顺 ETF 行情 JSON 截断")?;
    let json: Value = serde_json::from_str(&text[start..=end])
        .map_err(|e| format!("解析同花顺 ETF 行情失败: {e}"))?;
    let data = json
        .pointer("/data/data")
        .and_then(Value::as_object)
        .ok_or("同花顺 ETF 行情缺少 data.data")?;
    let mut out = Vec::new();
    for (i, (code, r)) in data.iter().enumerate() {
        let mut m = HashMap::new();
        m.insert("序号".into(), json!(i + 1));
        m.insert(
            "基金代码".into(),
            value(r.get("code").unwrap_or(&json!(code))),
        );
        for (src, dst) in [
            ("name", "基金名称"),
            ("typename", "基金类型"),
            ("net", "当前-单位净值"),
            ("totalnet", "当前-累计净值"),
            ("newnet", "最新-单位净值"),
            ("newtotalnet", "最新-累计净值"),
            ("newdate", "最新-交易日"),
            ("net1", "前一日-单位净值"),
            ("totalnet1", "前一日-累计净值"),
            ("ranges", "增长值"),
            ("rate", "增长率"),
            ("sgstat", "申购状态"),
            ("shstat", "赎回状态"),
        ] {
            if let Some(v) = r.get(src) {
                m.insert(dst.into(), value(v));
            }
        }
        out.push(MacroItem { data: m });
    }
    let query_date = if date.is_empty() {
        out.first()
            .and_then(|row| row.data.get("最新-交易日"))
            .and_then(Value::as_str)
            .ok_or("同花顺 ETF 行情缺少最新交易日")?
            .to_string()
    } else {
        inner_date.clone()
    };
    for row in &mut out {
        row.data
            .insert("查询日期".into(), Value::String(query_date.clone()));
    }
    Ok(out)
}

pub async fn fund_exchange_nav_em() -> Result<Vec<MacroItem>, String> {
    let res = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| e.to_string())?
        .get("https://fund.eastmoney.com/cnjy_dwjz.html")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("场内基金净值 HTTP 状态码: {}", res.status()));
    }
    let bytes = res.bytes().await.map_err(|e| e.to_string())?;
    let (text, _, _) = encoding_rs::GBK.decode(&bytes);
    parse_exchange_nav_html(&text)
}

pub async fn fund_exchange_nav_hist_em(
    fund: &str,
    start_date: &str,
    end_date: &str,
) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(fund, "fund")?;
    let begin = validate_yyyymmdd(start_date, "start_date")?;
    let finish = validate_yyyymmdd(end_date, "end_date")?;
    if begin > finish {
        return Err("start_date 不能晚于 end_date".into());
    }
    eastmoney_lsjz(
        fund,
        &[
            ("FSRQ", "净值日期"),
            ("DWJZ", "单位净值"),
            ("LJJZ", "累计净值"),
            ("JZZZL", "日增长率"),
            ("SGZT", "申购状态"),
            ("SHZT", "赎回状态"),
        ],
        Some(&begin),
        Some(&finish),
    )
    .await
}

fn second_table_rows(text: &str) -> Result<Vec<Vec<String>>, String> {
    let document = scraper::Html::parse_document(text);
    let table_selector =
        scraper::Selector::parse("table").map_err(|_| "构建表格选择器失败".to_string())?;
    let row_selector =
        scraper::Selector::parse("tr").map_err(|_| "构建行选择器失败".to_string())?;
    let cell_selector =
        scraper::Selector::parse("th, td").map_err(|_| "构建单元格选择器失败".to_string())?;
    let table = document
        .select(&table_selector)
        .nth(1)
        .ok_or_else(|| "基金页面缺少第二张数据表".to_string())?;
    let rows = table
        .select(&row_selector)
        .map(|row| {
            row.select(&cell_selector)
                .map(|element| {
                    element
                        .text()
                        .collect::<Vec<_>>()
                        .join("")
                        .trim()
                        .to_string()
                })
                .collect::<Vec<_>>()
        })
        .filter(|row| !row.is_empty())
        .collect::<Vec<_>>();
    if rows.len() < 3 {
        return Err("基金页面第二张表没有足够的数据行".to_string());
    }
    Ok(rows)
}

fn parse_exchange_nav_html(text: &str) -> Result<Vec<MacroItem>, String> {
    let rows = second_table_rows(text)?;
    let show_days = rows[0]
        .get(6..10)
        .ok_or_else(|| "场内基金净值表缺少日期标题".to_string())?;
    let columns = [
        "基金代码".to_string(),
        "基金简称".to_string(),
        "类型".to_string(),
        format!("{}-单位净值", show_days[0]),
        format!("{}-累计净值", show_days[1]),
        format!("{}-单位净值", show_days[2]),
        format!("{}-累计净值", show_days[3]),
        "增长值".to_string(),
        "增长率".to_string(),
        "市价".to_string(),
        "折价率".to_string(),
    ];
    let mut output = Vec::new();
    for row in rows.iter().skip(2) {
        let cells = row
            .get(3..)
            .ok_or_else(|| "场内基金净值数据行字段不足".to_string())?;
        if cells.len() < columns.len() {
            continue;
        }
        let mut data = HashMap::new();
        for (column, value) in columns.iter().zip(cells) {
            data.insert(
                column.clone(),
                Value::String(if column == "基金简称" {
                    value.replace("行情吧档案", "")
                } else {
                    value.clone()
                }),
            );
        }
        output.push(MacroItem { data });
    }
    if output.is_empty() {
        return Err("场内基金净值表未解析到基金记录".into());
    }
    Ok(output)
}

fn parse_money_yield_html(text: &str) -> Result<Vec<MacroItem>, String> {
    let rows = second_table_rows(text)?;
    let show_days = rows[0]
        .get(5..11)
        .ok_or_else(|| "货币基金收益表缺少日期标题".to_string())?;
    let columns = [
        "基金代码".to_string(),
        "基金简称".to_string(),
        format!("{}-万份收益", show_days[0]),
        format!("{}-7日年化%", show_days[1]),
        format!("{}-单位净值", show_days[2]),
        format!("{}-万份收益", show_days[3]),
        format!("{}-7日年化%", show_days[4]),
        format!("{}-单位净值", show_days[5]),
        "日涨幅".to_string(),
        "成立日期".to_string(),
        "基金经理".to_string(),
        "手续费".to_string(),
        "可购全部".to_string(),
    ];
    let mut output = Vec::new();
    for row in rows.iter().skip(2) {
        let cells = row
            .get(3..)
            .ok_or_else(|| "货币基金收益数据行字段不足".to_string())?;
        if cells.len() < columns.len() {
            continue;
        }
        let mut data = HashMap::new();
        for (column, value) in columns.iter().zip(cells) {
            data.insert(
                column.clone(),
                Value::String(if column == "基金简称" {
                    value.replace("基金吧档案", "")
                } else {
                    value.clone()
                }),
            );
        }
        output.push(MacroItem { data });
    }
    if output.is_empty() {
        return Err("货币基金收益表未解析到基金记录".to_string());
    }
    Ok(output)
}

pub async fn fund_financial_nav_hist_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(symbol, "symbol")?;
    eastmoney_lsjz(
        symbol,
        &[
            ("FSRQ", "净值日期"),
            ("DWJZ", "单位净值"),
            ("LJJZ", "累计净值"),
            ("JZZZL", "日增长率"),
            ("SGZT", "申购状态"),
            ("SHZT", "赎回状态"),
            ("FHSP", "分红送配"),
        ],
        None,
        None,
    )
    .await
}

pub async fn fund_graded_nav_hist_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(symbol, "symbol")?;
    eastmoney_lsjz(
        symbol,
        &[
            ("FSRQ", "净值日期"),
            ("DWJZ", "单位净值"),
            ("LJJZ", "累计净值"),
            ("JZZZL", "日增长率"),
            ("SGZT", "申购状态"),
            ("SHZT", "赎回状态"),
        ],
        None,
        None,
    )
    .await
}

pub async fn fund_hk_fund_hist_em(symbol: &str, indicator: &str) -> Result<Vec<MacroItem>, String> {
    if symbol.is_empty() || !symbol.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("symbol 应为香港基金数字代码".into());
    }
    if !["历史净值明细", "分红送配详情"].contains(&indicator) {
        return Err(format!("不支持的香港基金指标: {indicator}"));
    }
    let action = if indicator == "历史净值明细" {
        "2"
    } else {
        "3"
    };
    let json = get_json(
        "https://overseas.1234567.com.cn/overseasapi/OpenApiHander.ashx",
        &[
            ("api", "HKFDApi"),
            ("m", "MethodJZ"),
            ("hkfcode", symbol),
            ("action", action),
            ("pageindex", "0"),
            ("pagesize", "1000"),
            ("date1", ""),
            ("date2", ""),
        ],
        Some("https://overseas.1234567.com.cn/"),
    )
    .await?;
    let arr = json
        .get("Data")
        .and_then(Value::as_array)
        .ok_or("香港基金接口缺少 Data 数组")?;
    let mut out = Vec::new();
    for r in arr {
        let mut m = HashMap::new();
        if indicator == "历史净值明细" {
            for (s, d) in [
                ("PDATE", "净值日期"),
                ("NAV", "单位净值"),
                ("NAVCHG", "日增长值"),
                ("NAVCHGRT", "日增长率"),
                ("CURRENCY", "单位"),
            ] {
                if let Some(v) = r.get(s) {
                    let mapped = if ["单位净值", "日增长值", "日增长率"].contains(&d) {
                        parse_num(v)
                            .and_then(serde_json::Number::from_f64)
                            .map(Value::Number)
                            .unwrap_or(Value::Null)
                    } else {
                        value(v)
                    };
                    m.insert(d.into(), mapped);
                }
            }
        } else {
            for (s, d) in [
                ("BYEAR", "年份"),
                ("REGDATE", "权益登记日"),
                ("EXDDATE", "除息日"),
                ("ISSDATE", "分红发放日"),
                ("BONUS", "分红金额"),
                ("CURRENCY", "单位"),
            ] {
                if let Some(v) = r.get(s) {
                    let mapped = if d == "分红金额" {
                        parse_num(v)
                            .and_then(serde_json::Number::from_f64)
                            .map(Value::Number)
                            .unwrap_or(Value::Null)
                    } else {
                        value(v)
                    };
                    m.insert(d.into(), mapped);
                }
            }
        }
        out.push(MacroItem { data: m });
    }
    Ok(out)
}

pub async fn fund_lof_hist_min_em(
    symbol: &str,
    start_date: &str,
    end_date: &str,
    period: &str,
    adjust: &str,
) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(symbol, "symbol")?;
    eastmoney_kline_rows(symbol, period, adjust, "0", "20500000", false)
        .await
        .map(|rows| {
            rows.into_iter()
                .filter(|r| {
                    let t = r.data.get("时间").and_then(Value::as_str).unwrap_or("");
                    t >= start_date && t <= end_date
                })
                .collect()
        })
}

pub async fn fund_money_yield_em() -> Result<Vec<MacroItem>, String> {
    let res = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| e.to_string())?
        .get("https://fund.eastmoney.com/HBJJ_pjsyl.html")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("货币基金收益排行 HTTP 状态码: {}", res.status()));
    }
    let bytes = res.bytes().await.map_err(|e| e.to_string())?;
    let (text, _, _) = encoding_rs::GBK.decode(&bytes);
    parse_money_yield_html(&text)
}

pub async fn fund_money_yield_hist_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(symbol, "symbol")?;
    eastmoney_lsjz(
        symbol,
        &[
            ("FSRQ", "净值日期"),
            ("DWJZ", "每万份收益"),
            ("LJJZ", "7日年化收益率"),
            ("SGZT", "申购状态"),
            ("SHZT", "赎回状态"),
        ],
        None,
        None,
    )
    .await
}

fn js_array_variable(text: &str, name: &str) -> Result<Value, String> {
    let re = Regex::new(&format!(r"(?s)var\s+{}\s*=\s*(.*?);", regex::escape(name)))
        .map_err(|e| e.to_string())?;
    let cap = re
        .captures(text)
        .ok_or_else(|| format!("基金页面缺少 {name} 数据"))?;
    serde_json::from_str(cap.get(1).unwrap().as_str())
        .map_err(|e| format!("解析 {name} 数据失败: {e}"))
}

pub async fn fund_open_nav_em() -> Result<Vec<MacroItem>, String> {
    let res = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| e.to_string())?
        .get("https://fund.eastmoney.com/Data/Fund_JJJZ_Data.aspx")
        .query(&[
            ("t", "1"),
            ("lx", "1"),
            ("letter", ""),
            ("gsid", ""),
            ("text", ""),
            ("sort", "zdf,desc"),
            ("page", "1,50000"),
            ("dt", "1580914040623"),
            ("atfc", ""),
            ("onlySale", "0"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求开放式基金净值失败: {e}"))?;
    if !res.status().is_success() {
        return Err(format!("开放式基金净值 HTTP 状态码: {}", res.status()));
    }
    let text = res.text().await.map_err(|e| e.to_string())?;
    let json_text = text
        .trim()
        .strip_prefix("var db=")
        .unwrap_or(text.trim())
        .trim()
        .trim_end_matches(';')
        .trim();
    let json: Value =
        serde_json::from_str(json_text).map_err(|e| format!("解析开放式基金净值失败: {e}"))?;
    let datas = json
        .get("datas")
        .and_then(Value::as_array)
        .ok_or("开放式基金净值缺少 datas 数组")?;
    let show = json
        .get("showday")
        .and_then(Value::as_array)
        .ok_or("开放式基金净值缺少 showday 数组")?;
    if show.len() < 2 {
        return Err("开放式基金净值 showday 数据不足".into());
    }
    let mut out = Vec::new();
    for r in datas {
        let a = r.as_array().ok_or("开放式基金净值行不是数组")?;
        if a.len() < 18 {
            return Err("开放式基金净值行字段不足".into());
        }
        let mut m = HashMap::new();
        m.insert("基金代码".into(), value(&a[0]));
        m.insert("基金简称".into(), value(&a[1]));
        m.insert("申购状态".into(), value(&a[9]));
        m.insert("赎回状态".into(), value(&a[10]));
        m.insert("日增长值".into(), value(&a[7]));
        m.insert("日增长率".into(), value(&a[8]));
        m.insert("手续费".into(), value(&a[17]));
        let current_day = show[0]
            .as_str()
            .ok_or("开放式基金净值 showday[0] 不是字符串")?;
        let previous_day = show[1]
            .as_str()
            .ok_or("开放式基金净值 showday[1] 不是字符串")?;
        m.insert(format!("{current_day}-单位净值"), value(&a[3]));
        m.insert(format!("{current_day}-累计净值"), value(&a[4]));
        m.insert(format!("{previous_day}-单位净值"), value(&a[5]));
        m.insert(format!("{previous_day}-累计净值"), value(&a[6]));
        out.push(MacroItem { data: m });
    }
    Ok(out)
}

pub async fn fund_open_fund_info_em(
    symbol: &str,
    indicator: &str,
    period: &str,
) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(symbol, "symbol")?;
    match indicator {
        "累计收益率走势" => {
            let pm = match period {
                "1月" => "m",
                "3月" => "q",
                "6月" => "hy",
                "1年" => "y",
                "3年" => "try",
                "5年" => "fiy",
                "今年来" => "sy",
                "成立来" => "se",
                _ => return Err(format!("不支持的周期: {period}")),
            };
            let json = get_json(
                "https://api.fund.eastmoney.com/pinzhong/LJSYLZS",
                &[("fundCode", symbol), ("indexcode", "000300"), ("type", pm)],
                Some("https://fund.eastmoney.com/"),
            )
            .await?;
            let arr = json
                .pointer("/Data/0/data")
                .and_then(Value::as_array)
                .ok_or("累计收益率接口缺少 Data[0].data")?;
            let mut out = Vec::new();
            for r in arr {
                let a = r.as_array().ok_or("累计收益率行不是数组")?;
                if a.len() < 2 {
                    return Err("累计收益率行字段不足".into());
                }
                out.push(item([
                    ("日期".into(), value(&a[0])),
                    ("累计收益率".into(), value(&a[1])),
                ]));
            }
            Ok(out)
        }
        "分红送配详情" | "拆分详情" => fund_open_table_indicator(symbol, indicator).await,
        _ => {
            let (var_name, columns) = match indicator {
                "单位净值走势" => (
                    "Data_netWorthTrend",
                    Some(("净值日期", "单位净值", "日增长率")),
                ),
                "累计净值走势" => ("Data_ACWorthTrend", Some(("净值日期", "累计净值", ""))),
                "每万份收益" => (
                    "Data_millionCopiesIncome",
                    Some(("净值日期", "每万份收益", "")),
                ),
                "7日年化收益率" => (
                    "Data_sevenDaysYearIncome",
                    Some(("净值日期", "7日年化收益率", "")),
                ),
                "同类排名走势" => ("Data_rateInSimilarType", None),
                "同类排名百分比" => ("Data_rateInSimilarPersent", None),
                _ => return Err(format!("不支持的开放式基金指标: {indicator}")),
            };
            let res = reqwest::get(format!(
                "https://fund.eastmoney.com/pingzhongdata/{symbol}.js"
            ))
            .await
            .map_err(|e| e.to_string())?;
            if !res.status().is_success() {
                return Err(format!("基金指标页面 HTTP 状态码: {}", res.status()));
            }
            let text = res.text().await.map_err(|e| e.to_string())?;
            let v = js_array_variable(&text, var_name)?;
            let arr = v.as_array().ok_or_else(|| format!("{var_name} 不是数组"))?;
            let mut out = Vec::new();
            for (index, r) in arr.iter().enumerate() {
                let mut m = HashMap::new();
                m.insert("序号".into(), json!(index + 1));
                if let Some(c) = columns {
                    let a = r.as_array();
                    if indicator == "单位净值走势" {
                        if let Some(o) = r.as_object() {
                            m.insert(
                                c.0.into(),
                                epoch_millis_date(o.get("x").unwrap_or(&Value::Null)),
                            );
                            m.insert(c.1.into(), value(o.get("y").unwrap_or(&Value::Null)));
                            m.insert(
                                c.2.into(),
                                value(o.get("equityReturn").unwrap_or(&Value::Null)),
                            );
                        }
                    } else if let Some(a) = a {
                        if a.len() >= 2 {
                            m.insert(c.0.into(), epoch_millis_date(&a[0]));
                            m.insert(c.1.into(), value(&a[1]));
                        }
                    }
                } else {
                    let a = r.as_array().ok_or("排名指标行不是数组")?;
                    if a.len() < 3 {
                        return Err("排名指标行字段不足".into());
                    }
                    if indicator == "同类排名走势" {
                        m.insert("报告日期".into(), epoch_millis_date(&a[0]));
                        m.insert("同类型排名-每日近三月排名".into(), value(&a[1]));
                        m.insert("总排名-每日近三月排名".into(), value(&a[2]));
                    } else {
                        m.insert("报告日期".into(), epoch_millis_date(&a[0]));
                        m.insert("同类型排名-每日近3月收益排名百分比".into(), value(&a[1]));
                    }
                }
                out.push(MacroItem { data: m });
            }
            Ok(out)
        }
    }
}

async fn fund_open_table_indicator(
    symbol: &str,
    indicator: &str,
) -> Result<Vec<MacroItem>, String> {
    let res = reqwest::get(format!("https://fundf10.eastmoney.com/fhsp_{symbol}.html"))
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("基金分红/拆分详情 HTTP 状态码: {}", res.status()));
    }
    let text = res.text().await.map_err(|e| e.to_string())?;
    if text.contains("暂无分红信息!") || text.contains("暂无拆分信息!") {
        return Ok(Vec::new());
    }
    let document = scraper::Html::parse_document(&text);
    let tr =
        scraper::Selector::parse("table tr").map_err(|_| "构建基金表格选择器失败".to_string())?;
    let td =
        scraper::Selector::parse("th, td").map_err(|_| "构建基金单元格选择器失败".to_string())?;
    let mut out = Vec::new();
    let mut header = Vec::<String>::new();
    for row in document.select(&tr) {
        let c: Vec<String> = row
            .select(&td)
            .map(|e| e.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();
        if c.is_empty() {
            continue;
        }
        if header.is_empty()
            && c.iter()
                .any(|v| v.contains("分红") || v.contains("拆分") || v.contains("日期"))
        {
            header = c;
            continue;
        }
        if header.is_empty() || c.len() != header.len() {
            continue;
        }
        let mut m = HashMap::new();
        for (h, v) in header.iter().zip(c) {
            m.insert(h.clone(), Value::String(v));
        }
        out.push(MacroItem { data: m });
    }
    if out.is_empty() {
        Err(format!("{indicator} 页面未解析到数据"))
    } else {
        Ok(out)
    }
}

pub async fn fund_reits_spot_em() -> Result<Vec<MacroItem>, String> {
    let json = get_json(
        "https://95.push2.eastmoney.com/api/qt/clist/get",
        &[
            ("pn", "1"),
            ("pz", "100"),
            ("po", "1"),
            ("np", "1"),
            ("ut", "bd1d9ddb04089700cf9c27f6f7426281"),
            ("fltt", "2"),
            ("invt", "2"),
            ("fid", "f3"),
            ("fs", "m:1 t:9 e:97,m:0 t:10 e:97"),
            ("fields", "f2,f3,f4,f5,f6,f12,f14,f15,f16,f17,f18"),
        ],
        None,
    )
    .await?;
    let arr = json
        .pointer("/data/diff")
        .and_then(Value::as_array)
        .ok_or("REITs 实时行情缺少 data.diff")?;
    let mut out = Vec::new();
    for r in arr {
        let mut m = HashMap::new();
        for (s, d) in [
            ("f12", "代码"),
            ("f14", "名称"),
            ("f2", "最新价"),
            ("f3", "涨跌幅"),
            ("f4", "涨跌额"),
            ("f5", "成交量"),
            ("f6", "成交额"),
            ("f15", "最高价"),
            ("f16", "最低价"),
            ("f17", "开盘价"),
            ("f18", "昨收"),
        ] {
            if let Some(v) = r.get(s) {
                m.insert(d.into(), value(v));
            }
        }
        out.push(MacroItem { data: m });
    }
    Ok(out)
}

pub async fn fund_reits_hist_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(symbol, "symbol")?;
    let market = if symbol.starts_with('5') || symbol.starts_with('6') {
        "1"
    } else {
        "0"
    };
    let secid = format!("{market}.{symbol}");
    let json = get_json(
        "https://push2his.eastmoney.com/api/qt/stock/kline/get",
        &[
            ("secid", &secid),
            ("klt", "101"),
            ("fqt", "1"),
            ("lmt", "10000"),
            ("end", "20500000"),
            ("iscca", "1"),
            ("fields1", "f1,f2,f3,f4,f5,f6"),
            ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
            ("ut", "f057cbcbce2a86e2866ab8877db1d059"),
            ("forcect", "1"),
        ],
        None,
    )
    .await?;
    let arr = json
        .pointer("/data/klines")
        .and_then(Value::as_array)
        .ok_or("REITs 历史行情缺少 data.klines")?;
    let mut out = Vec::new();
    for r in arr {
        let s = r.as_str().ok_or("REITs K线行不是字符串")?;
        let p = s.split(',').collect::<Vec<_>>();
        if p.len() < 11 {
            return Err(format!("REITs K线字段不足: {s}"));
        }
        let mut m = HashMap::new();
        m.insert("日期".into(), Value::String(p[0].into()));
        for (n, i) in [
            ("今开", 1),
            ("最高", 3),
            ("最低", 4),
            ("最新价", 2),
            ("成交量", 5),
            ("成交额", 6),
            ("振幅", 7),
            ("换手", 10),
        ] {
            m.insert(
                n.into(),
                parse_num(&json!(p[i]))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
        }
        out.push(MacroItem { data: m });
    }
    Ok(out)
}

pub async fn fund_reits_hist_min_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    validate_six_digit_fund_code(symbol, "symbol")?;
    let market = if symbol.starts_with('5') || symbol.starts_with('6') {
        "1"
    } else {
        "0"
    };
    let secid = format!("{market}.{symbol}");
    let json = get_json(
        "https://push2.eastmoney.com/api/qt/stock/trends2/get",
        &[
            ("secid", &secid),
            (
                "fields1",
                "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f11,f12,f13,f14,f17",
            ),
            ("fields2", "f51,f53,f54,f55,f56,f57,f58"),
            ("iscr", "0"),
            ("iscca", "0"),
            ("ut", "f057cbcbce2a86e2866ab8877db1d059"),
            ("ndays", "5"),
        ],
        None,
    )
    .await?;
    let arr = json
        .pointer("/data/trends")
        .and_then(Value::as_array)
        .ok_or("REITs 分时行情缺少 data.trends")?;
    let mut out = Vec::new();
    for r in arr {
        let s = r.as_str().ok_or("REITs 分时行不是字符串")?;
        let p = s.split(',').collect::<Vec<_>>();
        if p.len() < 7 {
            return Err(format!("REITs 分时字段不足: {s}"));
        }
        let mut m = HashMap::new();
        m.insert("时间".into(), Value::String(p[0].into()));
        for (i, n) in [
            (1, "最新价"),
            (2, "最高"),
            (3, "最低"),
            (4, "成交量"),
            (5, "成交额"),
        ] {
            m.insert(
                n.into(),
                parse_num(&json!(p[i]))
                    .map(Value::from)
                    .unwrap_or(Value::Null),
            );
        }
        m.insert(
            "昨收".into(),
            parse_num(&json!(p[6]))
                .and_then(serde_json::Number::from_f64)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
        out.push(MacroItem { data: m });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sse_pcf_component_rows() {
        let xml = r#"<?xml version="1.0"?>
        <SSEPortfolioCompositionFile>
        <FundInstrumentID>510300</FundInstrumentID><TradingDay>20260630</TradingDay>
        <CreationRedemptionUnit>900000</CreationRedemptionUnit><NAVperCU>1000000</NAVperCU>
        <PreCashComponent>1000</PreCashComponent><EstimatedCashComponent>1100</EstimatedCashComponent>
        <ComponentList><Component><InstrumentID>000001</InstrumentID><InstrumentName>平安银行</InstrumentName>
        <UnderlyingSecurityID>101</UnderlyingSecurityID><Quantity>100</Quantity><SubstitutionFlag>0</SubstitutionFlag>
        <CreationPremiumRate>0.01</CreationPremiumRate><RedemptionDiscountRate>0.02</RedemptionDiscountRate>
        <SubstitutionCashAmount>0</SubstitutionCashAmount></Component></ComponentList>
        </SSEPortfolioCompositionFile>"#;
        let rows = parse_pcf_xml(xml, "510300", false).unwrap();
        assert_eq!(rows[0].data["证券代码"].as_str(), Some("000001"));
        assert_eq!(rows[0].data["市场代码"].as_str(), Some("101"));
        assert_eq!(rows[0].data["证券数量"], json!(100.0));
        assert_eq!(rows[0].data["赎回替代金额"], json!(0.0));
        assert_eq!(rows[0].data["基金代码"].as_str(), Some("510300"));
        assert_eq!(rows[0].data["交易日期"].as_str(), Some("2026-06-30"));
    }

    #[test]
    fn parses_szse_pcf_fields_and_cash_component() {
        let xml = r#"<PCF><SecurityID>159900</SecurityID><TradingDay>20260630</TradingDay>
        <CreationRedemptionUnit>1000000</CreationRedemptionUnit><NAVperCU>1000000</NAVperCU>
        <CashComponent>1000</CashComponent><EstimateCashComponent>1100</EstimateCashComponent>
        <Components><Component><UnderlyingSecurityID>159900</UnderlyingSecurityID>
        <UnderlyingSymbol>现金替代</UnderlyingSymbol><UnderlyingSecurityIDSource>102</UnderlyingSecurityIDSource>
        <ComponentShare>0</ComponentShare><SubstituteFlag>2</SubstituteFlag><PremiumRatio>0</PremiumRatio>
        <DiscountRatio>0</DiscountRatio><CreationCashSubstitute>1000</CreationCashSubstitute>
        <RedemptionCashSubstitute>1000</RedemptionCashSubstitute></Component></Components></PCF>"#;
        let rows = parse_pcf_xml(xml, "159900", true).unwrap();
        assert_eq!(rows[0].data["证券代码"].as_str(), Some("159900"));
        assert_eq!(rows[0].data["市场代码"].as_str(), Some("102"));
        assert_eq!(rows[0].data["申赎现金"], Value::Bool(true));
        assert_eq!(rows[0].data["申购替代金额"], json!(1000.0));
    }

    #[test]
    fn rejects_pcf_for_another_fund() {
        let xml = r#"<PCF><FundInstrumentID>510301</FundInstrumentID></PCF>"#;
        assert!(parse_pcf_xml(xml, "510300", false)
            .unwrap_err()
            .contains("代码与请求代码不符"));
    }

    #[test]
    fn parses_exchange_nav_table_columns() {
        let html = r#"
        <table><tr><td>unused</td></tr></table>
        <table>
          <tr><td>a</td><td>b</td><td>c</td><td>d</td><td>e</td><td>f</td><td>2026-06-30</td><td>累计</td><td>2026-06-29</td><td>累计</td></tr>
          <tr><td>a</td><td>b</td><td>c</td><td>code</td><td>name</td><td>type</td><td>nav</td><td>total</td><td>prev</td><td>prev-total</td><td>change</td><td>rate</td><td>price</td><td>discount</td></tr>
          <tr><td>a</td><td>b</td><td>c</td><td>511280</td><td>测试基金行情吧档案</td><td>债券型</td><td>1.0</td><td>1.1</td><td>0.9</td><td>1.0</td><td>0.1</td><td>1%</td><td>1.01</td><td>1%</td></tr>
        </table>"#;
        let rows = parse_exchange_nav_html(html).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].data["基金代码"], json!("511280"));
        assert_eq!(rows[0].data["基金简称"], json!("测试基金"));
        assert_eq!(rows[0].data["2026-06-30-单位净值"], json!("1.0"));
    }

    #[test]
    fn parses_money_yield_table_columns() {
        let html = r#"
        <table><tr><td>unused</td></tr></table>
        <table>
          <tr><td>a</td><td>b</td><td>c</td><td>d</td><td>e</td><td>2026-06-30</td><td>2026-06-29</td><td>2026-06-28</td><td>2026-06-27</td><td>2026-06-26</td><td>2026-06-25</td></tr>
          <tr><td>a</td><td>b</td><td>c</td><td>code</td><td>name</td><td>yield</td><td>annual</td><td>nav</td><td>yield</td><td>annual</td><td>nav</td><td>change</td><td>established</td><td>manager</td><td>fee</td><td>purchase</td></tr>
          <tr><td>a</td><td>b</td><td>c</td><td>000009</td><td>货币基金吧档案</td><td>1.2</td><td>2%</td><td>1.0</td><td>1.1</td><td>2.1%</td><td>1.0</td><td>0</td><td>2020-01-01</td><td>经理</td><td>0</td><td>可购</td></tr>
        </table>"#;
        let rows = parse_money_yield_html(html).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].data["基金代码"], json!("000009"));
        assert_eq!(rows[0].data["基金简称"], json!("货币"));
        assert_eq!(rows[0].data["2026-06-30-万份收益"], json!("1.2"));
    }

    #[test]
    fn validates_market_and_adjust_parameters() {
        assert_eq!(market_id("510300"), 1);
        assert_eq!(market_id("159707"), 0);
        assert_eq!(strip_market("sh510050"), "510050");
        assert!(validate_sina_etf_symbol("sh510050").is_ok());
        assert!(validate_sina_etf_symbol("sz510050").is_err());
        assert!(validate_sina_etf_symbol("510050").is_err());
    }
}
