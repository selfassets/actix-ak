//! 基金补充数据服务

use crate::modules::ak::macro_data::dto::MacroItem;
use calamine::Reader;
use chrono::{Duration, NaiveDate};
use serde_json::Value;
use std::collections::HashMap;
use std::io::Cursor;

const UA_JIN10: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/107.0.0.0 Safari/537.36";
const UA_GENERAL: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36";

fn item(data: impl IntoIterator<Item = (String, Value)>) -> MacroItem {
    MacroItem {
        data: data.into_iter().collect(),
    }
}

fn numeric(v: Option<&Value>) -> Value {
    match v {
        None => Value::Null,
        Some(Value::Number(n)) => Value::Number(n.clone()),
        Some(Value::String(s)) => {
            let clean = s.trim().replace(',', "").replace('%', "");
            if clean.is_empty() {
                Value::Null
            } else if let Ok(n) = clean.parse::<i64>() {
                Value::Number(n.into())
            } else if let Ok(n) = clean.parse::<f64>() {
                serde_json::Number::from_f64(n)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            } else {
                Value::String(s.clone())
            }
        }
        Some(v) => v.clone(),
    }
}

fn date_string(v: Option<&Value>) -> Value {
    let Some(Value::String(s)) = v else {
        return v.cloned().unwrap_or(Value::Null);
    };
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Value::String(d.format("%Y-%m-%d").to_string());
    }
    if s.len() >= 10 {
        let candidate = &s[..10];
        if NaiveDate::parse_from_str(candidate, "%Y-%m-%d").is_ok() {
            return Value::String(candidate.to_string());
        }
    }
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y/%m/%d") {
        return Value::String(d.format("%Y-%m-%d").to_string());
    }
    Value::String(s.clone())
}

fn excel_serial_date(serial: f64) -> Value {
    if !serial.is_finite() {
        return Value::Null;
    }
    let Some(epoch) = NaiveDate::from_ymd_opt(1899, 12, 30) else {
        return Value::Null;
    };
    epoch
        .checked_add_signed(Duration::days(serial.floor() as i64))
        .map(|date| Value::String(date.format("%Y-%m-%d").to_string()))
        .unwrap_or(Value::Null)
}

async fn jin10_etf(attr_id: &str, commodity: &str) -> Result<Vec<MacroItem>, String> {
    let client = reqwest::Client::builder()
        .user_agent(UA_JIN10)
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;
    let url = "https://datacenter-api.jin10.com/reports/list_v2";
    let mut max_date = String::new();
    let mut rows: Vec<MacroItem> = Vec::new();

    loop {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| format!("读取系统时间失败: {error}"))?
            .as_millis()
            .to_string();
        let response = client
            .get(url)
            .header("x-app-id", "rU6QIu7JHe2gOUeR")
            .header("x-csrf-token", "x-csrf-token")
            .header("x-version", "1.0.0")
            .query(&[
                ("category", "etf"),
                ("attr_id", attr_id),
                ("max_date", max_date.as_str()),
                ("_", timestamp.as_str()),
            ])
            .send()
            .await
            .map_err(|e| format!("请求金十 ETF 持仓失败: {}", e))?;
        if !response.status().is_success() {
            return Err(format!("金十 ETF 接口错误: {}", response.status()));
        }
        let json: Value = response
            .json()
            .await
            .map_err(|e| format!("解析金十 ETF JSON 失败: {}", e))?;
        let values = json
            .pointer("/data/values")
            .and_then(Value::as_array)
            .ok_or_else(|| "金十 ETF 响应缺少 data.values 数组".to_string())?;
        if values.is_empty() {
            break;
        }

        let mut last_date: Option<String> = None;
        for row in values {
            let row = row
                .as_array()
                .ok_or_else(|| "金十 ETF 数据行格式错误".to_string())?;
            if row.len() < 4 {
                return Err("金十 ETF 数据行字段不足".to_string());
            }
            let date = date_string(Some(&row[0]));
            let mut data = HashMap::new();
            data.insert("商品".to_string(), Value::String(commodity.to_string()));
            data.insert("日期".to_string(), date);
            data.insert("总库存".to_string(), numeric(Some(&row[1])));
            data.insert("增持/减持".to_string(), numeric(Some(&row[2])));
            data.insert("总价值".to_string(), numeric(Some(&row[3])));
            rows.push(MacroItem { data });
            last_date = row[0].as_str().map(str::to_string);
        }

        let last = last_date.ok_or_else(|| "金十 ETF 响应缺少日期".to_string())?;
        let parsed = NaiveDate::parse_from_str(&last, "%Y-%m-%d")
            .map_err(|e| format!("金十 ETF 日期解析失败: {}", e))?;
        let next = (parsed - Duration::days(1)).format("%Y-%m-%d").to_string();
        if !max_date.is_empty() && next >= max_date {
            return Err(format!(
                "金十数据没有按 max_date={} 翻页，为避免无限循环已停止",
                max_date
            ));
        }
        max_date = next;
    }

    rows.sort_by(|a, b| {
        let da = a.data.get("日期").and_then(Value::as_str).unwrap_or("");
        let db = b.data.get("日期").and_then(Value::as_str).unwrap_or("");
        da.cmp(db)
    });
    Ok(rows)
}

