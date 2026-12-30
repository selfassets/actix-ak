use super::{get_json, json_rows, named_row, query_value, OptionQuery};
use serde_json::{json, Map, Value};

const EM_URL: &str = "https://push2.eastmoney.com/api/qt/clist/get";
const UT: &str = "b2884a393a59ad64002292a3e90d46a5";

pub(super) async fn dispatch(function: &str, query: OptionQuery) -> Result<Vec<Value>, String> {
    match function {
        "option_realtime_em" => realtime().await,
        "option_current_cffex_em" => current_cffex().await,
        "option_min_em" => minute(&query).await,
        "option_lhb_em" => lhb(&query).await,
        "option_premium_analysis_em" => analysis(function).await,
        "option_risk_analysis_em" => analysis(function).await,
        "option_value_analysis_em" => analysis(function).await,
        _ => Err(format!("未实现的东方财富期权接口: {function}")),
    }
}

async fn realtime() -> Result<Vec<Value>, String> {
    let params = [
        ("pn", "1".to_string()),
        ("pz", "100".to_string()),
        ("po", "1".to_string()),
        ("np", "1".to_string()),
        ("ut", "bd1d9ddb04089700cf9c27f6f7426281".to_string()),
        ("fltt", "2".to_string()),
        ("invt", "2".to_string()),
        ("fid", "f3".to_string()),
        ("fs", "m:10,m:12,m:140,m:141,m:151,m:163,m:226".to_string()),
        (
            "fields",
            "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f12,f13,f14,f15,f16,f17,f18,f20,f21,f23,f24,f25,f22,f28,f11,f62,f128,f136,f115,f152,f133,f108,f163,f161,f162".to_string(),
        ),
    ];
    let json = get_json("https://23.push2.eastmoney.com/api/qt/clist/get", &params).await?;
    let mut result = clist_rows(
        &json,
        &[
            ("f12", "代码"),
            ("f13", "市场标识"),
            ("f14", "名称"),
            ("f2", "最新价"),
            ("f4", "涨跌额"),
            ("f3", "涨跌幅"),
            ("f5", "成交量"),
            ("f6", "成交额"),
            ("f115", "持仓量"),
            ("f163", "行权价"),
            ("f162", "剩余日"),
            ("f161", "日增"),
            ("f18", "昨结"),
            ("f17", "今开"),
        ],
    );
    result.extend(current_cffex().await?);
    for (index, row) in result.iter_mut().enumerate() {
        if let Some(object) = row.as_object_mut() {
            object.insert("序号".to_string(), json!(index + 1));
        }
    }
    Ok(result)
}

async fn current_cffex() -> Result<Vec<Value>, String> {
    let params = [
        ("orderBy", "zdf".to_string()),
        ("sort", "desc".to_string()),
        ("pageSize", "20000".to_string()),
        ("pageIndex", "0".to_string()),
        ("token", "58b2fa8f54638b60b87d69b31969089c".to_string()),
        (
            "field",
            "dm,sc,name,p,zsjd,zde,zdf,f152,vol,cje,ccl,xqj,syr,rz,zjsj,o".to_string(),
        ),
        ("blockName", "callback".to_string()),
    ];
    let json = get_json("https://futsseapi.eastmoney.com/list/option/221", &params).await?;
    let rows = json_rows(json.get("list").unwrap_or(&Value::Null));
    let mapping = [
        ("dm", "代码"),
        ("sc", "市场标识"),
        ("name", "名称"),
        ("p", "最新价"),
        ("zde", "涨跌额"),
        ("zdf", "涨跌幅"),
        ("vol", "成交量"),
        ("cje", "成交额"),
        ("ccl", "持仓量"),
        ("xqj", "行权价"),
        ("syr", "剩余日"),
        ("rz", "日增"),
        ("zjsj", "昨结"),
        ("o", "今开"),
    ];
    Ok(rows
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let mut item = named_row(row, &mapping);
            if let Some(object) = item.as_object_mut() {
                object.insert("序号".to_string(), json!(index + 1));
            }
            item
        })
        .collect())
}

