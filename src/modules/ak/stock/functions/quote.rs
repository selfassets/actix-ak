use serde_json::{json, Map, Value};
use std::collections::HashMap;

use super::StockParams;

const EM_CLIST: &str = "https://push2.eastmoney.com/api/qt/clist/get";
const EM_KLINE: &str = "https://push2his.eastmoney.com/api/qt/stock/kline/get";

fn param<'a>(params: &'a StockParams, key: &str, default: &'a str) -> &'a str {
    params.get(key).map(String::as_str).unwrap_or(default)
}

fn number(value: &Value) -> Value {
    if let Some(s) = value.as_str() {
        if let Ok(n) = s.parse::<f64>() {
            return json!(n);
        }
    }
    value.clone()
}

fn rows_from_values(rows: &[Value], columns: &[&str]) -> Vec<Value> {
    rows.iter()
        .map(|row| match row {
            Value::Array(values) => {
                let mut obj = Map::new();
                for (i, value) in values.iter().enumerate() {
                    if let Some(column) = columns.get(i) {
                        obj.insert((*column).to_string(), value.clone());
                    }
                }
                Value::Object(obj)
            }
            Value::Object(obj) => Value::Object(obj.clone()),
            other => json!({"value": other}),
        })
        .collect()
}

fn eastmoney_columns() -> HashMap<&'static str, &'static str> {
    HashMap::from([
        ("f2", "最新价"),
        ("f3", "涨跌幅"),
        ("f4", "涨跌额"),
        ("f5", "成交量"),
        ("f6", "成交额"),
        ("f7", "振幅"),
        ("f8", "换手率"),
        ("f9", "市盈率-动态"),
        ("f10", "量比"),
        ("f11", "5分钟涨跌"),
        ("f12", "代码"),
        ("f13", "市场"),
        ("f14", "名称"),
        ("f15", "最高"),
        ("f16", "最低"),
        ("f17", "今开"),
        ("f18", "昨收"),
        ("f20", "总市值"),
        ("f21", "流通市值"),
        ("f22", "涨速"),
        ("f23", "市净率"),
        ("f24", "60日涨跌幅"),
        ("f25", "年初至今涨跌幅"),
        ("f62", "主力净流入"),
        ("f128", "所属行业"),
        ("f191", "A股代码"),
        ("f186", "最新价-RMB"),
        ("f187", "A股-涨跌幅"),
        ("f188", "溢价"),
        ("f189", "比价"),
        ("f193", "名称"),
        ("f19", "总市值"),
    ])
}

fn secid(symbol: &str, kind: &str) -> String {
    let code = symbol.trim();
    if code.contains('.') {
        return code.to_string();
    }
    match kind {
        "hk" => format!("116.{code}"),
        "us" => {
            if let Some((market, code)) = code.split_once('.') {
                format!("{market}.{code}")
            } else {
                format!("105.{code}")
            }
        }
        _ => {
            let first = code.chars().next().unwrap_or('0');
            let market = if matches!(first, '5' | '6' | '9') {
                1
            } else {
                0
            };
            format!("{market}.{code}")
        }
    }
}

async fn get_json(url: &str, query: &[(&str, String)]) -> Result<Value, String> {
    let response = reqwest::Client::new()
        .get(url)
        .query(query)
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36",
        )
        .send()
        .await
        .map_err(|e| format!("request {url}: {e}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("read response from {url}: {e}"))?;
    if !status.is_success() {
        return Err(format!(
            "{url} returned HTTP {status}: {}",
            &body[..body.len().min(300)]
        ));
    }
    serde_json::from_str(&body).map_err(|e| format!("invalid JSON from {url}: {e}"))
}

async fn eastmoney_list(fs: &str, pz: usize) -> Result<Value, String> {
    let columns = "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f12,f13,f14,f15,f16,f17,f18,f20,f21,f22,f23,f24,f25,f62,f128";
    let mut result = Vec::new();
    let mut total = None;
    for page in 1..=100 {
        let data = get_json(
            EM_CLIST,
            &[
                ("pn", page.to_string()),
                ("pz", pz.to_string()),
                ("po", "1".into()),
                ("np", "1".into()),
                ("ut", "bd1d9ddb04089700cf9c27f6f7426281".into()),
                ("fltt", "2".into()),
                ("invt", "2".into()),
                ("fid", "f12".into()),
                ("fs", fs.into()),
                ("fields", columns.into()),
            ],
        )
        .await?;
        let data = data
            .get("data")
            .ok_or("Eastmoney response is missing data")?;
        if total.is_none() {
            total = data.get("total").and_then(Value::as_u64);
        }
        let Some(diff) = data.get("diff").and_then(Value::as_array) else {
            break;
        };
        if diff.is_empty() {
            break;
        }
        for item in diff {
            let mut row = Map::new();
            if let Some(fields) = item.as_object() {
                for (key, value) in fields {
                    if let Some(name) = eastmoney_columns().get(key.as_str()) {
                        row.insert((*name).to_string(), number(value));
                    }
                }
            }
            row.insert("序号".into(), json!(result.len() + 1));
            result.push(Value::Object(row));
        }
        if total.map(|n| result.len() as u64 >= n).unwrap_or(false) {
            break;
        }
    }
    Ok(Value::Array(result))
}

async fn eastmoney_history(
    symbol: &str,
    market: &str,
    period: &str,
    start: &str,
    end: &str,
    adjust: &str,
    minute: bool,
) -> Result<Value, String> {
    let (klt, columns) = if minute {
        (
            period.to_string(),
            vec![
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
            ],
        )
    } else {
        let klt = match period {
            "weekly" => "102",
            "monthly" => "103",
            _ => "101",
        };
        (
            klt.to_string(),
            vec![
                "日期",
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
            ],
        )
    };
    let fqt = match adjust {
        "qfq" => "1",
        "hfq" => "2",
        _ => "0",
    };
    let data = get_json(
        EM_KLINE,
        &[
            ("secid", secid(symbol, market)),
            ("klt", klt),
            ("fqt", fqt.into()),
            ("beg", start.to_string()),
            ("end", end.to_string()),
            ("lmt", "100000".into()),
            ("fields1", "f1,f2,f3,f4,f5,f6".into()),
            (
                "fields2",
                "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61".into(),
            ),
        ],
    )
    .await?;
    let klines = data
        .pointer("/data/klines")
        .and_then(Value::as_array)
        .or_else(|| data.pointer("/data/trends").and_then(Value::as_array))
        .ok_or("Eastmoney history response is missing klines")?;
    let rows = klines
        .iter()
        .filter_map(Value::as_str)
        .map(|line| {
            let values: Vec<Value> = line.split(',').map(|s| json!(s)).collect();
            rows_from_values(&[Value::Array(values)], &columns)
                .into_iter()
                .next()
                .unwrap_or(Value::Null)
        })
        .collect();
    Ok(Value::Array(rows))
}

fn strip_jsonp(text: &str) -> &str {
    let start = text.find('(').map(|i| i + 1).unwrap_or(0);
    let end = text.rfind(')').unwrap_or(text.len());
    text.get(start..end).unwrap_or(text)
}

fn sina_us_signature(input: &str) -> String {
    fn r64(value: u32, bit: u32) -> u32 {
        let value = value | value.wrapping_shl(6);
        value.wrapping_shr(bit % 6) & 63
    }

    let mut values = Vec::<u32>::new();
    let chars: Vec<u32> = input
        .chars()
        .map(|c| {
            let c = c as u32;
            if c & !255 != 0 {
                (c >> 8) ^ c
            } else {
                c
            }
        })
        .collect();
    for chunk in chars.chunks(3) {
        let c0 = chunk.first().copied().unwrap_or(0);
        let c1 = chunk.get(1).copied().unwrap_or(0);
        let c2 = chunk.get(2).copied().unwrap_or(0);
        values.extend([
            (c0 >> 2) & 63,
            ((c1 >> 4) | (c0 << 6)) & 63,
            ((c1 << 4) | (c2 >> 2)) & 63,
            c2 & 63,
        ]);
    }
    values.resize(values.len().max(16), 0);
    let mut r = 0u32;
    for (i, value) in values.iter().enumerate() {
        r ^= (r64(*value ^ (r | i as u32), i as u32) ^ r64(i as u32, r)) & 63;
    }
    for (i, value) in values.iter_mut().enumerate() {
        *value = (r64(r | (i as u32 & *value), r) ^ *value) & 63;
        r = r.wrapping_add(*value);
    }
    for i in 16..values.len() {
        let at = i % 16;
        values[at] ^= (values[i] + (i as u32 >> 4)) & 63;
    }
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_$";
    values
        .iter()
        .take(16)
        .map(|i| ALPHABET[*i as usize] as char)
        .collect()
}

async fn sina_us_list() -> Result<Vec<Value>, String> {
    let mut result = Vec::new();
    for page in 1..=1000 {
        let js = format!("US_CategoryService.getList?page={page}&num=20&sort=&asc=0&market=&id=");
        let signature = sina_us_signature(&js);
        let url = format!("http://stock.finance.sina.com.cn/usstock/api/jsonp.php/IO.XSRV2.CallbackList[{signature}]/US_CategoryService.getList");
        let text = get_text(
            &url,
            &[
                ("page", page.to_string()),
                ("num", "20".into()),
                ("sort", "".into()),
                ("asc", "0".into()),
                ("market", "".into()),
                ("id", "".into()),
            ],
        )
        .await?;
        let data: Value = serde_json::from_str(strip_jsonp(&text))
            .map_err(|e| format!("invalid Sina US stock page: {e}"))?;
        let items = data
            .get("data")
            .and_then(Value::as_array)
            .ok_or("Sina US stock response is missing data")?;
        if items.is_empty() {
            break;
        }
        result.extend(items.iter().cloned());
        let total = data.get("count").and_then(Value::as_u64).unwrap_or(0);
        if total > 0 && result.len() as u64 >= total {
            break;
        }
    }
    Ok(result)
}

async fn get_text(url: &str, query: &[(&str, String)]) -> Result<String, String> {
    let response = reqwest::Client::new()
        .get(url)
        .query(query)
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36",
        )
        .header(reqwest::header::REFERER, "https://finance.sina.com.cn/")
        .send()
        .await
        .map_err(|e| format!("request {url}: {e}"))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|e| format!("read response from {url}: {e}"))?;
    if !status.is_success() {
        return Err(format!("{url} returned HTTP {status}"));
    }
    Ok(text)
}

