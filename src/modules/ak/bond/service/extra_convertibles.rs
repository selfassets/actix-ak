//! Additional convertible-bond data sources.

use super::*;
use serde_json::{Map, Value};
use std::ops::{Deref, DerefMut};

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone, Default)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct ExtraConvertibleRow {
    #[serde(flatten)]
    pub data: HashMap<String, Value>,
}

impl FromIterator<(String, Value)> for ExtraConvertibleRow {
    fn from_iter<T: IntoIterator<Item = (String, Value)>>(iter: T) -> Self {
        Self {
            data: HashMap::from_iter(iter),
        }
    }
}

impl Deref for ExtraConvertibleRow {
    type Target = HashMap<String, Value>;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for ExtraConvertibleRow {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

pub type DataRow = ExtraConvertibleRow;

fn json_text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

fn numeric_value(value: Option<&Value>) -> Value {
    json_text(value)
        .and_then(|text| text.parse::<f64>().ok())
        .filter(|number| number.is_finite())
        .map(Value::from)
        .unwrap_or(Value::Null)
}

fn date_value(value: Option<&Value>) -> Value {
    let Some(text) = json_text(value) else {
        return Value::Null;
    };
    let date = text.split(['T', ' ']).next().unwrap_or_default();
    if date.len() == 10
        && date.as_bytes()[4] == b'-'
        && date.as_bytes()[7] == b'-'
        && date
            .bytes()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        Value::String(date.to_string())
    } else {
        Value::Null
    }
}

fn first_integer(text: &str) -> Option<usize> {
    let digits = text
        .split(|character: char| !character.is_ascii_digit())
        .find(|part| !part.is_empty())?;
    digits.parse().ok()
}

fn ceil_page_count(total: usize, page_size: usize) -> usize {
    total.div_ceil(page_size)
}

fn market_security_id(symbol: &str) -> Result<String, String> {
    let market = symbol
        .get(..2)
        .ok_or_else(|| format!("无效的可转债代码 {symbol:?}，代码须以 sh 或 sz 开头"))?;
    let code = &symbol[2..];
    let market_id = match market {
        "sh" => "1",
        "sz" => "0",
        _ => return Err(format!("无效的可转债市场前缀 {market:?}，须为 sh 或 sz")),
    };
    if code.is_empty() {
        return Err("可转债代码不能为空".to_string());
    }
    Ok(format!("{market_id}.{code}"))
}

fn map_rows(json: &Value, path: &str, context: &str) -> Result<Vec<DataRow>, String> {
    let value = path
        .split('.')
        .try_fold(json, |current, key| current.get(key))
        .ok_or_else(|| format!("{context}响应中缺少 {path} 字段"))?;
    let rows = value
        .as_array()
        .ok_or_else(|| format!("{context}响应中的 {path} 不是列表"))?;
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            row.as_object()
                .map(|object| object.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
                .ok_or_else(|| format!("{context}响应第 {} 行不是对象", index + 1))
        })
        .collect()
}

async fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|error| format!("构建 HTTP 客户端失败: {error}"))
}

async fn checked_json(response: reqwest::Response, context: &str) -> Result<Value, String> {
    if !response.status().is_success() {
        return Err(format!("{context}接口响应状态码: {}", response.status()));
    }
    response
        .json()
        .await
        .map_err(|error| format!("解析{context} JSON 失败: {error}"))
}