pub async fn fund_gold_etf_holding_js() -> Result<Vec<MacroItem>, String> {
    jin10_etf("1", "黄金").await
}

pub async fn fund_silver_etf_holding_js() -> Result<Vec<MacroItem>, String> {
    jin10_etf("2", "白银").await
}

pub async fn fund_individual_detail_info_xq(
    symbol: Option<&str>,
) -> Result<Vec<MacroItem>, String> {
    let symbol = symbol.unwrap_or("000001").trim();
    if symbol.is_empty() || !symbol.bytes().all(|b| b.is_ascii_digit()) || symbol.len() != 6 {
        return Err("symbol 应为 6 位基金代码".to_string());
    }
    let url = format!("https://danjuanfunds.com/djapi/fund/detail/{}", symbol);
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/80.0.3987.149 Safari/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求雪球基金交易规则失败: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("雪球基金交易规则接口错误: {}", response.status()));
    }
    let json: Value = response
        .json()
        .await
        .map_err(|e| format!("解析雪球基金交易规则失败: {}", e))?;
    let fund_rates = json
        .pointer("/data/fund_rates")
        .ok_or_else(|| "雪球基金交易规则缺少 fund_rates".to_string())?;
    let mut result = Vec::new();
    for (key, kind) in [
        ("declare_rate_table", "买入规则"),
        ("withdraw_rate_table", "卖出规则"),
        ("other_rate_table", "其他费用"),
    ] {
        let rows = fund_rates
            .get(key)
            .and_then(Value::as_array)
            .ok_or_else(|| format!("雪球基金交易规则缺少 {}", key))?;
        for row in rows {
            let obj = row
                .as_object()
                .ok_or_else(|| "雪球基金交易规则数据行格式错误".to_string())?;
            result.push(item([
                ("费用类型".to_string(), Value::String(kind.to_string())),
                (
                    "条件或名称".to_string(),
                    obj.get("name").cloned().unwrap_or(Value::Null),
                ),
                ("费用".to_string(), numeric(obj.get("value"))),
            ]));
        }
    }
    Ok(result)
}

