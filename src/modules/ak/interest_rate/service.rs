//! 拆借利率与利率数据服务

use crate::modules::ak::interest_rate::dto::{InterbankRateItem, InterbankRateQuery};
use chrono::{NaiveDate, Utc};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

fn market_code(value: &str) -> Option<&'static str> {
    match value {
        "上海银行同业拆借市场" => Some("001"),
        "中国银行同业拆借市场" => Some("002"),
        "伦敦银行同业拆借市场" => Some("003"),
        "欧洲银行同业拆借市场" => Some("004"),
        "香港银行同业拆借市场" => Some("005"),
        "新加坡银行同业拆借市场" => Some("006"),
        _ => None,
    }
}

fn currency_code(value: &str) -> Option<&'static str> {
    match value {
        "Shibor人民币" | "Chibor人民币" => Some("CNY"),
        "Libor英镑" => Some("GBP"),
        "Libor欧元" | "Euribor欧元" => Some("EUR"),
        "Libor美元" | "Hibor美元" | "Sibor美元" => Some("USD"),
        "Libor日元" => Some("JPY"),
        "Hibor人民币" => Some("CNH"),
        "Hibor港币" => Some("HKD"),
        "Sibor星元" => Some("SGD"),
        _ => None,
    }
}

fn indicator_code(value: &str) -> Option<&'static str> {
    match value {
        "隔夜" => Some("001"),
        "1周" => Some("101"),
        "2周" => Some("102"),
        "3周" => Some("103"),
        "1月" => Some("201"),
        "2月" => Some("202"),
        "3月" => Some("203"),
        "4月" => Some("204"),
        "5月" => Some("205"),
        "6月" => Some("206"),
        "7月" => Some("207"),
        "8月" => Some("208"),
        "9月" => Some("209"),
        "10月" => Some("210"),
        "11月" => Some("211"),
        "1年" => Some("301"),
        _ => None,
    }
}

fn parse_date(value: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(value, "%Y%m%d")
        .map_err(|_| format!("日期格式应为有效的 YYYYMMDD: {value}"))
}

fn validate_month_range(start: &str, end: &str, recent_year_only: bool) -> Result<(), String> {
    let start_date = parse_date(start)?;
    let end_date = parse_date(end)?;
    if end_date < start_date {
        return Err("结束日期不得早于开始日期".to_string());
    }
    if (end_date - start_date).num_days() > 31 {
        return Err("开始和结束日期范围不得超过一个月".to_string());
    }
    if recent_year_only && start_date < Utc::now().date_naive() - chrono::Days::new(365) {
        return Err("该接口仅支持查询近一年数据".to_string());
    }
    Ok(())
}