/// 同花顺-数据中心-可转债申购与行情列表。
pub async fn get_bond_cb_list_ths() -> Result<Vec<DataRow>, String> {
    let client = http_client().await?;
    let response = client
        .get("https://data.10jqka.com.cn/ipo/kzz/")
        .send()
        .await
        .map_err(|error| format!("请求同花顺可转债列表失败: {error}"))?;
    let json = checked_json(response, "同花顺可转债").await?;
    let rows = map_rows(&json, "list", "同花顺可转债")?;

    let fields = [
        ("债券代码", "bond_code", false, false),
        ("债券简称", "bond_name", false, false),
        ("申购日期", "sub_date", false, true),
        ("申购代码", "sub_code", false, false),
        ("原股东配售码", "share_code", false, false),
        ("每股获配额", "quota", true, false),
        ("计划发行量", "plan_total", true, false),
        ("实际发行量", "issue_total", true, false),
        ("中签公布日", "sign_date", false, true),
        ("中签号", "number", false, false),
        ("上市日期", "listing_date", false, true),
        ("正股代码", "code", false, false),
        ("正股简称", "name", false, false),
        ("转股价格", "price", true, false),
        ("到期时间", "expire_date", false, true),
        ("中签率", "success_rate", false, false),
    ];
    Ok(rows
        .iter()
        .map(|row| {
            fields
                .iter()
                .map(|(name, source, numeric, date)| {
                    let value = if *numeric {
                        numeric_value(row.get(*source))
                    } else if *date {
                        date_value(row.get(*source))
                    } else {
                        row.get(*source).cloned().unwrap_or(Value::Null)
                    };
                    ((*name).to_string(), value)
                })
                .collect()
        })
        .collect())
}

/// 集思录-可转债列表。
pub async fn get_bond_cb_jsl(cookie: Option<String>) -> Result<Vec<DataRow>, String> {
    let client = http_client().await?;
    let mut request = client
        .post("https://www.jisilu.cn/data/cbnew/cb_list_new/")
        .header("Accept", "application/json, text/javascript, */*; q=0.01")
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .header("Cache-Control", "no-cache")
        .header(
            "Content-Type",
            "application/x-www-form-urlencoded; charset=UTF-8",
        )
        .header("Origin", "https://www.jisilu.cn")
        .header("Pragma", "no-cache")
        .header("Referer", "https://www.jisilu.cn/data/cbnew/")
        .header("X-Requested-With", "XMLHttpRequest")
        .query(&[(
            "___jsl",
            format!("LST___t={}", chrono::Utc::now().timestamp_millis()),
        )])
        .json(&serde_json::json!({
            "fprice": "",
            "tprice": "",
            "curr_iss_amt": "",
            "volume": "",
            "svolume": "",
            "premium_rt": "",
            "ytm_rt": "",
            "market": "",
            "rating_cd": "",
            "is_search": "N",
            "market_cd[]": "szcy",
            "btype": "",
            "listed": "Y",
            "qflag": "N",
            "sw_cd": "",
            "bond_ids": "",
            "rp": "50"
        }));
    if let Some(cookie) = cookie {
        request = request.header("Cookie", cookie);
    }
    let response = request
        .send()
        .await
        .map_err(|error| format!("请求集思录可转债列表失败: {error}"))?;
    let json = checked_json(response, "集思录可转债").await?;
    let rows = map_rows(&json, "rows", "集思录可转债")?;
    let names = [
        ("代码", "bond_id"),
        ("转债名称", "bond_nm"),
        ("现价", "price"),
        ("涨跌幅", "increase_rt"),
        ("正股代码", "stock_id"),
        ("正股名称", "stock_nm"),
        ("正股价", "sprice"),
        ("正股涨跌", "sincrease_rt"),
        ("正股PB", "pb"),
        ("转股价", "convert_price"),
        ("转股价值", "convert_value"),
        ("转股溢价率", "premium_rt"),
        ("债券评级", "rating_cd"),
        ("回售触发价", "put_convert_price"),
        ("强赎触发价", "force_redeem_price"),
        ("转债占比", "convert_amt_ratio"),
        ("到期时间", "maturity_dt"),
        ("剩余年限", "year_left"),
        ("剩余规模", "curr_iss_amt"),
        ("成交额", "volume"),
        ("换手率", "turnover_rt"),
        ("到期税前收益", "ytm_rt"),
        ("双低", "dblow"),
    ];
    let numeric = [
        "现价",
        "涨跌幅",
        "正股价",
        "正股涨跌",
        "正股PB",
        "转股价",
        "转股价值",
        "转股溢价率",
        "回售触发价",
        "强赎触发价",
        "转债占比",
        "剩余年限",
        "剩余规模",
        "成交额",
        "换手率",
        "到期税前收益",
        "双低",
    ];

    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            let cell = row
                .get("cell")
                .and_then(Value::as_object)
                .ok_or_else(|| format!("集思录可转债响应第 {} 行缺少 cell 对象", index + 1))?;
            let data = names
                .iter()
                .map(|(name, source)| {
                    let value = if numeric.contains(name) {
                        numeric_value(cell.get(*source))
                    } else if *name == "到期时间" {
                        date_value(cell.get(*source))
                    } else {
                        cell.get(*source).cloned().unwrap_or(Value::Null)
                    };
                    ((*name).to_string(), value)
                })
                .collect();
            Ok(data)
        })
        .collect()
}