async fn analysis(function: &str) -> Result<Vec<Value>, String> {
    let (fid, fields, mapping): (&str, &str, &[(&str, &str)]) = match function {
        "option_premium_analysis_em" => (
            "f250",
            "f1,f2,f3,f12,f13,f14,f161,f250,f330,f331,f332,f333,f334,f335,f337,f301,f152",
            &[
                ("f12", "期权代码"),
                ("f14", "期权名称"),
                ("f2", "最新价"),
                ("f3", "涨跌幅"),
                ("f330", "行权价"),
                ("f331", "折溢价率"),
                ("f337", "标的名称"),
                ("f301", "标的最新价"),
                ("f152", "标的涨跌幅"),
                ("f335", "盈亏平衡价"),
                ("f332", "到期日"),
            ],
        ),
        "option_risk_analysis_em" => (
            "f12",
            "f1,f2,f3,f12,f13,f14,f302,f303,f325,f326,f327,f329,f328,f301,f152,f154",
            &[
                ("f12", "期权代码"),
                ("f14", "期权名称"),
                ("f2", "最新价"),
                ("f3", "涨跌幅"),
                ("f303", "杠杆比率"),
                ("f325", "实际杠杆比率"),
                ("f326", "Delta"),
                ("f327", "Gamma"),
                ("f329", "Vega"),
                ("f328", "Theta"),
                ("f301", "Rho"),
                ("f302", "到期日"),
            ],
        ),
        _ => (
            "f301",
            "f1,f2,f3,f12,f13,f14,f298,f299,f249,f300,f330,f331,f332,f333,f334,f335,f336,f301,f152",
            &[
                ("f12", "期权代码"),
                ("f14", "期权名称"),
                ("f2", "最新价"),
                ("f300", "时间价值"),
                ("f330", "内在价值"),
                ("f298", "隐含波动率"),
                ("f331", "理论价格"),
                ("f336", "标的名称"),
                ("f301", "标的最新价"),
                ("f152", "标的近一年波动率"),
                ("f332", "到期日"),
            ],
        ),
    };
    let params = [
        ("fid", fid.to_string()),
        ("po", "1".to_string()),
        ("pz", "100".to_string()),
        ("pn", "1".to_string()),
        ("np", "1".to_string()),
        ("fltt", "2".to_string()),
        ("invt", "2".to_string()),
        ("ut", UT.to_string()),
        ("fields", fields.to_string()),
        ("fs", "m:10".to_string()),
    ];
    let json = get_json(EM_URL, &params).await?;
    Ok(clist_rows(&json, mapping))
}

async fn lhb(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "510050");
    let date = query_value(query.date.as_ref(), "20220121");
    let indicator = query_value(query.indicator.as_ref(), "期权交易情况-认沽交易量");
    validate_date(&date)?;
    let (range, fields) = match indicator.as_str() {
        "期权交易情况-认沽交易量" => (
            0..7,
            [
                ("TRADE_VOLUME", "交易量"),
                ("TRADE_VOLUME_CHANGE", "增减"),
                ("NET_TRADE_VOLUME", "净认沽量"),
                ("TRADE_VOLUME_RATIO", "占总交易量比例"),
            ],
        ),
        "期权持仓情况-认沽持仓量" => (
            7..14,
            [
                ("SELL_POSITION", "持仓量"),
                ("SELL_POSITION_CHANGE", "增减"),
                ("NET_SELL_POSITION", "净持仓量"),
                ("SELL_POSITION_RATIO", "占总交易量比例"),
            ],
        ),
        "期权交易情况-认购交易量" => (
            14..21,
            [
                ("BUY_VOLUME", "交易量"),
                ("BUY_VOLUME_CHANGE", "增减"),
                ("NET_BUY_VOLUME", "净交易量"),
                ("BUY_VOLUME_RATIO", "占总交易量比例"),
            ],
        ),
        "期权持仓情况-认购持仓量" => (
            21..usize::MAX,
            [
                ("BUY_POSITION", "持仓量"),
                ("BUY_POSITION_CHANGE", "增减"),
                ("NET_BUY_POSITION", "净持仓量"),
                ("BUY_POSITION_RATIO", "占总交易量比例"),
            ],
        ),
        _ => return Err(format!("不支持的期权龙虎榜指标: {indicator}")),
    };
    let trade_date = format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..8]);
    let filter = format!(r#"(SECURITY_CODE="{symbol}")(TRADE_DATE='{trade_date}')"#);
    let params = [
        ("type", "RPT_IF_BILLBOARD_TD".to_string()),
        ("sty", "ALL".to_string()),
        ("filter", filter),
        ("p", "1".to_string()),
        ("pss", "200".to_string()),
        ("source", "IFBILLBOARD".to_string()),
        ("client", "WEB".to_string()),
        ("ut", UT.to_string()),
    ];
    let json = get_json("https://datacenter-web.eastmoney.com/api/data/get", &params).await?;
    let rows = json
        .pointer("/result/data")
        .cloned()
        .unwrap_or(Value::Array(Vec::new()));
    let shared = [
        ("TRADE_TYPE", "交易类型"),
        ("TRADE_DATE", "交易日期"),
        ("SECURITY_CODE", "证券代码"),
        ("TARGET_NAME", "标的名称"),
        ("MEMBER_RANK", "名次"),
        ("MEMBER_NAME_ABBR", "机构"),
    ];
    Ok(json_rows(&rows)
        .into_iter()
        .enumerate()
        .filter(|(index, _)| range.contains(index))
        .map(|(_, row)| {
            let mut item = row.clone();
            if let Some(object) = item.as_object_mut() {
                for (source, target) in &shared {
                    if let Some(value) = row.get(*source) {
                        object.insert((*target).to_string(), value.clone());
                    }
                }
                for (source, target) in &fields {
                    if let Some(value) = row.get(*source) {
                        object.insert((*target).to_string(), value.clone());
                    }
                }
            }
            item
        })
        .collect())
}