fn as_number(value: &Value) -> Value {
    match value {
        Value::Number(_) => value.clone(),
        Value::String(text) => text
            .trim()
            .parse::<f64>()
            .map(Value::from)
            .unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

fn jin10_row(date: &str, rates: &Value, terms: &[&str]) -> Value {
    let mut row = Map::new();
    row.insert("日期".into(), json!(date));
    for term in terms {
        let pair = rates.get(*term).and_then(Value::as_array);
        row.insert(
            format!("{term}-定价"),
            pair.and_then(|values| values.first())
                .map(as_number)
                .unwrap_or(Value::Null),
        );
        row.insert(
            format!("{term}-涨跌幅"),
            pair.and_then(|values| values.get(1))
                .map(as_number)
                .unwrap_or(Value::Null),
        );
    }
    Value::Object(row)
}

/// 东方财富-拆借利率一览
pub async fn get_rate_interbank(
    query: InterbankRateQuery,
) -> Result<Vec<InterbankRateItem>, String> {
    let market = query
        .market
        .unwrap_or_else(|| "上海银行同业拆借市场".to_string());
    let symbol = query.symbol.unwrap_or_else(|| "Shibor人民币".to_string());
    let indicator = query.indicator.unwrap_or_else(|| "隔夜".to_string());

    let market_code = market_code(&market).ok_or_else(|| format!("不支持的 market: {market}"))?;
    let currency_code =
        currency_code(&symbol).ok_or_else(|| format!("不支持的 symbol: {symbol}"))?;
    let indicator_id =
        indicator_code(&indicator).ok_or_else(|| format!("不支持的 indicator: {indicator}"))?;

    let filter_param = format!(
        "(MARKET_CODE=\"{}\")(CURRENCY_CODE=\"{}\")(INDICATOR_ID=\"{}\")",
        market_code, currency_code, indicator_id
    );

    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let base_params = [
            ("reportName", "RPT_IMP_INTRESTRATEN"),
            (
                "columns",
                "REPORT_DATE,REPORT_PERIOD,IR_RATE,CHANGE_RATE,INDICATOR_ID,LATEST_RECORD,MARKET,MARKET_CODE,CURRENCY,CURRENCY_CODE",
            ),
            ("quoteColumns", ""),
            ("filter", filter_param.as_str()),
            ("pageSize", "500"),
            ("sortTypes", "-1"),
            ("sortColumns", "REPORT_DATE"),
            ("source", "WEB"),
            ("client", "WEB"),
        ];
    let first = client
        .get(url)
        .query(&base_params)
        .query(&[
            ("pageNumber", "1"),
            ("p", "1"),
            ("pageNo", "1"),
            ("pageNum", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求东方财富拆借利率失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("东方财富接口响应失败: {e}"))?
        .json::<Value>()
        .await
        .map_err(|e| format!("解析拆借利率 JSON 失败: {e}"))?;
    let pages = first["result"]["pages"].as_u64().unwrap_or(0).min(1000);
    let mut result = Vec::new();
    for page in 1..=pages {
        let json_val = if page == 1 {
            first.clone()
        } else {
            let page = page.to_string();
            client
                .get(url)
                .query(&base_params)
                .query(&[
                    ("pageNumber", page.as_str()),
                    ("p", page.as_str()),
                    ("pageNo", page.as_str()),
                    ("pageNum", page.as_str()),
                ])
                .send()
                .await
                .map_err(|e| format!("请求东方财富拆借利率第 {page} 页失败: {e}"))?
                .error_for_status()
                .map_err(|e| format!("东方财富接口响应失败: {e}"))?
                .json::<Value>()
                .await
                .map_err(|e| format!("解析拆借利率 JSON 失败: {e}"))?
        };
        let data_arr = json_val["result"]["data"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        for row in &data_arr {
            let date = row["REPORT_DATE"]
                .as_str()
                .map(|s| s.chars().take(10).collect());
            let rate = row["IR_RATE"].as_f64();
            let change_rate = row["CHANGE_RATE"].as_f64();
            let mkt_name = row["MARKET"].as_str().map(|s| s.to_string());
            let curr_code = row["CURRENCY_CODE"].as_str().map(|s| s.to_string());

            let mut extra = HashMap::new();
            if let Some(obj) = row.as_object() {
                for (k, v) in obj {
                    extra.insert(k.clone(), v.clone());
                }
            }

            result.push(InterbankRateItem {
                date,
                rate,
                change_rate,
                market: mkt_name,
                currency: curr_code,
                extra,
            });
        }
    }

    Ok(result)
}

pub async fn interest_rate_repo_query_cm(symbol: &str) -> Result<Vec<Value>, String> {
    let (url, columns) = match symbol {
        "回购定盘利率" => (
            "https://www.chinamoney.com.cn/r/cms/www/chinamoney/data/currency/frr-chrt.csv",
            ["date", "FR001", "FR007", "FR014"],
        ),
        "银银间回购定盘利率" => (
            "https://www.chinamoney.com.cn/r/cms/www/chinamoney/data/currency/fdr-chrt.csv",
            ["date", "FDR001", "FDR007", "FDR014"],
        ),
        _ => return Err(format!("不支持的 symbol: {symbol}")),
    };
    let bytes = reqwest::Client::new()
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求回购定盘利率 CSV 失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("回购定盘利率接口响应失败: {e}"))?
        .bytes()
        .await
        .map_err(|e| format!("读取回购定盘利率 CSV 失败: {e}"))?;
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(bytes.as_ref());
    let mut output = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|e| format!("解析回购定盘利率 CSV 失败: {e}"))?;
        if record.is_empty() {
            continue;
        }
        let mut row = Map::new();
        for (index, key) in columns.iter().enumerate() {
            let value = record.get(index).unwrap_or_default();
            row.insert(
                (*key).to_string(),
                if index == 0 {
                    json!(value)
                } else {
                    as_number(&json!(value))
                },
            );
        }
        output.push(Value::Object(row));
    }
    output.sort_by(|a, b| a["date"].as_str().cmp(&b["date"].as_str()));
    Ok(output)
}

pub async fn interest_rate_repo_hist_cm(start: &str, end: &str) -> Result<Vec<Value>, String> {
    validate_month_range(start, end, false)?;
    let start = parse_date(start)?.format("%Y-%m-%d").to_string();
    let end = parse_date(end)?.format("%Y-%m-%d").to_string();
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建中国外汇交易中心 HTTP 客户端失败: {e}"))?;
    let response: Value = client
        .post("https://www.chinamoney.com.cn/ags/ms/cm-u-bk-currency/FrrHis")
        .query(&[
            ("lang", "CN"),
            ("startDate", start.as_str()),
            ("endDate", end.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("请求回购定盘利率历史失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("回购定盘利率历史接口响应失败: {e}"))?
        .json()
        .await
        .map_err(|e| format!("解析回购定盘利率历史 JSON 失败: {e}"))?;
    let records = response["records"].as_array().ok_or("响应缺少 records")?;
    let mut rows = Vec::new();
    for record in records {
        let rates = record
            .get("frValueMap")
            .and_then(Value::as_object)
            .ok_or("回购历史记录缺少 frValueMap")?;
        let mut row = Map::new();
        for key in [
            "date", "FR001", "FR007", "FR014", "FDR001", "FDR007", "FDR014",
        ] {
            row.insert(
                key.to_string(),
                if key == "date" {
                    rates.get(key).cloned().unwrap_or(Value::Null)
                } else {
                    as_number(rates.get(key).unwrap_or(&Value::Null))
                },
            );
        }
        rows.push(Value::Object(row));
    }
    rows.sort_by(|a, b| a["date"].as_str().cmp(&b["date"].as_str()));
    Ok(rows)
}

pub async fn interest_rate_swap_cm(start: &str, end: &str) -> Result<Vec<Value>, String> {
    validate_month_range(start, end, true)?;
    let start = parse_date(start)?.format("%Y-%m-%d").to_string();
    let end = parse_date(end)?.format("%Y-%m-%d").to_string();
    let response: Value = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建中国外汇交易中心 HTTP 客户端失败: {e}"))?
        .post("https://www.chinamoney.com.cn/ags/ms/cm-u-bk-shibor/IfccHis")
        .header(
            "Referer",
            "https://www.chinamoney.com.cn/chinese/bkcurvfxhis/?cfgItemType=72&curveType=FR007",
        )
        .header("X-Requested-With", "XMLHttpRequest")
        .form(&[
            ("cfgItemType", "72"),
            ("interestRateType", "0"),
            ("startDate", start.as_str()),
            ("endDate", end.as_str()),
            ("bidAskType", ""),
            ("lang", "CN"),
            ("quoteTime", "16:30"),
            ("pageSize", "5000"),
            ("pageNum", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求 FR007 互换曲线历史失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("FR007 互换曲线接口响应失败: {e}"))?
        .json()
        .await
        .map_err(|e| format!("解析 FR007 互换曲线 JSON 失败: {e}"))?;
    if response["head"]["rep_code"] != "200" {
        return Err(format!(
            "中国外汇交易中心返回错误: {}",
            response["head"]["rep_message"]
        ));
    }
    let terms = response["data"]["bigthRowName"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let records = response["records"].as_array().cloned().unwrap_or_default();
    let mut rows = Vec::new();
    for record in records {
        let mut row = Map::new();
        for (source, target) in [
            ("date", "日期"),
            ("bigthName", "曲线名称"),
            ("quoteTime", "时刻"),
            ("askBid", "价格类型"),
        ] {
            row.insert(target.to_string(), record[source].clone());
        }
        if let Some(prices) = record["configPrice"].as_array() {
            for (term, price) in terms.iter().zip(prices) {
                if let Some(term) = term.as_str() {
                    row.insert(term.to_string(), as_number(price));
                }
            }
        } else if let Some(prices) = record["configPrice"].as_object() {
            for term in &terms {
                if let Some(key) = term.as_str() {
                    row.insert(
                        key.to_string(),
                        as_number(prices.get(key).unwrap_or(&Value::Null)),
                    );
                }
            }
        }
        rows.push(Value::Object(row));
    }
    rows.sort_by(|a, b| a["日期"].as_str().cmp(&b["日期"].as_str()));
    Ok(rows)
}

pub async fn interest_rate_lpr_em() -> Result<Vec<Value>, String> {
    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建东方财富 HTTP 客户端失败: {e}"))?;
    let params = [
        ("reportName", "RPTA_WEB_RATE"),
        ("columns", "ALL"),
        ("sortColumns", "TRADE_DATE"),
        ("sortTypes", "-1"),
        ("token", "894050c76af8597a853f5b408b759f5d"),
        ("pageSize", "500"),
        ("p", "1"),
        ("pageNo", "1"),
        ("pageNum", "1"),
    ];
    let first: Value = client
        .get(url)
        .query(&params)
        .query(&[("pageNumber", "1")])
        .send()
        .await
        .map_err(|e| format!("请求东方财富 LPR 失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("东方财富 LPR 接口响应失败: {e}"))?
        .json()
        .await
        .map_err(|e| format!("解析东方财富 LPR JSON 失败: {e}"))?;
    let pages = first["result"]["pages"].as_u64().unwrap_or(0).min(1000);
    let mut output = Vec::new();
    for page in 1..=pages {
        let data = if page == 1 {
            first.clone()
        } else {
            let page = page.to_string();
            client
                .get(url)
                .query(&params)
                .query(&[
                    ("pageNumber", page.as_str()),
                    ("p", page.as_str()),
                    ("pageNo", page.as_str()),
                    ("pageNum", page.as_str()),
                ])
                .send()
                .await
                .map_err(|e| format!("请求东方财富 LPR 第 {page} 页失败: {e}"))?
                .error_for_status()
                .map_err(|e| format!("东方财富 LPR 接口响应失败: {e}"))?
                .json()
                .await
                .map_err(|e| format!("解析东方财富 LPR JSON 失败: {e}"))?
        };
        for item in data["result"]["data"].as_array().into_iter().flatten() {
            output.push(json!({
                "日期": item["TRADE_DATE"].as_str().map(|s| s.chars().take(10).collect::<String>()),
                "1年期LPR": as_number(&item["LPR1Y"]),
                "5年期以上LPR": as_number(&item["LPR5Y"]),
                "短期贷款利率": as_number(&item["RATE_1"]),
                "中长期贷款利率": as_number(&item["RATE_2"]),
            }));
        }
    }
    output.sort_by(|a, b| a["日期"].as_str().cmp(&b["日期"].as_str()));
    Ok(output)
}

async fn jin10_interbank(url: &str, terms: &[&str]) -> Result<Vec<Value>, String> {
    let response: Value = reqwest::Client::new()
        .get(url)
        .query(&[("_", Utc::now().timestamp_millis().to_string())])
        .send()
        .await
        .map_err(|e| format!("请求金十拆借利率数据失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("金十拆借利率接口响应失败: {e}"))?
        .json()
        .await
        .map_err(|e| format!("解析金十拆借利率 JSON 失败: {e}"))?;
    let values = response["values"]
        .as_object()
        .ok_or("金十响应缺少 values")?;
    let mut rows = Vec::new();
    for (date, rates) in values {
        rows.push(jin10_row(date, rates, terms));
    }
    rows.sort_by(|a, b| a["日期"].as_str().cmp(&b["日期"].as_str()));
    Ok(rows)
}

pub async fn interest_rate_shibor_js() -> Result<Vec<Value>, String> {
    jin10_interbank(
        "https://cdn.jin10.com/data_center/reports/il_1.json",
        &["O/N", "1W", "2W", "1M", "3M", "6M", "9M", "1Y"],
    )
    .await
}

pub async fn interest_rate_hibor_js() -> Result<Vec<Value>, String> {
    jin10_interbank(
        "https://cdn.jin10.com/data_center/reports/il_2.json",
        &["1W", "2W", "1M", "3M", "6M", "1Y", "ON", "2M"],
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_supported_interbank_parameters() {
        assert_eq!(market_code("上海银行同业拆借市场"), Some("001"));
        assert_eq!(currency_code("Hibor港币"), Some("HKD"));
        assert_eq!(indicator_code("3月"), Some("203"));
        assert_eq!(market_code("未知市场"), None);
        assert_eq!(currency_code("未知品种"), None);
        assert_eq!(indicator_code("未知期限"), None);
    }

    #[test]
    fn validates_date_ranges_before_upstream_requests() {
        assert!(validate_month_range("20261201", "20261230", false).is_ok());
        assert!(validate_month_range("20261230", "20261201", false).is_err());
        assert!(validate_month_range("20260101", "20260202", false).is_err());
        assert!(validate_month_range("20261201", "20261231", false).is_ok());
        assert!(validate_month_range("20261301", "20261315", false).is_err());
    }

    #[test]
    fn maps_jin10_tenors_and_null_values() {
        let row = jin10_row(
            "2026-12-30",
            &json!({"O/N": ["1.25", "0.05"], "1W": ["--", null]}),
            &["O/N", "1W"],
        );
        assert_eq!(row["日期"], "2026-12-30");
        assert_eq!(row["O/N-定价"], 1.25);
        assert_eq!(row["O/N-涨跌幅"], 0.05);
        assert_eq!(row["1W-定价"], Value::Null);
        assert_eq!(row["1W-涨跌幅"], Value::Null);
    }
}