/// 新浪财经-沪深可转债实时行情。
pub async fn get_bond_cb_realtime_sina() -> Result<Vec<DataRow>, String> {
    let client = http_client().await?;
    let count_response = client
        .get("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeStockCountSimple")
        .query(&[("node", "hskzz_z")])
        .send()
        .await
        .map_err(|error| format!("请求新浪可转债总数失败: {error}"))?;
    if !count_response.status().is_success() {
        return Err(format!(
            "新浪可转债总数接口状态码: {}",
            count_response.status()
        ));
    }
    let total_text = count_response
        .text()
        .await
        .map_err(|error| format!("读取新浪可转债总数失败: {error}"))?;
    let total = first_integer(&total_text)
        .ok_or_else(|| format!("新浪可转债总数响应不包含整数: {total_text:?}"))?;
    let page_count = ceil_page_count(total, 80);

    let mut output = Vec::new();
    for page in 1..=page_count {
        let response = client
            .get("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeDataSimple")
            .query(&[
                ("page", page.to_string()),
                ("num", "80".to_string()),
                ("sort", "symbol".to_string()),
                ("asc", "1".to_string()),
                ("node", "hskzz_z".to_string()),
                ("_s_r_a", "page".to_string()),
            ])
            .send()
            .await
            .map_err(|error| format!("请求新浪可转债第 {page} 页失败: {error}"))?;
        if !response.status().is_success() {
            return Err(format!(
                "新浪可转债第 {page} 页接口状态码: {}",
                response.status()
            ));
        }
        let body = response
            .text()
            .await
            .map_err(|error| format!("读取新浪可转债第 {page} 页失败: {error}"))?;
        let rows: Vec<DataRow> = serde_json::from_str(&body)
            .map_err(|error| format!("解析新浪可转债第 {page} 页 JSON 失败: {error}"))?;
        if rows.is_empty() {
            break;
        }
        output.extend(rows);
    }
    Ok(output)
}

fn secid_for_symbol(symbol: &str) -> Result<String, String> {
    market_security_id(symbol)
}

fn build_minute_row(parts: &[&str], period: &str) -> Result<DataRow, String> {
    let columns: &[(&str, usize, bool)] = if period == "1" {
        &[
            ("时间", 0, false),
            ("开盘", 1, true),
            ("收盘", 2, true),
            ("最高", 3, true),
            ("最低", 4, true),
            ("成交量", 5, true),
            ("成交额", 6, true),
            ("最新价", 7, true),
        ]
    } else {
        &[
            ("时间", 0, false),
            ("开盘", 1, true),
            ("收盘", 2, true),
            ("最高", 3, true),
            ("最低", 4, true),
            ("成交量", 5, true),
            ("成交额", 6, true),
            ("振幅", 7, true),
            ("涨跌幅", 8, true),
            ("涨跌额", 9, true),
            ("换手率", 10, true),
        ]
    };
    if parts.len() < columns.len() {
        return Err(format!(
            "东方财富分钟行情字段不足: 期望至少 {} 列，实际 {} 列",
            columns.len(),
            parts.len()
        ));
    }
    Ok(columns
        .iter()
        .map(|(name, index, numeric)| {
            let value = if *numeric {
                parts[*index]
                    .parse::<f64>()
                    .ok()
                    .filter(|number| number.is_finite())
                    .map(Value::from)
                    .unwrap_or(Value::Null)
            } else {
                Value::String(parts[*index].to_string())
            };
            ((*name).to_string(), value)
        })
        .collect())
}