async fn jsl_qdii(cookie: Option<&str>, market: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!("https://www.jisilu.cn/data/qdii/qdii_list/{}", market);
    let cookie = cookie.unwrap_or("").trim();
    let client = reqwest::Client::builder()
        .user_agent(UA_GENERAL)
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;
    let response = client
        .get(url)
        .header("cookie", cookie)
        .query(&[("___jsl", "LST___t=1728207798534"), ("rp", "22")])
        .send()
        .await
        .map_err(|e| format!("请求集思录 QDII 数据失败: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("集思录 QDII 接口错误: {}", response.status()));
    }
    let json: Value = response
        .json()
        .await
        .map_err(|e| format!("解析集思录 QDII JSON 失败: {}", e))?;
    let rows = json
        .get("rows")
        .and_then(Value::as_array)
        .ok_or_else(|| "集思录 QDII 响应缺少 rows 数组".to_string())?;

    let columns: &[(&str, &str)] = if market == "A" {
        &[
            ("fund_id", "代码"),
            ("fund_nm", "名称"),
            ("price", "现价"),
            ("increase_rt", "涨幅"),
            ("volume", "成交"),
            ("amount", "场内份额"),
            ("amount_incr", "场内新增"),
            ("fund_nav", "净值"),
            ("nav_dt", "净值日期"),
            ("estimate_value", "估值"),
            ("discount_rt", "溢价率"),
            ("index_nm", "相关标的"),
            ("ref_increase_rt", "指数涨幅"),
            ("apply_fee", "申购费"),
            ("redeem_fee", "赎回费"),
            ("mt_fee", "托管费"),
            ("issuer_nm", "基金公司"),
        ]
    } else {
        &[
            ("fund_id", "代码"),
            ("fund_nm", "名称"),
            ("price", "现价"),
            ("increase_rt", "涨幅"),
            ("volume", "成交"),
            ("amount", "场内份额"),
            ("amount_incr", "场内新增"),
            ("fund_nav", "T-2净值"),
            ("nav_dt", "净值日期"),
            ("estimate_value", "T-1估值"),
            ("last_est_dt", "估值日期"),
            ("discount_rt", "T-1溢价率"),
            ("index_nm", "相关标的"),
            ("ref_increase_rt", "T-1指数涨幅"),
            ("apply_fee", "申购费"),
            ("redeem_fee", "赎回费"),
            ("mt_fee", "托管费"),
            ("issuer_nm", "基金公司"),
        ]
    };

    let mut result = Vec::new();
    for row in rows {
        let cell = row
            .get("cell")
            .and_then(Value::as_object)
            .ok_or_else(|| "集思录 QDII 数据行缺少 cell".to_string())?;
        let mut data = HashMap::new();
        for (source, target) in columns {
            let value = cell.get(*source).unwrap_or(&Value::Null);
            let converted = match *target {
                "净值日期" | "估值日期" => date_string(Some(value)),
                "现价" | "成交" | "场内份额" | "场内新增" | "T-2净值" | "T-1估值" | "托管费"
                | "净值" | "估值" => numeric(Some(value)),
                _ => value.clone(),
            };
            data.insert((*target).to_string(), converted);
        }
        result.push(MacroItem { data });
    }
    Ok(result)
}

pub async fn fund_qdii_e_index_jsl(cookie: Option<&str>) -> Result<Vec<MacroItem>, String> {
    jsl_qdii(cookie, "E").await
}

pub async fn fund_qdii_e_commodity_jsl(cookie: Option<&str>) -> Result<Vec<MacroItem>, String> {
    jsl_qdii(cookie, "E").await
}

pub async fn fund_qdii_a_index_jsl(cookie: Option<&str>) -> Result<Vec<MacroItem>, String> {
    jsl_qdii(cookie, "A").await
}

fn parse_szse_date(s: &str) -> Result<NaiveDate, String> {
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return Err("start_date 和 end_date 格式应为 YYYYMMDD".to_string());
    }
    NaiveDate::parse_from_str(s, "%Y%m%d")
        .map_err(|_| "start_date 和 end_date 应为有效日期".to_string())
}