async fn minute(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "MO2404-P-4450");
    let secid = if symbol.contains('.') {
        symbol
    } else {
        let current = realtime().await?;
        let option = current
            .iter()
            .find(|row| row.get("代码").and_then(Value::as_str) == Some(symbol.as_str()))
            .ok_or_else(|| format!("东方财富期权行情中不存在合约 {symbol}"))?;
        let market = option
            .get("市场标识")
            .map(super::string_value)
            .ok_or_else(|| format!("东方财富期权合约 {symbol} 缺少市场标识"))?;
        format!("{market}.{symbol}")
    };
    let params = [
        ("secid", secid),
        (
            "fields1",
            "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f11,f12,f13,f14,f17".to_string(),
        ),
        ("fields2", "f51,f53,f54,f55,f56,f57,f58".to_string()),
        ("iscr", "0".to_string()),
        ("iscca", "0".to_string()),
        ("ut", "f057cbcbce2a86e2866ab8877db1d059".to_string()),
        ("ndays", "1".to_string()),
        ("cb", "quotepushdata1".to_string()),
    ];
    let text = super::get_text(
        "https://push2.eastmoney.com/api/qt/stock/trends2/get",
        &params,
    )
    .await?;
    let json = super::jsonp_value(&text)?;
    let rows = json
        .pointer("/data/trends")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let columns = ["time", "close", "high", "low", "volume", "amount", "unused"];
    Ok(rows
        .iter()
        .filter_map(Value::as_str)
        .map(|row| {
            row.split(',')
                .zip(columns)
                .filter(|(_, key)| *key != "unused")
                .map(|(value, key)| (key.to_string(), Value::String(value.to_string())))
                .collect::<serde_json::Map<String, Value>>()
                .into()
        })
        .collect())
}

fn clist_rows(json: &Value, mapping: &[(&str, &str)]) -> Vec<Value> {
    let Some(data) = json.get("data") else {
        return Vec::new();
    };
    let Some(diff) = data.get("diff") else {
        return Vec::new();
    };
    let mut rows = if let Some(array) = diff.as_array() {
        array.clone()
    } else if let Some(object) = diff.as_object() {
        let mut entries: Vec<_> = object.iter().collect();
        entries.sort_by_key(|(key, _)| key.parse::<usize>().unwrap_or(usize::MAX));
        entries
            .into_iter()
            .map(|(_, value)| value.clone())
            .collect()
    } else {
        Vec::new()
    };
    rows.shrink_to_fit();
    rows.iter()
        .map(|row| {
            let named = named_row(row, mapping);
            if named.as_object().is_some_and(Map::is_empty) {
                row.clone()
            } else {
                named
            }
        })
        .collect()
}

fn validate_date(date: &str) -> Result<(), String> {
    if date.len() != 8 || chrono::NaiveDate::parse_from_str(date, "%Y%m%d").is_err() {
        return Err("date 必须为有效的 YYYYMMDD 日期".to_string());
    }
    Ok(())
}