fn parse_trend_rows(
    json: &Value,
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> Result<Vec<DataRow>, String> {
    let trends = json["data"]["trends"]
        .as_array()
        .ok_or_else(|| "东方财富响应中缺少 data.trends 列表".to_string())?;
    trends
        .iter()
        .enumerate()
        .map(|(index, row)| {
            row.as_str()
                .ok_or_else(|| format!("东方财富分钟行情第 {} 行不是字符串", index + 1))
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|row| {
            let date = row.split(',').next().unwrap_or_default();
            start_date.is_none_or(|start| date >= start) && end_date.is_none_or(|end| date <= end)
        })
        .map(|row| build_minute_row(&row.split(',').collect::<Vec<_>>(), "1"))
        .collect()
}

fn parse_kline_rows(
    json: &Value,
    start_date: Option<&str>,
    end_date: Option<&str>,
) -> Result<Vec<DataRow>, String> {
    let klines = json["data"]["klines"]
        .as_array()
        .ok_or_else(|| "东方财富响应中缺少 data.klines 列表".to_string())?;
    klines
        .iter()
        .enumerate()
        .map(|(index, row)| {
            row.as_str()
                .ok_or_else(|| format!("东方财富 K 线第 {} 行不是字符串", index + 1))
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter(|row| {
            let date = row.split(',').next().unwrap_or_default();
            start_date.is_none_or(|start| date >= start) && end_date.is_none_or(|end| date <= end)
        })
        .map(|row| build_minute_row(&row.split(',').collect::<Vec<_>>(), "15"))
        .collect()
}

/// 东方财富网-可转债分时行情。
pub async fn get_bond_cb_hist_min_em(
    symbol: String,
    period: String,
    adjust: String,
    start_date: String,
    end_date: String,
) -> Result<Vec<DataRow>, String> {
    let secid = secid_for_symbol(&symbol)?;
    let client = http_client().await?;
    if period == "1" {
        let response = client
            .get("https://push2.eastmoney.com/api/qt/stock/trends2/get")
            .query(&[
                ("secid", secid.as_str()),
                ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f11,f12,f13"),
                ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58"),
                ("iscr", "0"),
                ("iscca", "0"),
                ("ut", "f057cbcbce2a86e2866ab8877db1d059"),
                ("ndays", "1"),
            ])
            .send()
            .await
            .map_err(|error| format!("请求东方财富可转债分钟行情失败: {error}"))?;
        let json = checked_json(response, "东方财富可转债分钟行情").await?;
        parse_trend_rows(&json, Some(&start_date), Some(&end_date))
    } else {
        let adjust_code = match adjust.as_str() {
            "" => "0",
            "qfq" => "1",
            "hfq" => "2",
            _ => return Err(format!("不支持的复权方式 {adjust:?}，须为空、qfq 或 hfq")),
        };
        if !matches!(period.as_str(), "5" | "15" | "30" | "60") {
            return Err(format!(
                "不支持的分钟周期 {period:?}，须为 1、5、15、30 或 60"
            ));
        }
        let response = client
            .get("https://push2his.eastmoney.com/api/qt/stock/kline/get")
            .query(&[
                ("secid", secid.as_str()),
                ("klt", period.as_str()),
                ("fqt", adjust_code),
                ("lmt", "66"),
                ("end", "20500000"),
                ("iscca", "1"),
                ("fields1", "f1,f2,f3,f4,f5"),
                ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
                ("ut", "7eea3edcaed734bea9cbfc24409ed989"),
                ("forcect", "1"),
            ])
            .send()
            .await
            .map_err(|error| format!("请求东方财富可转债 K 线失败: {error}"))?;
        let json = checked_json(response, "东方财富可转债 K 线").await?;
        parse_kline_rows(&json, Some(&start_date), Some(&end_date))
    }
}

fn parse_pre_min_rows(json: &Value) -> Result<Vec<DataRow>, String> {
    let trends = json["data"]["trends"]
        .as_array()
        .ok_or_else(|| "东方财富响应中缺少 data.trends 列表".to_string())?;
    trends
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let row = row
                .as_str()
                .ok_or_else(|| format!("东方财富盘前行情第 {} 行不是字符串", index + 1))?;
            build_minute_row(&row.split(',').collect::<Vec<_>>(), "1")
        })
        .collect()
}

/// 东方财富网-可转债盘前分时行情。
pub async fn get_bond_cb_pre_min_em(symbol: String) -> Result<Vec<DataRow>, String> {
    let secid = secid_for_symbol(&symbol)?;
    let client = http_client().await?;
    let response = client
        .get("https://push2.eastmoney.com/api/qt/stock/trends2/get")
        .query(&[
            ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f11,f12,f13"),
            ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58"),
            ("ndays", "1"),
            ("iscr", "1"),
            ("iscca", "0"),
            ("secid", secid.as_str()),
        ])
        .send()
        .await
        .map_err(|error| format!("请求东方财富可转债盘前行情失败: {error}"))?;
    let json = checked_json(response, "东方财富可转债盘前行情").await?;
    parse_pre_min_rows(&json)
}

fn get_field<'a>(row: &'a Map<String, Value>, candidates: &[&str]) -> Option<&'a Value> {
    candidates.iter().find_map(|key| row.get(*key))
}