fn parse_sina_kline(text: &str) -> Result<Value, String> {
    let parsed: Value = serde_json::from_str(strip_jsonp(text))
        .map_err(|e| format!("invalid Sina kline response: {e}"))?;
    let arr = parsed
        .as_array()
        .ok_or("Sina kline response is not an array")?;
    let rows = arr
        .iter()
        .map(|item| {
            let mut row = Map::new();
            for key in ["day", "open", "high", "low", "close", "volume", "amount"] {
                if let Some(v) = item.get(key) {
                    row.insert(key.to_string(), number(v));
                }
            }
            Value::Object(row)
        })
        .collect();
    Ok(Value::Array(rows))
}

async fn eastmoney_topic(pool: &str, date: &str) -> Result<Value, String> {
    let url = format!("https://push2ex.eastmoney.com/{pool}");
    let data = get_json(
        &url,
        &[
            ("ut", "7eea3edcaed734bea9cbfc24409ed989".into()),
            ("dpt", "wz.ztzt".into()),
            ("Pageindex", "0".into()),
            ("pagesize", "10000".into()),
            ("date", date.into()),
        ],
    )
    .await?;
    let pool = data
        .pointer("/data/pool")
        .or_else(|| data.pointer("/data/list"))
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{url} response is missing data.pool"))?;
    let rows = pool
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let mut row = item.as_object().cloned().unwrap_or_default();
            row.insert("序号".into(), json!(i + 1));
            Value::Object(row)
        })
        .collect();
    Ok(Value::Array(rows))
}

async fn eastmoney_special_list(
    fs: &str,
    fields: &str,
    names: &[(&str, &str)],
) -> Result<Value, String> {
    let data = get_json(
        EM_CLIST,
        &[
            ("np", "1".into()),
            ("fltt", "1".into()),
            ("invt", "2".into()),
            ("fs", fs.into()),
            ("fields", fields.into()),
            ("fid", "f12".into()),
            ("pn", "1".into()),
            ("pz", "1000".into()),
            ("po", "1".into()),
            ("dect", "1".into()),
            ("wbp2u", "|0|0|0|web".into()),
        ],
    )
    .await?;
    let rows = data
        .pointer("/data/diff")
        .and_then(Value::as_array)
        .ok_or("Eastmoney list response is missing data.diff")?;
    let result = rows
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let mut row = Map::new();
            row.insert("序号".into(), json!(i + 1));
            for (field, name) in names {
                if let Some(value) = item.get(*field) {
                    row.insert((*name).to_string(), number(value));
                }
            }
            Value::Object(row)
        })
        .collect();
    Ok(Value::Array(result))
}