pub async fn fund_scale_daily_szse(
    start_date: Option<&str>,
    end_date: Option<&str>,
    symbol: Option<&str>,
) -> Result<Vec<MacroItem>, String> {
    let start_date = start_date.unwrap_or("20260401");
    let end_date = end_date.unwrap_or("20260401");
    let symbol = symbol.unwrap_or("ETF");
    let start = parse_szse_date(start_date)?;
    let end = parse_szse_date(end_date)?;
    if start > end {
        return Err("start_date 不能大于 end_date".to_string());
    }
    if start
        .checked_add_months(chrono::Months::new(6))
        .is_some_and(|latest| end > latest)
    {
        return Err("深交所基金规模查询日期范围不能超过 6 个月".to_string());
    }
    let (jjlb, referer) = match symbol {
        "ETF" => (
            "ETF",
            "https://www.szse.cn/market/fund/volume/etf/index.html",
        ),
        "LOF" => (
            "LOF",
            "https://www.szse.cn/market/fund/volume/lof/index.html",
        ),
        "REITS" => (
            "不动产基金",
            "https://www.szse.cn/market/fund/volume/reits/index.html",
        ),
        _ => return Err("symbol 应为 {'ETF', 'LOF', 'REITS'}".to_string()),
    };
    let random = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| format!("读取系统时间失败: {error}"))?
        .as_millis()
        .to_string();
    let client = reqwest::Client::builder()
        .user_agent(UA_GENERAL)
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;
    let response = client
        .get("https://www.szse.cn/api/report/ShowReport")
        .header("Referer", referer)
        .header("Host", "www.szse.cn")
        .query(&[
            ("SHOWTYPE", "xlsx"),
            ("CATALOGID", "scsj_fund_jjgm"),
            ("TABKEY", "tab1"),
            ("txtStart", start.format("%Y-%m-%d").to_string().as_str()),
            ("txtEnd", end.format("%Y-%m-%d").to_string().as_str()),
            ("jjlb", jjlb),
            ("random", random.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("请求深交所基金规模失败: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("深交所基金规模接口错误: {}", response.status()));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("读取深交所基金规模文件失败: {}", e))?;
    let mut workbook: calamine::Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(bytes))
        .map_err(|e| format!("解析深交所基金规模 Excel 失败: {}", e))?;
    let sheet = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| "深交所基金规模 Excel 缺少工作表".to_string())?;
    let range = workbook
        .worksheet_range(&sheet)
        .map_err(|e| format!("读取深交所基金规模工作表失败: {}", e))?;

    let rows = range.rows();
    let mut headers: Vec<String> = Vec::new();
    let mut result = Vec::new();
    for (index, row) in rows.enumerate() {
        if index == 0 {
            headers = row
                .iter()
                .map(|v| v.to_string().trim().to_string())
                .collect();
            continue;
        }
        let mut data = HashMap::new();
        let mut all_empty = true;
        for (i, value) in row.iter().enumerate() {
            let name = headers.get(i).map(String::as_str).unwrap_or("");
            if name.is_empty() {
                continue;
            }
            let target = if name == "基金规模(份)" {
                "基金份额"
            } else {
                name
            };
            let value = match value {
                calamine::Data::Float(v) if target == "日期" => {
                    all_empty = false;
                    excel_serial_date(*v)
                }
                calamine::Data::Float(v) => {
                    all_empty = false;
                    Value::from(*v)
                }
                calamine::Data::Int(v) => {
                    all_empty = false;
                    Value::from(*v)
                }
                calamine::Data::String(v) => {
                    if !v.trim().is_empty() {
                        all_empty = false;
                    }
                    if target == "日期" {
                        date_string(Some(&Value::String(v.trim().to_string())))
                    } else {
                        Value::String(v.trim().to_string())
                    }
                }
                calamine::Data::DateTime(v) if target == "日期" => {
                    all_empty = false;
                    excel_serial_date(v.as_f64())
                }
                calamine::Data::DateTimeIso(v) if target == "日期" => {
                    all_empty = false;
                    date_string(Some(&Value::String(v.clone())))
                }
                calamine::Data::Bool(v) => {
                    all_empty = false;
                    Value::Bool(*v)
                }
                _ => Value::Null,
            };
            if target == "基金份额" {
                data.insert(
                    target.to_string(),
                    numeric(if value.is_null() { None } else { Some(&value) }),
                );
            } else if target == "基金代码" {
                let code = match &value {
                    Value::Number(n) => format!(
                        "{:06}",
                        n.as_i64().unwrap_or(n.as_f64().unwrap_or(0.0) as i64)
                    ),
                    Value::String(s) => {
                        s.chars().filter(|c| c.is_ascii_digit()).collect::<String>()
                    }
                    _ => String::new(),
                };
                data.insert(
                    target.to_string(),
                    if code.is_empty() {
                        Value::Null
                    } else {
                        Value::String(format!("{:0>6}", code))
                    },
                );
            } else if target == "日期" {
                data.insert(target.to_string(), date_string(Some(&value)));
            } else {
                data.insert(target.to_string(), value);
            }
        }
        if all_empty {
            continue;
        }
        for name in ["日期", "基金代码", "基金简称", "基金份额"] {
            data.entry(name.to_string()).or_insert(Value::Null);
        }
        result.push(MacroItem { data });
    }
    Ok(result)
}

fn parse_jsonp(text: &str) -> Result<Value, String> {
    let start = text
        .find("({")
        .ok_or_else(|| "新浪 JSONP 响应缺少对象起始符".to_string())?;
    let object_start = start + 1;
    let object_end = text[object_start..]
        .rfind('}')
        .map(|i| object_start + i + 1)
        .ok_or_else(|| "新浪 JSONP 响应缺少对象结束符".to_string())?;
    serde_json::from_str(&text[object_start..object_end])
        .map_err(|e| format!("解析新浪基金规模 JSON 失败: {}", e))
}

pub async fn fund_scale_structured_sina() -> Result<Vec<MacroItem>, String> {
    let url = "http://vip.stock.finance.sina.com.cn/fund_center/data/jsonp.php/IO.XSRV2.CallbackList['cRrwseM7NWX68rDa']/NetValueReturn_Service.NetValueReturnCX";
    let client = reqwest::Client::builder()
        .user_agent(UA_GENERAL)
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;
    let response = client
        .get(url)
        .query(&[
            ("page", "1"),
            ("num", "1000"),
            ("sort", "zmjgm"),
            ("asc", "0"),
            ("ccode", ""),
            ("type2", ""),
            ("type3", ""),
        ])
        .send()
        .await
        .map_err(|e| format!("请求新浪分级基金规模失败: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("新浪分级基金规模接口错误: {}", response.status()));
    }
    let text = response
        .text()
        .await
        .map_err(|e| format!("读取新浪基金规模响应失败: {}", e))?;
    let json = parse_jsonp(&text)?;
    let rows = json
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "新浪基金规模响应缺少 data 数组".to_string())?;
    let mut result = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let obj = row
            .as_object()
            .ok_or_else(|| "新浪基金规模数据行格式错误".to_string())?;
        let mut data = HashMap::new();
        data.insert("序号".to_string(), Value::from(index as u64 + 1));
        data.insert(
            "基金代码".to_string(),
            obj.get("symbol").cloned().unwrap_or(Value::Null),
        );
        data.insert(
            "基金简称".to_string(),
            obj.get("sname").cloned().unwrap_or(Value::Null),
        );
        data.insert("单位净值".to_string(), numeric(obj.get("dwjz")));
        data.insert("总募集规模".to_string(), numeric(obj.get("zmjgm")));
        data.insert("最近总份额".to_string(), numeric(obj.get("zjzfe")));
        data.insert("成立日期".to_string(), date_string(obj.get("clrq")));
        data.insert(
            "基金经理".to_string(),
            obj.get("jjjl").cloned().unwrap_or(Value::Null),
        );
        data.insert("更新日期".to_string(), date_string(obj.get("jzrq")));
        result.push(MacroItem { data });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_xq_symbol() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let err = runtime
            .block_on(fund_individual_detail_info_xq(Some("abc")))
            .unwrap_err();
        assert!(err.contains("6 位"));
    }

    #[test]
    fn validates_szse_params() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        assert!(runtime
            .block_on(fund_scale_daily_szse(Some("20260230"), None, None))
            .unwrap_err()
            .contains("有效日期"));
        assert!(runtime
            .block_on(fund_scale_daily_szse(
                Some("20260402"),
                Some("20260401"),
                None
            ))
            .unwrap_err()
            .contains("不能大于"));
        assert!(runtime
            .block_on(fund_scale_daily_szse(None, None, Some("BAD")))
            .unwrap_err()
            .contains("symbol"));
        assert_eq!(
            excel_serial_date(46113.0),
            Value::String("2026-04-01".to_string())
        );
    }

    #[test]
    fn parses_sina_jsonp() {
        let value = parse_jsonp("callback({\"data\":[{\"symbol\":\"000001\"}]});").unwrap();
        assert_eq!(value["data"][0]["symbol"], "000001");
    }
}