fn eastmoney_cb_list_row(row: &Map<String, Value>) -> DataRow {
    let fields: [(&str, &[&str], bool, bool); 19] = [
        ("债券代码", &["SECURITY_CODE"], false, false),
        ("债券简称", &["SECURITY_NAME_ABBR"], false, false),
        ("申购日期", &["PUBLIC_START_DATE"], false, true),
        ("申购代码", &["APPLY_CODE"], false, false),
        ("申购上限", &["ONLINE_ISSUE_MAX"], true, false),
        ("正股代码", &["CONVERT_STOCK_CODE"], false, false),
        ("正股简称", &["CONVERT_STOCK_NAME"], false, false),
        ("正股价", &["CONVERT_STOCK_PRICE"], true, false),
        ("转股价", &["TRANSFER_PRICE"], true, false),
        ("转股价值", &["TRANSFER_VALUE"], true, false),
        ("债现价", &["CURRENT_BOND_PRICE"], true, false),
        ("转股溢价率", &["TRANSFER_PREMIUM_RATIO"], true, false),
        (
            "原股东配售-股权登记日",
            &["EQUITY_RECORD_DATE"],
            false,
            true,
        ),
        (
            "原股东配售-每股配售额",
            &["EQUITY_PREALLOTMENT"],
            true,
            false,
        ),
        ("发行规模", &["ISSUE_AMOUNT"], true, false),
        ("中签号发布日", &["BALLOT_NUM_PUBLISH_DATE"], false, true),
        ("中签率", &["ONLINE_GENERAL_LWR"], true, false),
        ("上市时间", &["LIST_DATE"], false, true),
        ("信用评级", &["RATING"], false, false),
    ];
    fields
        .iter()
        .map(|(name, candidates, numeric, date)| {
            let source = get_field(row, candidates);
            let value = if *numeric {
                numeric_value(source)
            } else if *date {
                date_value(source)
            } else {
                source.cloned().unwrap_or(Value::Null)
            };
            ((*name).to_string(), value)
        })
        .collect()
}