async fn dispatch_inner(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    let no_params = [
        "stock_zh_a_spot_em",
        "stock_sh_a_spot_em",
        "stock_sz_a_spot_em",
        "stock_bj_a_spot_em",
        "stock_new_a_spot_em",
        "stock_cy_a_spot_em",
        "stock_kc_a_spot_em",
        "stock_zh_ab_comparison_em",
        "stock_zh_b_spot_em",
        "stock_hk_spot_em",
        "stock_hk_main_board_spot_em",
        "stock_us_spot_em",
        "stock_hk_famous_spot_em",
        "stock_hk_spot_sina",
        "stock_zh_ah_spot_em",
        "stock_hsgt_sh_hk_spot_em",
        "stock_summary_sse",
        "stock_us_pink_spot_em",
        "stock_us_name_sina",
        "stock_us_spot_sina",
        "stock_zh_a_spot_sina",
        "stock_zh_a_st_em",
        "stock_zh_a_new_em",
        "stock_zh_a_stop_em",
        "stock_zh_a_new",
        "stock_zh_a_spot_tx",
        "stock_zh_ah_spot_tx",
        "stock_zh_ah_name_tx",
        "stock_zh_b_spot_sina",
        "stock_zh_kcb_spot_sina",
    ];
    if no_params.contains(&function) {
        let fs = match function {
            "stock_zh_a_spot_em" => Some("m:0 t:6,m:0 t:80,m:1 t:2,m:1 t:23,m:0 t:81 s:2048"),
            "stock_sh_a_spot_em" => Some("m:1 t:2,m:1 t:23"),
            "stock_sz_a_spot_em" => Some("m:0 t:6,m:0 t:80"),
            "stock_bj_a_spot_em" => Some("m:0 t:81 s:2048"),
            "stock_new_a_spot_em" => Some("m:0 f:8,m:1 f:8"),
            "stock_cy_a_spot_em" => Some("m:0 t:80"),
            "stock_kc_a_spot_em" => Some("m:1 t:23"),
            "stock_zh_b_spot_em" => Some("m:0 t:7,m:1 t:3"),
            "stock_hk_spot_em" => Some("m:128 t:3,m:128 t:4,m:128 t:1,m:128 t:2"),
            "stock_hk_main_board_spot_em" => Some("m:128 t:3"),
            "stock_us_spot_em" => Some("m:105,m:106,m:107"),
            "stock_hk_famous_spot_em" => Some("b:DLMK0106"),
            "stock_us_pink_spot_em" => Some("m:153"),
            "stock_zh_a_st_em" => Some("m:1 f:4,m:0 f:4"),
            "stock_zh_a_new_em" => Some("m:1 f:8,m:0 f:8"),
            "stock_zh_a_stop_em" => Some("m:1 s:2,m:0 s:2"),
            "stock_zh_ab_comparison_em" => Some("m:1 t:4"),
            _ => None,
        };
        if let Some(fs) = fs {
            return eastmoney_list(fs, 1000).await.map(Some);
        }
    }

    match function {
        "stock_zh_ah_spot_em" => {
            let names = [
                ("f193", "名称"),
                ("f12", "H股代码"),
                ("f2", "最新价-HKD"),
                ("f3", "H股-涨跌幅"),
                ("f191", "A股代码"),
                ("f186", "最新价-RMB"),
                ("f187", "A股-涨跌幅"),
                ("f189", "比价"),
                ("f188", "溢价"),
            ];
            let mut result = eastmoney_special_list(
                "b:DLMK0101",
                "f193,f191,f192,f12,f13,f14,f1,f2,f4,f3,f152,f186,f190,f187,f189,f188",
                &names,
            )
            .await?;
            if let Some(rows) = result.as_array_mut() {
                for row in rows {
                    for field in [
                        "最新价-HKD",
                        "最新价-RMB",
                        "H股-涨跌幅",
                        "A股-涨跌幅",
                        "比价",
                        "溢价",
                    ] {
                        if let Some(value) = row.get_mut(field) {
                            if let Some(n) = value.as_f64() {
                                *value = json!(
                                    n / if field == "最新价-HKD" {
                                        1000.0
                                    } else if field == "最新价-RMB" {
                                        100.0
                                    } else {
                                        100.0
                                    }
                                );
                            }
                        }
                    }
                }
            }
            Ok(Some(result))
        }
        "stock_zh_a_new" => {
            let mut rows = Vec::new();
            for page in 1..=200 {
                let text = get_text(
                    "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData",
                    &[
                        ("page", page.to_string()), ("num", "80".into()),
                        ("sort", "symbol".into()), ("asc", "1".into()),
                        ("node", "new_stock".into()), ("symbol", "".into()),
                        ("_s_r_a", "page".into()),
                    ],
                ).await?;
                let data: Value = serde_json::from_str(strip_jsonp(&text))
                    .map_err(|e| format!("invalid Sina new-share list: {e}"))?;
                let items = data
                    .as_array()
                    .ok_or("Sina new-share response is not an array")?;
                if items.is_empty() {
                    break;
                }
                rows.extend(items.iter().cloned());
            }
            Ok(Some(Value::Array(rows)))
        }
        "stock_hsgt_sh_hk_spot_em" => {
            let names = [
                ("f12", "代码"),
                ("f14", "名称"),
                ("f2", "最新价"),
                ("f4", "涨跌额"),
                ("f3", "涨跌幅"),
                ("f17", "今开"),
                ("f15", "最高"),
                ("f16", "最低"),
                ("f18", "昨收"),
                ("f5", "成交量"),
                ("f6", "成交额"),
            ];
            let mut result = eastmoney_special_list(
                "b:DLMK0144",
                "f12,f13,f14,f19,f1,f2,f4,f3,f152,f17,f18,f15,f16,f5,f6",
                &names,
            )
            .await?;
            if let Some(rows) = result.as_array_mut() {
                for row in rows {
                    for field in ["最新价", "涨跌额", "今开", "最高", "最低", "昨收"]
                    {
                        if let Some(value) = row.get_mut(field) {
                            if let Some(n) = value.as_f64() {
                                *value = json!(n / 1000.0);
                            }
                        }
                    }
                    for field in ["涨跌幅", "成交量", "成交额"] {
                        if let Some(value) = row.get_mut(field) {
                            if let Some(n) = value.as_f64() {
                                *value = json!(
                                    n / if field == "涨跌幅" {
                                        100.0
                                    } else {
                                        100000000.0
                                    }
                                );
                            }
                        }
                    }
                }
            }
            Ok(Some(result))
        }
        "stock_bid_ask_em" => {
            let symbol = param(params, "symbol", "000001");
            let data = get_json("https://push2.eastmoney.com/api/qt/stock/get", &[
                ("secid", secid(symbol, "a")),
                ("fields", "f31,f32,f33,f34,f35,f36,f37,f38,f39,f40,f11,f12,f13,f14,f15,f16,f17,f18,f19,f20,f43,f44,f45,f46,f47,f48,f49,f50,f51,f52,f60,f62,f71,f161,f168,f169,f170".into()),
            ]).await?;
            let obj = data
                .get("data")
                .and_then(Value::as_object)
                .ok_or("Eastmoney quote response is missing data")?;
            let fields = [
                ("sell_5", "f31"),
                ("sell_5_vol", "f32"),
                ("sell_4", "f33"),
                ("sell_4_vol", "f34"),
                ("sell_3", "f35"),
                ("sell_3_vol", "f36"),
                ("sell_2", "f37"),
                ("sell_2_vol", "f38"),
                ("sell_1", "f39"),
                ("sell_1_vol", "f40"),
                ("buy_1", "f19"),
                ("buy_1_vol", "f20"),
                ("buy_2", "f17"),
                ("buy_2_vol", "f18"),
                ("buy_3", "f15"),
                ("buy_3_vol", "f16"),
                ("buy_4", "f13"),
                ("buy_4_vol", "f14"),
                ("buy_5", "f11"),
                ("buy_5_vol", "f12"),
                ("最新", "f43"),
                ("均价", "f71"),
                ("涨幅", "f170"),
                ("涨跌", "f169"),
                ("总手", "f47"),
                ("金额", "f48"),
                ("换手", "f168"),
                ("量比", "f50"),
                ("最高", "f44"),
                ("最低", "f45"),
                ("今开", "f46"),
                ("昨收", "f60"),
                ("涨停", "f51"),
                ("跌停", "f52"),
                ("外盘", "f49"),
                ("内盘", "f161"),
            ];
            Ok(Some(Value::Array(
                fields
                    .iter()
                    .filter_map(|(name, key)| obj.get(*key).map(|v| json!({"item":name,"value":v})))
                    .collect(),
            )))
        }
        "stock_zh_a_hist_em" | "stock_hk_hist_em" | "stock_us_hist_em" => {
            let (default, market) = match function {
                "stock_hk_hist_em" => ("00593", "hk"),
                "stock_us_hist_em" => ("105.MSFT", "us"),
                _ => ("000001", "a"),
            };
            let result = eastmoney_history(
                param(params, "symbol", default),
                market,
                param(params, "period", "daily"),
                param(params, "start_date", "19700101"),
                param(params, "end_date", "20500101"),
                param(params, "adjust", ""),
                false,
            )
            .await?;
            Ok(Some(result))
        }
        "stock_zh_a_hist_min_em" | "stock_hk_hist_min_em" | "stock_us_hist_min_em" => {
            let (default, market) = match function {
                "stock_hk_hist_min_em" => ("01611", "hk"),
                "stock_us_hist_min_em" => ("105.ATER", "us"),
                _ => ("000001", "a"),
            };
            let result = eastmoney_history(
                param(params, "symbol", default),
                market,
                param(params, "period", "5"),
                &param(params, "start_date", "1979-09-01 09:32:00")[..10].replace('-', ""),
                &param(params, "end_date", "2222-01-01 09:32:00")[..10].replace('-', ""),
                param(params, "adjust", ""),
                true,
            )
            .await?;
            Ok(Some(result))
        }
        "stock_zh_a_hist_pre_min_em" => {
            let symbol = param(params, "symbol", "000001");
            let data = get_json(
                "https://push2his.eastmoney.com/api/qt/stock/trends2/get",
                &[
                    ("secid", secid(symbol, "a")),
                    ("ndays", "1".into()),
                    ("fields1", "f1,f2,f3,f4,f5,f6".into()),
                    ("fields2", "f51,f52,f53,f54,f55,f56,f57".into()),
                ],
            )
            .await?;
            let lines = data
                .pointer("/data/trends")
                .and_then(Value::as_array)
                .ok_or("missing intraday trends")?;
            Ok(Some(Value::Array(
                lines
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|line| {
                        rows_from_values(
                            &[json!(line.split(',').collect::<Vec<_>>())],
                            &["时间", "开盘", "收盘", "最高", "最低", "成交量", "成交额"],
                        )
                        .into_iter()
                        .next()
                        .unwrap_or(Value::Null)
                    })
                    .collect(),
            )))
        }
        "stock_zt_pool_em"
        | "stock_zt_pool_previous_em"
        | "stock_zt_pool_strong_em"
        | "stock_zt_pool_sub_new_em"
        | "stock_zt_pool_zbgc_em"
        | "stock_zt_pool_dtgc_em" => {
            let endpoint = match function {
                "stock_zt_pool_em" => "getTopicZTPool",
                "stock_zt_pool_previous_em" => "getYesterdayZTPool",
                "stock_zt_pool_strong_em" => "getTopicQSPool",
                "stock_zt_pool_sub_new_em" => "getTopicCXPooll",
                "stock_zt_pool_zbgc_em" => "getTopicZBPool",
                _ => "getTopicDTPool",
            };
            Ok(Some(
                eastmoney_topic(endpoint, param(params, "date", "20241008")).await?,
            ))
        }
        "stock_zh_growth_comparison_em"
        | "stock_zh_valuation_comparison_em"
        | "stock_zh_dupont_comparison_em"
        | "stock_zh_scale_comparison_em"
        | "stock_hk_growth_comparison_em"
        | "stock_hk_valuation_comparison_em"
        | "stock_hk_scale_comparison_em" => {
            let hk = function.starts_with("stock_hk_");
            let symbol = param(params, "symbol", if hk { "03900" } else { "SZ000895" });
            let (report, hk) = match function {
                "stock_zh_growth_comparison_em" => ("RPT_PCF10_INDUSTRY_GROWTH", false),
                "stock_zh_valuation_comparison_em" => ("RPT_PCF10_INDUSTRY_CVALUE", false),
                "stock_zh_dupont_comparison_em" => ("RPT_PCF10_INDUSTRY_DBFX", false),
                "stock_zh_scale_comparison_em" => ("RPT_PCF10_INDUSTRY_MARKET", false),
                "stock_hk_growth_comparison_em" => ("RPT_PCF10_INDUSTRY_HKGROWTH", true),
                "stock_hk_valuation_comparison_em" => ("RPT_PCF10_INDUSTRY_HKCVALUE", true),
                _ => ("RPT_PCF10_INDUSTRY_SCALE", true),
            };
            let secucode = if hk {
                format!("{}.HK", symbol)
            } else if symbol.len() > 2 {
                format!("{}.{}", &symbol[2..], &symbol[..2])
            } else {
                symbol.to_string()
            };
            let filter = if hk {
                format!("(SECUCODE=\"{secucode}\")(CORRE_SECUCODE=\"{secucode}\")")
            } else {
                format!("(SECUCODE=\"{secucode}\")")
            };
            let data = get_json(
                "https://datacenter.eastmoney.com/securities/api/data/v1/get",
                &[
                    ("reportName", report.into()),
                    ("columns", "ALL".into()),
                    ("quoteColumns", "".into()),
                    ("filter", filter),
                    ("pageNumber", "".into()),
                    ("pageSize", "".into()),
                    ("sortTypes", "1".into()),
                    ("sortColumns", "PAIMING".into()),
                    ("source", if hk { "F10" } else { "HSF10" }.into()),
                    ("client", "PC".into()),
                ],
            )
            .await?;
            let labels: &[(&str, &str)] = match function {
                "stock_zh_growth_comparison_em" => &[
                    ("CORRE_SECURITY_CODE", "代码"),
                    ("CORRE_SECURITY_NAME", "简称"),
                    ("MGSY_3Y", "基本每股收益增长率-3年复合"),
                    ("MGSYTB", "基本每股收益增长率-24A"),
                    ("MGSYTTM", "基本每股收益增长率-TTM"),
                    ("MGSY_1E", "基本每股收益增长率-25E"),
                    ("MGSY_2E", "基本每股收益增长率-26E"),
                    ("MGSY_3E", "基本每股收益增长率-27E"),
                    ("YYSR_3Y", "营业收入增长率-3年复合"),
                    ("YYSRTB", "营业收入增长率-24A"),
                    ("YYSRTTM", "营业收入增长率-TTM"),
                    ("YYSR_1E", "营业收入增长率-25E"),
                    ("YYSR_2E", "营业收入增长率-26E"),
                    ("YYSR_3E", "营业收入增长率-27E"),
                    ("JLR_3Y", "净利润增长率-3年复合"),
                    ("JLRTB", "净利润增长率-24A"),
                    ("JLRTTM", "净利润增长率-TTM"),
                    ("JLR_1E", "净利润增长率-25E"),
                    ("JLR_2E", "净利润增长率-26E"),
                    ("JLR_3E", "净利润增长率-27E"),
                    ("PAIMING", "基本每股收益增长率-3年复合排名"),
                ],
                "stock_zh_dupont_comparison_em" => &[
                    ("CORRE_SECURITY_CODE", "代码"),
                    ("CORRE_SECURITY_NAME", "简称"),
                    ("ROE_AVG", "ROE-3年平均"),
                    ("ROEPJ_L3", "ROE-22A"),
                    ("ROEPJ_L2", "ROE-23A"),
                    ("ROEPJ_L1", "ROE-24A"),
                    ("XSJLL_AVG", "净利率-3年平均"),
                    ("XSJLL_L3", "净利率-22A"),
                    ("XSJLL_L2", "净利率-23A"),
                    ("XSJLL_L1", "净利率-24A"),
                    ("TOAZZL_AVG", "总资产周转率-3年平均"),
                    ("TOAZZL_L3", "总资产周转率-22A"),
                    ("TOAZZL_L2", "总资产周转率-23A"),
                    ("TOAZZL_L1", "总资产周转率-24A"),
                    ("QYCS_AVG", "权益乘数-3年平均"),
                    ("QYCS_L3", "权益乘数-22A"),
                    ("QYCS_L2", "权益乘数-23A"),
                    ("QYCS_L1", "权益乘数-24A"),
                    ("PAIMING", "ROE-3年平均排名"),
                ],
                "stock_zh_valuation_comparison_em" => &[
                    ("PAIMING", "排名"),
                    ("CORRE_SECURITY_CODE", "代码"),
                    ("CORRE_SECURITY_NAME", "简称"),
                    ("PEG", "PEG"),
                    ("PE_TTM", "市盈率-TTM"),
                    ("PE_1Y", "市盈率-25E"),
                    ("PE_2Y", "市盈率-26E"),
                    ("PE_3Y", "市盈率-27E"),
                    ("PS", "市销率-24A"),
                    ("PS_TTM", "市销率-TTM"),
                    ("PS_1Y", "市销率-25E"),
                    ("PS_2Y", "市销率-26E"),
                    ("PS_3Y", "市销率-27E"),
                    ("PB", "市净率-24A"),
                    ("PB_MRQ", "市净率-MRQ"),
                    ("PCE", "市现率1-24A"),
                    ("PCE_TTM", "市现率1-TTM"),
                    ("PCF", "市现率2-24A"),
                    ("PCF_TTM", "市现率2-TTM"),
                    ("QYBS", "EV/EBITDA-24A"),
                ],
                "stock_zh_scale_comparison_em" => &[
                    ("CORRE_SECURITY_CODE", "代码"),
                    ("CORRE_SECURITY_NAME", "简称"),
                    ("TOTAL_CAP", "总市值"),
                    ("TOTAL_CAP_RANK", "总市值排名"),
                    ("FREECAP", "流通市值"),
                    ("FREECAP_RANK", "流通市值排名"),
                    ("TOTAL_OPERATEINCOME", "营业收入"),
                    ("TOTAL_OPERATEINCOME_RANK", "营业收入排名"),
                    ("NETPROFIT", "净利润"),
                    ("NETPROFIT_RANK", "净利润排名"),
                ],
                "stock_hk_growth_comparison_em" => &[
                    ("CORRE_SECURITY_CODE", "代码"),
                    ("CORRE_SECURITY_NAME", "简称"),
                    ("EPS_YOY", "基本每股收益同比增长率"),
                    ("EPS_YOY_RANK", "基本每股收益同比增长率排名"),
                    ("OPERATE_INCOME_YOY", "营业收入同比增长率"),
                    ("OPINCOME_YOY_RANK", "营业收入同比增长率排名"),
                    ("OPERATE_PROFIT_YOY", "营业利润率同比增长率"),
                    ("OPROFIT_YOY_RANK", "营业利润率同比增长率排名"),
                    ("TOTAL_ASSET_YOY", "基本每股收总资产同比增长率益同比增长率"),
                    ("TOASSET_YOY_RANK", "总资产同比增长率排名"),
                ],
                "stock_hk_valuation_comparison_em" => &[
                    ("CORRE_SECURITY_CODE", "代码"),
                    ("CORRE_SECURITY_NAME", "简称"),
                    ("PE_TTM", "市盈率-TTM"),
                    ("PE_TTM_RANK", "市盈率-TTM排名"),
                    ("PE_LYR", "市盈率-LYR"),
                    ("PE_LYR_RANK", "市盈率-LYR排名"),
                    ("PB_MQR", "市净率-MRQ"),
                    ("PB_MQR_RANK", "市净率-MRQ排名"),
                    ("PB_LYR", "市净率-LYR"),
                    ("PB_LYR_RANK", "市净率-LYR排名"),
                    ("PS_TTM", "市销率-TTM"),
                    ("PS_TTM_RANK", "市销率-TTM排名"),
                    ("PS_LYR", "市销率-LYR"),
                    ("PS_LYR_RANK", "市销率-LYR排名"),
                    ("PCE_TTM", "市现率-TTM"),
                    ("PCE_TTM_RANK", "市现率-TTM排名"),
                    ("PCE_LYR", "市现率-LYR"),
                    ("PCE_LYR_RANK", "市现率-LYR排名"),
                ],
                _ => &[
                    ("CORRE_SECURITY_CODE", "代码"),
                    ("CORRE_SECURITY_NAME", "简称"),
                    ("HKSDQMV", "总市值"),
                    ("HKSDQMV_RANK", "总市值排名"),
                    ("HKTOTAL_MARKET_CAP", "流通市值"),
                    ("HKTOTAL_CAP_RANK", "流通市值排名"),
                    ("OPERATE_INCOME", "营业总收入"),
                    ("OPERATE_INCOME_RANK", "营业总收入排名"),
                    ("GROSS_PROFIT", "净利润"),
                    ("GROSS_PROFIT_RANK", "净利润排名"),
                ],
            };
            let rows = data
                .pointer("/result/data")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let result = rows
                .iter()
                .map(|item| {
                    let mut row = Map::new();
                    for (field, label) in labels {
                        if let Some(value) = item.get(*field) {
                            row.insert((*label).to_string(), value.clone());
                        }
                    }
                    Value::Object(row)
                })
                .collect();
            Ok(Some(Value::Array(result)))
        }
        "stock_individual_info_em" => {
            let symbol = param(params, "symbol", "603777");
            let data = get_json(
                "https://push2.eastmoney.com/api/qt/stock/get",
                &[
                    ("secid", secid(symbol, "a")),
                    (
                        "fields",
                        "f57,f58,f84,f85,f127,f116,f117,f189,f190,f43,f44,f45,f46,f47,f48,f60,f170"
                            .into(),
                    ),
                ],
            )
            .await?;
            let obj = data
                .pointer("/data")
                .and_then(Value::as_object)
                .ok_or("Eastmoney individual info has no data")?;
            let labels = [
                ("f57", "代码"),
                ("f58", "股票简称"),
                ("f84", "总股本"),
                ("f85", "流通股"),
                ("f127", "行业"),
                ("f116", "总市值"),
                ("f117", "流通市值"),
                ("f189", "上市时间"),
                ("f190", "退市时间"),
            ];
            Ok(Some(Value::Array(
                labels
                    .iter()
                    .filter_map(|(k, n)| obj.get(*k).map(|v| json!({"item":n,"value":number(v)})))
                    .collect(),
            )))
        }
        "stock_individual_basic_info_xq"
        | "stock_individual_basic_info_us_xq"
        | "stock_individual_basic_info_hk_xq" => {
            let url = match function {
                "stock_individual_basic_info_us_xq" => {
                    "https://stock.xueqiu.com/v5/stock/f10/us/company.json"
                }
                "stock_individual_basic_info_hk_xq" => {
                    "https://stock.xueqiu.com/v5/stock/f10/hk/company.json"
                }
                _ => "https://stock.xueqiu.com/v5/stock/f10/cn/company.json",
            };
            let symbol = param(
                params,
                "symbol",
                if function.ends_with("_us_xq") {
                    "NVDA"
                } else if function.ends_with("_hk_xq") {
                    "02097"
                } else {
                    "SH601127"
                },
            );
            let token = param(params, "token", "");
            let mut request = reqwest::Client::new().get(url).query(&[("symbol", symbol)]);
            if !token.is_empty() {
                request = request.header(reqwest::header::COOKIE, format!("xq_a_token={token};"));
            }
            let response = request.send().await.map_err(|e| e.to_string())?;
            let status = response.status();
            let data: Value = response
                .json()
                .await
                .map_err(|e| format!("invalid Xueqiu response: {e}"))?;
            if !status.is_success() || data.get("data").is_none() {
                return Err(format!(
                    "Xueqiu company API rejected request: {}",
                    data.get("error_description")
                        .and_then(Value::as_str)
                        .unwrap_or("valid xq_a_token may be required")
                ));
            }
            let values = data
                .get("data")
                .and_then(Value::as_object)
                .ok_or("Xueqiu company data is not an object")?;
            Ok(Some(Value::Array(
                values
                    .iter()
                    .map(|(k, v)| json!({"item":k,"value":v}))
                    .collect(),
            )))
        }
        "stock_individual_spot_xq" => {
            let symbol = param(params, "symbol", "SH600000");
            let token = param(params, "token", "");
            let mut request = reqwest::Client::new()
                .get("https://stock.xueqiu.com/v5/stock/quote.json")
                .query(&[("symbol", symbol), ("extend", "detail")]);
            if !token.is_empty() {
                request = request.header(reqwest::header::COOKIE, format!("xq_a_token={token};"));
            }
            let data: Value = request
                .send()
                .await
                .map_err(|e| e.to_string())?
                .json()
                .await
                .map_err(|e| e.to_string())?;
            let obj = data
                .pointer("/data/quote")
                .and_then(Value::as_object)
                .ok_or("Xueqiu quote response is missing data.quote")?;
            Ok(Some(Value::Array(
                obj.iter()
                    .map(|(k, v)| json!({"item":k,"value":v}))
                    .collect(),
            )))
        }
        "stock_zh_a_hist_sina"
        | "stock_zh_a_cdr_hist_sina"
        | "stock_zh_b_hist_sina"
        | "stock_zh_kcb_hist_sina"
        | "stock_hk_hist_sina"
        | "stock_us_hist_sina" => {
            let symbol = param(
                params,
                "symbol",
                match function {
                    "stock_zh_b_hist_sina" => "sh900901",
                    "stock_zh_kcb_hist_sina" => "sh688399",
                    "stock_hk_hist_sina" => "00981",
                    "stock_us_hist_sina" => "FB",
                    "stock_zh_a_cdr_hist_sina" => "sh689009",
                    _ => "sh603843",
                },
            );
            let period = param(params, "period", "daily");
            let scale = match period {
                "daily" => "240",
                "weekly" => "1200",
                "monthly" => "7200",
                v => v,
            };
            let url = format!(
                "https://quotes.sina.cn/cn/api/jsonp_v2.php/=/CN_MarketDataService.getKLineData"
            );
            let text = get_text(
                &url,
                &[
                    ("symbol", symbol.into()),
                    ("scale", scale.into()),
                    ("ma", "no".into()),
                    ("datalen", "10000".into()),
                ],
            )
            .await?;
            Ok(Some(parse_sina_kline(&text)?))
        }
        "stock_zh_a_hist_min_sina" | "stock_zh_b_hist_min_sina" => {
            let symbol = param(
                params,
                "symbol",
                if function == "stock_zh_b_hist_min_sina" {
                    "sh900901"
                } else {
                    "sh600519"
                },
            );
            let period = param(params, "period", "1");
            let url = format!(
                "https://quotes.sina.cn/cn/api/jsonp_v2.php/=/CN_MarketDataService.getKLineData"
            );
            let text = get_text(
                &url,
                &[
                    ("symbol", symbol.into()),
                    ("scale", period.into()),
                    ("ma", "no".into()),
                    ("datalen", "1000".into()),
                ],
            )
            .await?;
            Ok(Some(parse_sina_kline(&text)?))
        }
        "stock_us_name_sina" | "stock_us_spot_sina" => {
            let mut rows = sina_us_list().await?;
            if function == "stock_us_name_sina" {
                rows = rows
                    .into_iter()
                    .map(|item| {
                        json!({
                            "name": item.get("name").cloned().unwrap_or(Value::Null),
                            "cname": item.get("cname").cloned().unwrap_or(Value::Null),
                            "symbol": item.get("symbol").cloned().unwrap_or(Value::Null),
                        })
                    })
                    .collect();
            }
            Ok(Some(Value::Array(rows)))
        }
        "stock_zh_a_spot_sina"
        | "stock_zh_b_spot_sina"
        | "stock_zh_kcb_spot_sina"
        | "stock_hk_spot_sina" => {
            let hk = function == "stock_hk_spot_sina";
            let endpoint = if hk {
                "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHKStockData"
            } else {
                "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData"
            };
            let node = match function {
                "stock_zh_b_spot_sina" => "hs_b",
                "stock_zh_kcb_spot_sina" => "kcb",
                _ => "hs_a",
            };
            let mut rows = Vec::new();
            for page in 1..=if hk { 10 } else { 200 } {
                let mut query = vec![
                    ("page", page.to_string()),
                    ("num", if hk { "3000" } else { "80" }.into()),
                    ("sort", "symbol".into()),
                    ("asc", "1".into()),
                ];
                if !hk {
                    query.push(("node", node.into()));
                } else {
                    query.push(("node", "qbgg_hk".into()));
                    query.push(("_s_r_a", "page".into()));
                }
                let text = get_text(endpoint, &query).await?;
                let data: Value = serde_json::from_str(strip_jsonp(&text))
                    .map_err(|e| format!("invalid Sina spot page {page}: {e}"))?;
                let items = data
                    .as_array()
                    .ok_or("Sina spot response is not an array")?;
                if items.is_empty() {
                    break;
                }
                rows.extend(items.iter().cloned());
            }
            Ok(Some(Value::Array(rows)))
        }
        "stock_intraday_em" => {
            let symbol = param(params, "symbol", "000001");
            let data = get_json(
                "https://push2his.eastmoney.com/api/qt/stock/trends2/get",
                &[
                    ("secid", secid(symbol, "a")),
                    ("ndays", "1".into()),
                    ("fields1", "f1,f2,f3,f4,f5,f6".into()),
                    ("fields2", "f51,f52,f53,f54,f55,f56,f57".into()),
                ],
            )
            .await?;
            let lines = data
                .pointer("/data/trends")
                .and_then(Value::as_array)
                .ok_or("Eastmoney intraday response is missing trends")?;
            Ok(Some(Value::Array(
                lines
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|l| {
                        rows_from_values(
                            &[json!(l.split(',').collect::<Vec<_>>())],
                            &["时间", "开盘", "收盘", "最高", "最低", "成交量", "成交额"],
                        )
                        .into_iter()
                        .next()
                        .unwrap_or(Value::Null)
                    })
                    .collect(),
            )))
        }
        "stock_intraday_sina" => {
            let symbol = param(params, "symbol", "sz000001");
            let date = param(params, "date", "20240321");
            let day = if date.len() >= 8 {
                format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..8])
            } else {
                return Err("date must have format YYYYMMDD".into());
            };
            let shared = [
                ("symbol", symbol.to_string()),
                ("num", "60".into()),
                ("page", "1".into()),
                ("sort", "ticktime".into()),
                ("asc", "0".into()),
                ("volume", "0".into()),
                ("amount", "0".into()),
                ("type", "0".into()),
                ("day", day),
            ];
            let count = get_text(
                "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/CN_Bill.GetBillListCount",
                &shared,
            ).await?;
            let count: usize = serde_json::from_str(strip_jsonp(&count))
                .map_err(|e| format!("invalid Sina intraday count: {e}"))?;
            let pages = (count + 59) / 60;
            let mut rows = Vec::new();
            for page in 1..=pages {
                let mut query = shared.to_vec();
                if let Some((_, value)) = query.iter_mut().find(|(key, _)| *key == "page") {
                    *value = page.to_string();
                }
                let text = get_text(
                    "https://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/CN_Bill.GetBillList",
                    &query,
                ).await?;
                let data: Value = serde_json::from_str(strip_jsonp(&text))
                    .map_err(|e| format!("invalid Sina intraday page: {e}"))?;
                if let Some(items) = data.as_array() {
                    rows.extend(items.iter().cloned());
                }
            }
            rows.sort_by(|a, b| {
                let a_tick = a
                    .get("ticktime")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let b_tick = b
                    .get("ticktime")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                a_tick.cmp(b_tick)
            });
            Ok(Some(Value::Array(rows)))
        }
        "stock_zh_a_tick_tx" => {
            let symbol = param(params, "symbol", "sz000001");
            let mut rows = Vec::new();
            for page in 0..1000 {
                let text = get_text(
                    "http://stock.gtimg.cn/data/index.php",
                    &[
                        ("appn", "detail".into()),
                        ("action", "data".into()),
                        ("c", symbol.into()),
                        ("p", page.to_string()),
                    ],
                )
                .await?;
                let Some(start) = text.find('[') else {
                    return Err(format!(
                        "invalid Tencent tick response on page {}",
                        page + 1
                    ));
                };
                let Some(end) = text.rfind(']') else {
                    return Err(format!(
                        "invalid Tencent tick response on page {}",
                        page + 1
                    ));
                };
                let payload: Value = serde_json::from_str(&text[start..=end])
                    .map_err(|e| format!("invalid Tencent tick payload: {e}"))?;
                let record = payload.get(1).and_then(Value::as_str).unwrap_or("");
                if record.is_empty() {
                    break;
                }
                for item in record.split('|').skip(1) {
                    let parts: Vec<&str> = item.split('/').collect();
                    if parts.len() >= 6 {
                        let nature = match parts[5] {
                            "B" => "买盘",
                            "S" => "卖盘",
                            "M" => "中性盘",
                            other => other,
                        };
                        rows.push(json!({
                            "成交时间":parts[0], "成交价格":parts[1].parse::<f64>().ok(),
                            "价格变动":parts[2].parse::<f64>().ok(), "成交量":parts[3].parse::<i64>().ok(),
                            "成交金额":parts[4].parse::<i64>().ok(), "性质":nature
                        }));
                    }
                }
                if record.split('|').count() <= 1 {
                    break;
                }
            }
            Ok(Some(Value::Array(rows)))
        }
        "stock_zh_a_spot_tx" => {
            let mut rows = Vec::new();
            for offset in (0..100000).step_by(200) {
                let data = get_json(
                    "https://proxy.finance.qq.com/cgi/cgi-bin/rank/hs/getBoardRankList",
                    &[
                        ("_appver", "11.17.0".into()),
                        ("board_code", "aStock".into()),
                        ("sort_type", "price".into()),
                        ("direct", "down".into()),
                        ("offset", offset.to_string()),
                        ("count", "200".into()),
                    ],
                )
                .await?;
                let items = data
                    .pointer("/data/rank_list")
                    .and_then(Value::as_array)
                    .ok_or("Tencent stock list is missing rank_list")?;
                if items.is_empty() {
                    break;
                }
                rows.extend(items.iter().cloned());
                let total = data
                    .pointer("/data/total")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                if rows.len() as u64 >= total {
                    break;
                }
            }
            Ok(Some(Value::Array(rows)))
        }
        "stock_zh_ah_spot_tx" | "stock_zh_ah_name_tx" => {
            let mut rows = Vec::new();
            for page in 0..500 {
                let text = get_text(
                    "http://stock.gtimg.cn/data/hk_rank.php",
                    &[
                        ("board", "A_H".into()),
                        ("metric", "price".into()),
                        ("pageSize", "20".into()),
                        ("reqPage", page.to_string()),
                        ("order", "decs".into()),
                        ("var_name", "list_data".into()),
                    ],
                )
                .await?;
                let start = text
                    .find('{')
                    .ok_or("Tencent AH response is missing JSON")?;
                let end = text
                    .rfind('}')
                    .ok_or("Tencent AH response is missing JSON")?;
                let data: Value = serde_json::from_str(&text[start..=end])
                    .map_err(|e| format!("invalid Tencent AH JSON: {e}"))?;
                let items = data
                    .pointer("/data/page_data")
                    .and_then(Value::as_array)
                    .ok_or("Tencent AH response is missing page_data")?;
                if items.is_empty() {
                    break;
                }
                for item in items {
                    let values = item.as_str().unwrap_or("").split('~').collect::<Vec<_>>();
                    if function == "stock_zh_ah_name_tx" {
                        rows.push(json!({"代码":values.first().unwrap_or(&""),"名称":values.get(1).unwrap_or(&"")}));
                    } else {
                        let columns = [
                            "代码",
                            "名称",
                            "最新价",
                            "涨跌幅",
                            "涨跌额",
                            "买入",
                            "卖出",
                            "成交量",
                            "成交额",
                            "今开",
                            "昨收",
                            "最高",
                            "最低",
                        ];
                        let mut row = Map::new();
                        for (i, column) in columns.iter().enumerate() {
                            if let Some(value) = values.get(i) {
                                row.insert((*column).into(), json!(value));
                            }
                        }
                        rows.push(Value::Object(row));
                    }
                }
                let page_count = data
                    .pointer("/data/page_count")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                if (page + 1) as u64 >= page_count {
                    break;
                }
            }
            Ok(Some(Value::Array(rows)))
        }
        "stock_zh_a_hist_tx" | "stock_zh_ah_daily_tx" => {
            let is_hk = function == "stock_zh_ah_daily_tx";
            let symbol = param(params, "symbol", if is_hk { "02318" } else { "sz000001" });
            let (start, end) = if is_hk {
                (
                    param(params, "start_year", "2000"),
                    param(params, "end_year", "2019"),
                )
            } else {
                (
                    param(params, "start_date", "19000101"),
                    param(params, "end_date", "20500101"),
                )
            };
            let adjust = param(params, "adjust", "");
            let code = if is_hk {
                format!("hk{symbol}")
            } else {
                symbol.to_string()
            };
            let period = if is_hk { "day" } else { "day" };
            let param_value = if is_hk {
                format!("{code},{period},{start}-01-01,{end}-12-31,640,{}", adjust)
            } else {
                format!("{code},{period},{start},{end},640,{}", adjust)
            };
            let url = if is_hk && !adjust.is_empty() {
                "https://web.ifzq.gtimg.cn/appstock/app/hkfqkline/get"
            } else {
                "http://web.ifzq.gtimg.cn/appstock/app/kline/kline"
            };
            let text = get_text(
                url,
                &[
                    ("_var", format!("kline_{period}{adjust}")),
                    ("param", param_value),
                    ("r", "0.1".into()),
                ],
            )
            .await?;
            let start_json = text
                .find('{')
                .ok_or("Tencent kline response is missing JSON")?;
            let end_json = text
                .rfind('}')
                .ok_or("Tencent kline response is missing JSON")?;
            let data: Value = serde_json::from_str(&text[start_json..=end_json])
                .map_err(|e| format!("invalid Tencent kline JSON: {e}"))?;
            let key = if is_hk {
                format!("hk{symbol}")
            } else {
                symbol.to_string()
            };
            let node = data
                .pointer(&format!("/data/{key}"))
                .ok_or("Tencent kline response does not contain requested symbol")?;
            let rows = node
                .get(if adjust.is_empty() {
                    "day"
                } else if adjust == "qfq" {
                    "qfqday"
                } else {
                    "hfqday"
                })
                .and_then(Value::as_array)
                .ok_or("Tencent kline response is missing day data")?;
            let cols = ["日期", "开盘", "收盘", "最高", "最低", "成交量"];
            Ok(Some(Value::Array(
                rows.iter()
                    .map(|r| {
                        rows_from_values(&[r.clone()], &cols)
                            .into_iter()
                            .next()
                            .unwrap_or(Value::Null)
                    })
                    .collect(),
            )))
        }
        "stock_hk_security_profile_em"
        | "stock_hk_company_profile_em"
        | "stock_hk_financial_indicator_em"
        | "stock_hk_dividend_payout_em" => {
            let symbol = param(params, "symbol", "03900");
            let (report, columns, filter, labels): (&str, &str, String, Vec<(&str, &str)>) =
                match function {
                    "stock_hk_security_profile_em" => (
                        "RPT_HKF10_INFO_SECURITYINFO",
                        "SECUCODE,SECURITY_CODE,SECURITY_NAME_ABBR,SECURITY_TYPE,LISTING_DATE,ISIN_CODE,BOARD,TRADE_UNIT,TRADE_MARKET,GANGGUTONGBIAODISHEN,GANGGUTONGBIAODIHU,PAR_VALUE,ISSUE_PRICE,ISSUE_NUM,YEAR_SETTLE_DAY",
                        format!("(SECUCODE=\"{symbol}.HK\")"),
                        vec![
                            ("SECUCODE", "证券代码"), ("SECURITY_NAME_ABBR", "证券简称"),
                            ("LISTING_DATE", "上市日期"), ("SECURITY_TYPE", "证券类型"),
                            ("ISSUE_PRICE", "发行价"), ("ISSUE_NUM", "发行量(股)"),
                            ("TRADE_UNIT", "每手股数"), ("PAR_VALUE", "每股面值"),
                            ("TRADE_MARKET", "交易所"), ("BOARD", "板块"),
                            ("YEAR_SETTLE_DAY", "年结日"), ("ISIN_CODE", "ISIN（国际证券识别编码）"),
                            ("GANGGUTONGBIAODIHU", "是否沪港通标的"),
                            ("GANGGUTONGBIAODISHEN", "是否深港通标的"),
                        ],
                    ),
                    "stock_hk_company_profile_em" => (
                        "RPT_HKF10_INFO_ORGPROFILE",
                        "SECUCODE,SECURITY_CODE,ORG_NAME,ORG_EN_ABBR,BELONG_INDUSTRY,FOUND_DATE,CHAIRMAN,SECRETARY,ACCOUNT_FIRM,REG_ADDRESS,ADDRESS,YEAR_SETTLE_DAY,EMP_NUM,ORG_TEL,ORG_FAX,ORG_EMAIL,ORG_WEB,ORG_PROFILE,REG_PLACE",
                        format!("(SECUCODE=\"{symbol}.HK\")"),
                        vec![
                            ("ORG_NAME", "公司名称"), ("ORG_EN_ABBR", "英文名称"),
                            ("REG_PLACE", "注册地"), ("REG_ADDRESS", "注册地址"),
                            ("FOUND_DATE", "公司成立日期"), ("BELONG_INDUSTRY", "所属行业"),
                            ("CHAIRMAN", "董事长"), ("SECRETARY", "公司秘书"),
                            ("EMP_NUM", "员工人数"), ("ADDRESS", "办公地址"),
                            ("ORG_WEB", "公司网址"), ("ORG_EMAIL", "E-MAIL"),
                            ("YEAR_SETTLE_DAY", "年结日"), ("ORG_TEL", "联系电话"),
                            ("ACCOUNT_FIRM", "核数师"), ("ORG_FAX", "传真"),
                            ("ORG_PROFILE", "公司介绍"),
                        ],
                    ),
                    "stock_hk_financial_indicator_em" => (
                        "RPT_CUSTOM_HKF10_FN_MAININDICATORMAX",
                        "ORG_CODE,SECUCODE,SECURITY_CODE,SECURITY_NAME_ABBR,SECURITY_INNER_CODE,REPORT_DATE,BASIC_EPS,PER_NETCASH_OPERATE,BPS,BPS_NEDILUTED,COMMON_ACS,PER_SHARES,ISSUED_COMMON_SHARES,HK_COMMON_SHARES,TOTAL_MARKET_CAP,HKSK_MARKET_CAP,OPERATE_INCOME,OPERATE_INCOME_SQ,OPERATE_INCOME_QOQ,OPERATE_INCOME_QOQ_SQ,HOLDER_PROFIT,HOLDER_PROFIT_SQ,HOLDER_PROFIT_QOQ,HOLDER_PROFIT_QOQ_SQ,PE_TTM,PE_TTM_SQ,PB_TTM,PB_TTM_SQ,NET_PROFIT_RATIO,NET_PROFIT_RATIO_SQ,ROE_AVG,ROE_AVG_SQ,ROA,ROA_SQ,DIVIDEND_TTM,DIVIDEND_LFY,DIVI_RATIO,DIVIDEND_RATE,IS_CNY_CODE",
                        format!("(SECUCODE=\"{symbol}.HK\")"),
                        vec![
                            ("BASIC_EPS", "基本每股收益(元)"), ("BPS", "每股净资产(元)"),
                            ("COMMON_ACS", "法定股本(股)"), ("PER_SHARES", "每手股"),
                            ("DIVIDEND_TTM", "每股股息TTM(港元)"), ("DIVI_RATIO", "派息比率(%)"),
                            ("ISSUED_COMMON_SHARES", "已发行股本(股)"), ("HK_COMMON_SHARES", "已发行股本-H股(股)"),
                            ("PER_NETCASH_OPERATE", "每股经营现金流(元)"), ("DIVIDEND_RATE", "股息率TTM(%)"),
                            ("TOTAL_MARKET_CAP", "总市值(港元)"), ("HKSK_MARKET_CAP", "港股市值(港元)"),
                            ("OPERATE_INCOME", "营业总收入"), ("OPERATE_INCOME_QOQ", "营业总收入滚动环比增长(%)"),
                            ("NET_PROFIT_RATIO", "销售净利率(%)"), ("HOLDER_PROFIT", "净利润"),
                            ("HOLDER_PROFIT_QOQ", "净利润滚动环比增长(%)"), ("ROE_AVG", "股东权益回报率(%)"),
                            ("PE_TTM", "市盈率"), ("PB_TTM", "市净率"), ("ROA", "总资产回报率(%)"),
                        ],
                    ),
                    _ => (
                        "RPT_HKF10_MAIN_DIVBASIC",
                        "SECURITY_CODE,UPDATE_DATE,REPORT_TYPE,EX_DIVIDEND_DATE,DIVIDEND_DATE,TRANSFER_END_DATE,YEAR,PLAN_EXPLAIN,IS_BFP",
                        format!("(SECURITY_CODE=\"{symbol}\")(IS_BFP=\"0\")"),
                        vec![
                            ("UPDATE_DATE", "最新公告日期"), ("YEAR", "财政年度"),
                            ("PLAN_EXPLAIN", "分红方案"), ("REPORT_TYPE", "分配类型"),
                            ("EX_DIVIDEND_DATE", "除净日"), ("TRANSFER_END_DATE", "截至过户日"),
                            ("DIVIDEND_DATE", "发放日"),
                        ],
                    ),
            };
            let data = get_json(
                "https://datacenter.eastmoney.com/securities/api/data/v1/get",
                &[
                    ("reportName", report.into()),
                    ("columns", columns.into()),
                    ("quoteColumns", "".into()),
                    ("filter", filter),
                    ("pageNumber", "1".into()),
                    ("pageSize", "200".into()),
                    ("sortTypes", "-1".into()),
                    ("sortColumns", "REPORT_DATE".into()),
                    ("source", "F10".into()),
                    ("client", "PC".into()),
                ],
            )
            .await?;
            let rows = data
                .pointer("/result/data")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let rows = rows
                .iter()
                .map(|item| {
                    let mut row = Map::new();
                    for (field, label) in &labels {
                        if let Some(value) = item.get(*field) {
                            row.insert((*label).to_string(), value.clone());
                        }
                    }
                    Value::Object(row)
                })
                .collect();
            Ok(Some(Value::Array(rows)))
        }
        "stock_zh_kcb_report_em" => {
            let start = param(params, "start_page", "1");
            let end = param(params, "end_page", "100");
            let data = get_json(
                "https://np-anotice-stock.eastmoney.com/api/security/ann",
                &[
                    ("sr", "-1".into()),
                    (
                        "page_size",
                        (end.parse::<usize>()
                            .unwrap_or(100)
                            .saturating_sub(start.parse::<usize>().unwrap_or(1))
                            + 1)
                        .to_string(),
                    ),
                    ("page_index", start.into()),
                    ("ann_type", "".into()),
                    ("client_source", "web".into()),
                    ("stock_list", "".into()),
                ],
            )
            .await?;
            let list = data
                .pointer("/data/list")
                .and_then(Value::as_array)
                .ok_or("Eastmoney announcement response is missing list")?;
            Ok(Some(Value::Array(list.iter().map(|item|json!({
                "代码":item.pointer("/codes/0/stock_code").cloned().unwrap_or(Value::Null),
                "名称":item.pointer("/codes/0/short_name").cloned().unwrap_or(Value::Null),
                "公告标题":item.get("title").cloned().unwrap_or(Value::Null),
                "公告日期":item.get("notice_date").cloned().unwrap_or(Value::Null),
                "公告代码":item.get("art_code").cloned().unwrap_or(Value::Null)
            })).collect())))
        }
        "stock_us_famous_spot_em" => {
            let symbol = param(params, "symbol", "科技类");
            let fs = match symbol {
                "科技类" => "b:MK0216",
                "金融类" => "b:MK0217",
                "医药食品类" => "b:MK0218",
                "媒体类" => "b:MK0220",
                "汽车能源类" => "b:MK0219",
                "制造零售类" => "b:MK0221",
                _ => "b:MK0216",
            };
            eastmoney_list(fs, 500).await.map(Some)
        }
        "stock_summary_szse" | "stock_area_summary_szse" | "stock_sector_summary_szse" => {
            let date = param(
                params,
                "date",
                if function == "stock_area_summary_szse" {
                    "202610"
                } else {
                    "20240830"
                },
            );
            let url = "https://www.szse.cn/api/report/ShowReport";
            let report = if function == "stock_summary_szse" {
                "RPTA_WEB_SUMMARIES"
            } else {
                "RPTA_WEB_AREA_SUMMARY"
            };
            let data = get_json(
                url,
                &[
                    ("SHOWTYPE", "JSON".into()),
                    ("CATALOGID", report.into()),
                    ("txtDate", date.into()),
                    ("tab1PAGENO", "1".into()),
                    ("tab1PAGECOUNT", "100".into()),
                ],
            )
            .await?;
            Ok(Some(Value::Array(
                data.get("data")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
            )))
        }
        "stock_deal_daily_sse" | "stock_summary_sse" => {
            let url = "https://query.sse.com.cn/commonQuery.do";
            let params = if function == "stock_deal_daily_sse" {
                vec![
                    ("sqlId", "COMMON_SSE_SJ_GPSJ_CJGK_MRGK_C".into()),
                    ("日期", param(params, "date", "20241216").into()),
                ]
            } else {
                vec![
                    ("sqlId", "COMMON_SSE_SJ_GPSJ_GGZQXX".into()),
                    ("jsonCallBack", "".into()),
                ]
            };
            let data = get_json(url, &params).await?;
            Ok(Some(Value::Array(
                data.get("result")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
            )))
        }
        _ => Ok(None),
    }
}

pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    dispatch_inner(function, params).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_delimited_history_rows_to_named_columns() {
        let rows = rows_from_values(
            &[json!(["2024-01-01", "10", "11"])],
            &["日期", "开盘", "收盘"],
        );
        assert_eq!(rows[0]["日期"], "2024-01-01");
        assert_eq!(rows[0]["收盘"], "11");
    }

    #[test]
    fn parses_sina_jsonp_kline() {
        let result =
            parse_sina_kline("var x=([{\"day\":\"2024-01-02\",\"close\":\"12.5\"}]);").unwrap();
        assert_eq!(result[0]["day"], "2024-01-02");
        assert_eq!(result[0]["close"], 12.5);
    }
}