/// 东方财富网-可转债发行与上市列表。
pub async fn get_bond_cb_list_em() -> Result<Vec<DataRow>, String> {
    const URL: &str = "https://datacenter-web.eastmoney.com/api/data/v1/get";
    const QUOTE_COLUMNS: &str = "f2~01~CONVERT_STOCK_CODE~CONVERT_STOCK_PRICE,f235~10~SECURITY_CODE~TRANSFER_PRICE,f236~10~SECURITY_CODE~TRANSFER_VALUE,f2~10~SECURITY_CODE~CURRENT_BOND_PRICE,f237~10~SECURITY_CODE~TRANSFER_PREMIUM_RATIO,f239~10~SECURITY_CODE~RESALE_TRIG_PRICE,f240~10~SECURITY_CODE~REDEEM_TRIG_PRICE,f23~01~CONVERT_STOCK_CODE~PBV_RATIO";
    let client = http_client().await?;
    let base_params = [
        ("sortColumns", "PUBLIC_START_DATE"),
        ("sortTypes", "-1"),
        ("pageSize", "500"),
        ("reportName", "RPT_BOND_CB_LIST"),
        ("columns", "ALL"),
        ("quoteColumns", QUOTE_COLUMNS),
        ("source", "WEB"),
        ("client", "WEB"),
    ];
    let first_response = client
        .get(URL)
        .query(&base_params)
        .query(&[("pageNumber", "1")])
        .send()
        .await
        .map_err(|error| format!("请求东方财富可转债列表失败: {error}"))?;
    let first_json = checked_json(first_response, "东方财富可转债列表").await?;
    let pages = first_json["result"]["pages"]
        .as_u64()
        .or_else(|| first_json["result"]["pages"].as_str()?.parse::<u64>().ok())
        .ok_or_else(|| "东方财富可转债列表响应缺少有效 result.pages".to_string())?;
    let mut output = Vec::new();

    for page in 1..=pages {
        let json = if page == 1 {
            first_json.clone()
        } else {
            let response = client
                .get(URL)
                .query(&base_params)
                .query(&[("pageNumber", page.to_string())])
                .send()
                .await
                .map_err(|error| format!("请求东方财富可转债第 {page} 页失败: {error}"))?;
            checked_json(response, "东方财富可转债列表").await?
        };
        let Some(rows) = json["result"]["data"].as_array() else {
            if json["result"]["data"].is_null() {
                continue;
            }
            return Err(format!(
                "东方财富可转债第 {page} 页响应中的 result.data 不是列表"
            ));
        };
        for (index, row) in rows.iter().enumerate() {
            let object = row
                .as_object()
                .ok_or_else(|| format!("东方财富可转债第 {page} 页第 {} 行不是对象", index + 1))?;
            let mut parsed = eastmoney_cb_list_row(object);
            let bond_price = parsed.get("债现价").cloned().unwrap_or(Value::Null);
            if bond_price.is_null() {
                parsed.insert("债现价".to_string(), Value::from(100));
            }
            output.push(parsed);
        }
    }
    Ok(output)
}

/// 东方财富网-可转债详情。
pub async fn get_bond_cb_info_em(
    symbol: String,
    indicator: String,
) -> Result<Vec<DataRow>, String> {
    let report_name = match indicator.as_str() {
        "基本信息" => "RPT_BOND_CB_LIST",
        "中签号" => "RPT_CB_BALLOTNUM",
        "筹资用途" => "RPT_BOND_BS_OPRFINVESTITEM",
        "重要日期" => "RPT_CB_IMPORTANTDATE",
        _ => return Ok(Vec::new()),
    };
    let quote_columns = if indicator == "基本信息" {
        "f2~01~CONVERT_STOCK_CODE~CONVERT_STOCK_PRICE,f235~10~SECURITY_CODE~TRANSFER_PRICE,f236~10~SECURITY_CODE~TRANSFER_VALUE,f2~10~SECURITY_CODE~CURRENT_BOND_PRICE,f237~10~SECURITY_CODE~TRANSFER_PREMIUM_RATIO,f239~10~SECURITY_CODE~RESALE_TRIG_PRICE,f240~10~SECURITY_CODE~REDEEM_TRIG_PRICE,f23~01~CONVERT_STOCK_CODE~PBV_RATIO"
    } else {
        ""
    };
    let mut params = vec![
        ("reportName", report_name.to_string()),
        ("columns", "ALL".to_string()),
        ("quoteColumns", quote_columns.to_string()),
        ("quoteType", "0".to_string()),
        ("source", "WEB".to_string()),
        ("client", "WEB".to_string()),
        ("filter", format!("(SECURITY_CODE=\"{symbol}\")")),
    ];
    if indicator == "筹资用途" {
        params.push(("sortColumns", "SORT".to_string()));
        params.push(("sortTypes", "1".to_string()));
    }
    let client = http_client().await?;
    let response = client
        .get("https://datacenter-web.eastmoney.com/api/data/v1/get")
        .query(&params)
        .send()
        .await
        .map_err(|error| format!("请求东方财富可转债详情失败: {error}"))?;
    let json = checked_json(response, "东方财富可转债详情").await?;
    let Some(rows) = json["result"]["data"].as_array() else {
        if json["result"]["data"].is_null() {
            return Ok(Vec::new());
        }
        return Err("东方财富可转债详情响应中的 result.data 不是列表".to_string());
    };
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            row.as_object()
                .map(|object| {
                    object
                        .iter()
                        .map(|(key, value)| (key.clone(), value.clone()))
                        .collect()
                })
                .ok_or_else(|| format!("东方财富可转债详情第 {} 行不是对象", index + 1))
        })
        .collect()
}

/// 新浪财经沪深债券总页数（每页 80 条）。
pub async fn get_zh_bond_hs_page_count() -> Result<usize, String> {
    let client = http_client().await?;
    let response = client
        .get("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeStockCountSimple")
        .query(&[("node", "hs_z")])
        .send()
        .await
        .map_err(|error| format!("请求新浪沪深债券总数失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("新浪沪深债券总数接口状态码: {}", response.status()));
    }
    let text = response
        .text()
        .await
        .map_err(|error| format!("读取新浪沪深债券总数失败: {error}"))?;
    let total =
        first_integer(&text).ok_or_else(|| format!("新浪沪深债券总数响应不包含整数: {text:?}"))?;
    Ok(ceil_page_count(total, 80))
}

fn parse_sina_bond_page(json: &Value) -> Result<Vec<DataRow>, String> {
    let rows = json
        .as_array()
        .ok_or_else(|| "新浪沪深债券响应不是列表".to_string())?;
    const FIELDS: [(&str, &str, bool); 13] = [
        ("代码", "symbol", false),
        ("名称", "name", false),
        ("最新价", "trade", true),
        ("涨跌额", "pricechange", true),
        ("涨跌幅", "changepercent", true),
        ("买入", "buy", true),
        ("卖出", "sell", true),
        ("昨收", "settlement", true),
        ("今开", "open", true),
        ("最高", "high", true),
        ("最低", "low", true),
        ("成交量", "volume", true),
        ("成交额", "amount", true),
    ];
    rows.iter()
        .enumerate()
        .map(|(index, row)| {
            let object = row
                .as_object()
                .ok_or_else(|| format!("新浪沪深债券第 {} 行不是对象", index + 1))?;
            Ok(FIELDS
                .iter()
                .map(|(name, source, numeric)| {
                    let value = if *numeric {
                        numeric_value(object.get(*source))
                    } else {
                        object.get(*source).cloned().unwrap_or(Value::Null)
                    };
                    ((*name).to_string(), value)
                })
                .collect())
        })
        .collect()
}

/// 新浪财经-沪深债券实时行情，可通过页码范围控制抓取量。
pub async fn get_bond_zh_hs_realtime_sina(
    start_page: String,
    end_page: String,
) -> Result<Vec<DataRow>, String> {
    let start_page = start_page
        .parse::<usize>()
        .map_err(|error| format!("start_page 必须为非负整数: {error}"))?;
    let requested_end = end_page
        .parse::<usize>()
        .map_err(|error| format!("end_page 必须为非负整数: {error}"))?;
    let page_count = get_zh_bond_hs_page_count().await?;
    let end_page = requested_end.min(page_count);
    let client = http_client().await?;
    let mut output = Vec::new();
    for page in start_page..=end_page {
        let response = client
            .get("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeDataSimple")
            .query(&[
                ("page", page.to_string()),
                ("num", "80".to_string()),
                ("sort", "symbol".to_string()),
                ("asc", "1".to_string()),
                ("node", "hs_z".to_string()),
                ("_s_r_a", "page".to_string()),
            ])
            .send()
            .await
            .map_err(|error| format!("请求新浪沪深债券第 {page} 页失败: {error}"))?;
        if !response.status().is_success() {
            return Err(format!(
                "新浪沪深债券第 {page} 页接口状态码: {}",
                response.status()
            ));
        }
        let body = response
            .text()
            .await
            .map_err(|error| format!("读取新浪沪深债券第 {page} 页失败: {error}"))?;
        let json: Value = serde_json::from_str(&body)
            .map_err(|error| format!("解析新浪沪深债券第 {page} 页 JSON 失败: {error}"))?;
        if json.as_array().is_some_and(Vec::is_empty) {
            break;
        }
        output.extend(parse_sina_bond_page(&json)?);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numeric_values_and_invalid_numbers() {
        assert_eq!(
            numeric_value(Some(&Value::String("12.5".into()))).as_f64(),
            Some(12.5)
        );
        assert!(numeric_value(Some(&Value::String("--".into()))).is_null());
    }

    #[test]
    fn serializes_dynamic_rows_as_flat_json_objects() {
        let row: DataRow = [("代码".to_string(), Value::String("123456".to_string()))]
            .into_iter()
            .collect();

        assert_eq!(
            serde_json::to_value(row).unwrap(),
            serde_json::json!({"代码": "123456"})
        );
    }

    #[test]
    fn normalizes_dates_and_rejects_invalid_dates() {
        assert_eq!(
            date_value(Some(&Value::String("2025-01-02T12:30:00".into()))).as_str(),
            Some("2025-01-02")
        );
        assert!(date_value(Some(&Value::String("not-a-date".into()))).is_null());
    }

    #[test]
    fn rounds_up_sina_page_count() {
        assert_eq!(
            first_integer("total: 81").map(|n| ceil_page_count(n, 80)),
            Some(2)
        );
        assert_eq!(first_integer("0").map(|n| ceil_page_count(n, 80)), Some(0));
        assert!(first_integer("none").is_none());
    }

    #[test]
    fn builds_and_filters_eastmoney_minute_rows() {
        let response = serde_json::json!({
            "data": {
                "trends": [
                    "2025-01-01 09:30,10,11,12,9,100,1000,11",
                    "2025-01-01 09:31,11,12,13,10,200,2000,12"
                ]
            }
        });
        let rows = parse_trend_rows(&response, Some("2025-01-01 09:31"), None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["开盘"].as_f64(), Some(11.0));
        assert_eq!(rows[0]["成交额"].as_f64(), Some(2000.0));
    }

    #[test]
    fn converts_market_code_to_eastmoney_security_id() {
        assert_eq!(secid_for_symbol("sh113570").unwrap(), "1.113570");
        assert_eq!(secid_for_symbol("sz128039").unwrap(), "0.128039");
        assert!(secid_for_symbol("bj123456").is_err());
    }
}
