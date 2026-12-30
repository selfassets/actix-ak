use super::StockParams;
use chrono::Datelike;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

const EASTMONEY_LIST_FIELDS: &str = "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f12,f13,f14,f15,f16,f17,f18,f20,f21,f23,f24,f25,f26,f22,f33,f11,f62,f128,f136,f115,f152,f124,f107,f104,f105,f140,f141,f207,f208,f209,f222";
const EASTMONEY_CONCEPT_FIELDS: &str = "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f12,f13,f14,f15,f16,f17,f18,f20,f21,f23,f24,f25,f22,f33,f11,f62,f128,f136,f107,f104,f105,f140,f141";
const EASTMONEY_MEMBER_FIELDS: &str = "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f12,f13,f14,f15,f16,f17,f18,f20,f21,f23,f24,f25,f22,f11,f62,f128,f136,f115,f152,f45";
const HOT_APP_ID: &str = "appId01";
const HOT_GLOBAL_ID: &str = "786e4c21-70dc-435a-93bb-38";

type Row = Map<String, Value>;

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36",
        )
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {e}"))
}

async fn get_json(url: &str, params: &[(&str, &str)]) -> Result<Value, String> {
    let response = client()?
        .get(url)
        .query(params)
        .send()
        .await
        .map_err(|e| format!("请求 {url} 失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("请求 {url} 返回错误状态: {e}"))?;
    response
        .json()
        .await
        .map_err(|e| format!("解析 {url} 的 JSON 失败: {e}"))
}

async fn post_json(url: &str, payload: &Value) -> Result<Value, String> {
    let response = client()?
        .post(url)
        .json(payload)
        .send()
        .await
        .map_err(|e| format!("请求 {url} 失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("请求 {url} 返回错误状态: {e}"))?;
    response
        .json()
        .await
        .map_err(|e| format!("解析 {url} 的 JSON 失败: {e}"))
}

async fn get_text(url: &str, params: &[(&str, &str)]) -> Result<String, String> {
    let response = client()?
        .get(url)
        .query(params)
        .send()
        .await
        .map_err(|e| format!("请求 {url} 失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("请求 {url} 返回错误状态: {e}"))?;
    response
        .text()
        .await
        .map_err(|e| format!("读取 {url} 响应失败: {e}"))
}

fn param<'a>(params: &'a StockParams, name: &str, default: &'a str) -> &'a str {
    params.get(name).map(String::as_str).unwrap_or(default)
}

fn arr(value: &Value) -> Result<Vec<Value>, String> {
    value
        .as_array()
        .cloned()
        .ok_or_else(|| "上游响应缺少预期的数组数据".to_string())
}

fn object_rows(value: &Value) -> Result<Vec<Value>, String> {
    arr(value)?
        .into_iter()
        .map(|v| {
            if v.is_object() {
                Ok(v)
            } else {
                Err("上游行数据不是 JSON 对象".to_string())
            }
        })
        .collect()
}

fn mapped_row(source: &Value, mapping: &[(&str, &str)]) -> Value {
    let mut row = Row::new();
    for (from, to) in mapping {
        row.insert(
            (*to).to_string(),
            number(source.get(*from).unwrap_or(&Value::Null)),
        );
    }
    Value::Object(row)
}

fn number(value: &Value) -> Value {
    match value {
        Value::String(s) => s
            .replace(',', "")
            .parse::<f64>()
            .map(|n| json!(n))
            .unwrap_or_else(|_| value.clone()),
        _ => value.clone(),
    }
}

fn map_rows(rows: &[Value], mapping: &[(&str, &str)]) -> Vec<Value> {
    rows.iter().map(|r| mapped_row(r, mapping)).collect()
}

fn em_code_from_name(rows: &[Value], symbol: &str) -> Result<String, String> {
    if symbol.starts_with("BK") {
        return Ok(symbol.to_string());
    }
    rows.iter()
        .find(|row| row["板块名称"].as_str() == Some(symbol))
        .and_then(|row| row["板块代码"].as_str())
        .map(str::to_string)
        .ok_or_else(|| format!("未找到板块: {symbol}"))
}

async fn eastmoney_board_names(concept: bool) -> Result<Vec<Value>, String> {
    let endpoint = "https://17.push2.eastmoney.com/api/qt/clist/get";
    let fs = if concept {
        "m:90 t:3 f:!50"
    } else {
        "m:90 t:2 f:!50"
    };
    let fields = if concept {
        EASTMONEY_CONCEPT_FIELDS
    } else {
        EASTMONEY_LIST_FIELDS
    };
    let data = get_json(
        endpoint,
        &[
            ("pn", "1"),
            ("pz", "100"),
            ("po", "1"),
            ("np", "1"),
            ("ut", "bd1d9ddb04089700cf9c27f6f7426281"),
            ("fltt", "2"),
            ("invt", "2"),
            ("fid", "f3"),
            ("fs", fs),
            ("fields", fields),
        ],
    )
    .await?;
    let total = data["data"]["total"].as_u64().unwrap_or(0) as usize;
    let pages = total.div_ceil(100).max(1);
    let mut raw = Vec::new();
    for page in 1..=pages {
        let page_s = page.to_string();
        let value = get_json(
            endpoint,
            &[
                ("pn", &page_s),
                ("pz", "100"),
                ("po", "1"),
                ("np", "1"),
                ("ut", "bd1d9ddb04089700cf9c27f6f7426281"),
                ("fltt", "2"),
                ("invt", "2"),
                ("fid", "f3"),
                ("fs", fs),
                ("fields", fields),
            ],
        )
        .await?;
        if let Some(diff) = value["data"]["diff"].as_array() {
            raw.extend(diff.iter().cloned());
        } else {
            return Err("东方财富板块列表响应缺少 diff".into());
        }
    }
    Ok(raw
        .iter()
        .enumerate()
        .map(|(i, r)| {
            mapped_row(
                r,
                &[
                    ("f14", "板块名称"),
                    ("f12", "板块代码"),
                    ("f2", "最新价"),
                    ("f4", "涨跌额"),
                    ("f3", "涨跌幅"),
                    ("f20", "总市值"),
                    ("f8", "换手率"),
                    ("f104", "上涨家数"),
                    ("f105", "下跌家数"),
                    ("f128", "领涨股票"),
                    ("f136", "领涨股票-涨跌幅"),
                    ("f140", "领涨股票-代码"),
                ],
            )
            .as_object()
            .map(|m| {
                let mut row = m.clone();
                row.insert("排名".into(), json!(i + 1));
                Value::Object(row)
            })
            .unwrap_or(Value::Null)
        })
        .collect())
}

fn eastmoney_member_rows(rows: &[Value]) -> Vec<Value> {
    rows.iter()
        .enumerate()
        .map(|(i, r)| {
            let mut row = mapped_row(
                r,
                &[
                    ("f12", "代码"),
                    ("f14", "名称"),
                    ("f2", "最新价"),
                    ("f3", "涨跌幅"),
                    ("f4", "涨跌额"),
                    ("f5", "成交量"),
                    ("f6", "成交额"),
                    ("f7", "振幅"),
                    ("f15", "最高"),
                    ("f16", "最低"),
                    ("f17", "今开"),
                    ("f18", "昨收"),
                    ("f8", "换手率"),
                    ("f9", "市盈率-动态"),
                    ("f23", "市净率"),
                ],
            );
            row["序号"] = json!(i + 1);
            row
        })
        .collect()
}

async fn eastmoney_members(concept: bool, symbol: &str) -> Result<Vec<Value>, String> {
    let listing = eastmoney_board_names(concept).await?;
    let code = em_code_from_name(&listing, symbol)?;
    let fs = format!("b:{code} f:!50");
    let data = get_json(
        "https://29.push2.eastmoney.com/api/qt/clist/get",
        &[
            ("pn", "1"),
            ("pz", "100"),
            ("po", "1"),
            ("np", "1"),
            ("ut", "bd1d9ddb04089700cf9c27f6f7426281"),
            ("fltt", "2"),
            ("invt", "2"),
            ("fid", if concept { "f12" } else { "f3" }),
            ("fs", &fs),
            ("fields", EASTMONEY_MEMBER_FIELDS),
        ],
    )
    .await?;
    let total = data["data"]["total"].as_u64().unwrap_or(0) as usize;
    let pages = total.div_ceil(100).max(1);
    let mut output = Vec::new();
    for page in 1..=pages {
        let page_s = page.to_string();
        let value = get_json(
            "https://29.push2.eastmoney.com/api/qt/clist/get",
            &[
                ("pn", &page_s),
                ("pz", "100"),
                ("po", "1"),
                ("np", "1"),
                ("ut", "bd1d9ddb04089700cf9c27f6f7426281"),
                ("fltt", "2"),
                ("invt", "2"),
                ("fid", if concept { "f12" } else { "f3" }),
                ("fs", &fs),
                ("fields", EASTMONEY_MEMBER_FIELDS),
            ],
        )
        .await?;
        let rows = object_rows(&value["data"]["diff"])?;
        output.extend(eastmoney_member_rows(&rows));
    }
    Ok(output)
}

fn split_klines(value: &Value, intraday: bool) -> Result<Vec<Value>, String> {
    let lines = if intraday {
        value["data"]["trends"].as_array()
    } else {
        value["data"]["klines"].as_array()
    }
    .ok_or_else(|| "东方财富行情响应缺少 trends/klines".to_string())?;
    let mut output = Vec::new();
    for line in lines {
        let s = line
            .as_str()
            .ok_or_else(|| "行情记录不是字符串".to_string())?;
        let fields: Vec<&str> = s.split(',').collect();
        let names = if intraday {
            vec![
                "日期时间",
                "开盘",
                "收盘",
                "最高",
                "最低",
                "成交量",
                "成交额",
                "最新价",
            ]
        } else {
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
            ]
        };
        if fields.len() < names.len() {
            return Err(format!("行情数据字段数不足: {s}"));
        }
        let mut row = Row::new();
        for (name, value) in names.iter().zip(fields.iter()) {
            row.insert((*name).into(), number(&json!(value)));
        }
        output.push(Value::Object(row));
    }
    Ok(output)
}

async fn board_hist(
    concept: bool,
    symbol: &str,
    period: &str,
    start: &str,
    end: &str,
    adjust: &str,
    intraday: bool,
) -> Result<Vec<Value>, String> {
    let listing = eastmoney_board_names(concept).await?;
    let code = em_code_from_name(&listing, symbol)?;
    let (period_code, url, fields) = if intraday && period == "1" {
        (
            "1",
            "https://push2his.eastmoney.com/api/qt/stock/trends2/get",
            None,
        )
    } else {
        let period_code = match period {
            "daily" | "日k" => "101",
            "weekly" | "周k" => "102",
            "monthly" | "月k" => "103",
            "1" | "5" | "15" | "30" | "60" => period,
            _ => return Err(format!("不支持的行情周期: {period}")),
        };
        (
            period_code,
            if concept {
                "https://91.push2his.eastmoney.com/api/qt/stock/kline/get"
            } else {
                "http://7.push2his.eastmoney.com/api/qt/stock/kline/get"
            },
            Some("f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
        )
    };
    let secid = format!("90.{code}");
    let value = if intraday && period == "1" {
        get_json(
            url,
            &[
                ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8,f9,f10,f11,f12,f13"),
                ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58"),
                ("iscr", "0"),
                ("ndays", "1"),
                ("secid", &secid),
            ],
        )
        .await?
    } else {
        get_json(
            url,
            &[
                ("secid", &secid),
                ("fields1", "f1,f2,f3,f4,f5,f6"),
                (
                    "fields2",
                    fields.unwrap_or("f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
                ),
                ("klt", period_code),
                (
                    "fqt",
                    match adjust {
                        "qfq" => "1",
                        "hfq" => "2",
                        _ => "0",
                    },
                ),
                ("beg", if intraday { "0" } else { start }),
                ("end", if intraday { "20500101" } else { end }),
                ("smplmt", "10000"),
                ("lmt", "1000000"),
            ],
        )
        .await?
    };
    let mut rows = split_klines(&value, intraday && period == "1")?;
    if intraday && period != "1" {
        for row in &mut rows {
            if let Some(obj) = row.as_object_mut() {
                let date = obj.remove("日期").unwrap_or(Value::Null);
                obj.insert("日期时间".into(), date);
            }
        }
    }
    if !intraday {
        for row in &mut rows {
            if let Some(obj) = row.as_object_mut() {
                let date = obj.remove("日期").unwrap_or(Value::Null);
                let mut newrow = Row::new();
                for key in [
                    "日期",
                    "开盘",
                    "收盘",
                    "最高",
                    "最低",
                    "涨跌幅",
                    "涨跌额",
                    "成交量",
                    "成交额",
                    "振幅",
                    "换手率",
                ] {
                    let source = if key == "日期" { "日期" } else { key };
                    newrow.insert(
                        key.into(),
                        if key == "日期" {
                            date.clone()
                        } else {
                            obj.get(source).cloned().unwrap_or(Value::Null)
                        },
                    );
                }
                *obj = newrow;
            }
        }
    }
    Ok(rows)
}

async fn hot_payload(endpoint: &str, body: Value) -> Result<Value, String> {
    post_json(
        &format!("https://emappdata.eastmoney.com/stockrank/{endpoint}"),
        &body,
    )
    .await
}

fn hot_base(market: &str) -> Value {
    json!({"appId": HOT_APP_ID, "globalId": HOT_GLOBAL_ID, "marketType": market})
}

async fn hot_history(function: &str, symbol: &str) -> Result<Vec<Value>, String> {
    let mut payload = hot_base(if function.starts_with("stock_hk_") {
        "000003"
    } else {
        ""
    });
    let src = if function.starts_with("stock_hk_") {
        format!("HK|{symbol}")
    } else {
        symbol.to_string()
    };
    payload["srcSecurityCode"] = json!(src);
    match function {
        "stock_hot_rank_detail_em" => {
            payload["yearType"] = json!("5");
            let values = hot_payload("getHisList", payload.clone()).await?;
            let profiles = hot_payload("getHisProfileList", payload).await?;
            let ranks = arr(&values["data"])?;
            let fans = arr(&profiles["data"])?;
            if ranks.len() != fans.len() {
                return Err("人气榜历史数据与粉丝数据长度不匹配".into());
            }
            Ok(ranks.iter().zip(fans).map(|(rank, fan)| json!({
                "时间": rank.get("time").or_else(|| rank.get("date")).or_else(|| rank.as_array().and_then(|a| a.first())).cloned().unwrap_or(Value::Null),
                "排名": rank.get("rank").cloned().unwrap_or_else(|| rank.as_array().and_then(|a| a.get(1)).cloned().unwrap_or(Value::Null)),
                "证券代码": symbol,
                "新晋粉丝": percent_fraction(&fan["newUidRate"]),
                "铁杆粉丝": percent_fraction(&fan["oldUidRate"])
            })).collect())
        }
        "stock_hot_rank_detail_realtime_em" | "stock_hk_hot_rank_detail_realtime_em" => {
            let endpoint = if function.starts_with("stock_hk_") {
                "getCurrentHkUsList"
            } else {
                "getCurrentList"
            };
            let rows = arr(&hot_payload(endpoint, payload).await?["data"])?;
            Ok(rows.iter().map(|r| {
                let a = r.as_array();
                json!({"时间": r.get("time").or_else(||a.and_then(|v|v.first())).cloned().unwrap_or(Value::Null), "排名": r.get("rank").or_else(||a.and_then(|v|v.get(1))).cloned().unwrap_or(Value::Null)})
            }).collect())
        }
        "stock_hot_keyword_em" => {
            let rows = arr(&hot_payload("getHotStockRankList", payload).await?["data"])?;
            Ok(rows.iter().map(|r| {
                let a = r.as_array();
                json!({"时间":a.and_then(|v|v.first()).cloned().unwrap_or(Value::Null),"股票代码":a.and_then(|v|v.get(1)).cloned().unwrap_or(Value::Null),"概念名称":a.and_then(|v|v.get(2)).cloned().unwrap_or(Value::Null),"概念代码":a.and_then(|v|v.get(3)).cloned().unwrap_or(Value::Null),"热度":a.and_then(|v|v.get(4)).cloned().unwrap_or(Value::Null)})
            }).collect())
        }
        "stock_hot_rank_relate_em" => {
            let rows = arr(&hot_payload("getFollowStockRankList", payload).await?["data"])?;
            Ok(rows.iter().map(|r| {
                let a = r.as_array();
                json!({"时间":a.and_then(|v|v.first()).cloned().unwrap_or(Value::Null),"股票代码":a.and_then(|v|v.get(2)).cloned().unwrap_or(Value::Null),"相关股票代码":a.and_then(|v|v.get(4)).cloned().unwrap_or(Value::Null),"涨跌幅":a.and_then(|v|v.get(5)).map(|v|number(&json!(v.as_str().unwrap_or("").trim_end_matches('%')))).unwrap_or(Value::Null)})
            }).collect())
        }
        "stock_hot_rank_latest_em" | "stock_hk_hot_rank_latest_em" => {
            let endpoint = if function.starts_with("stock_hk_") {
                "getCurrentHkUsLatest"
            } else {
                "getCurrentLatest"
            };
            let data = hot_payload(endpoint, payload).await?;
            Ok(data["data"]
                .as_object()
                .map(|m| m.iter().map(|(k, v)| json!({"item":k,"value":v})).collect())
                .unwrap_or_default())
        }
        "stock_hk_hot_rank_detail_em" => {
            let rows = arr(&hot_payload("getHisHkUsList", payload).await?["data"])?;
            Ok(rows.iter().map(|r| json!({"时间":r.get("time").or_else(||r.as_array().and_then(|a|a.first())).cloned().unwrap_or(Value::Null),"排名":r.get("rank").or_else(||r.as_array().and_then(|a|a.get(1))).cloned().unwrap_or(Value::Null),"证券代码":symbol})).collect())
        }
        _ => Err(format!("未实现热度接口: {function}")),
    }
}

fn percent_fraction(value: &Value) -> Value {
    value
        .as_str()
        .and_then(|s| s.trim_end_matches('%').parse::<f64>().ok())
        .map(|n| json!(n / 100.0))
        .unwrap_or(Value::Null)
}

async fn hot_rank_list(hk: bool, rising: bool) -> Result<Vec<Value>, String> {
    let endpoint = if hk {
        "getAllCurrHkUsList"
    } else if rising {
        "getAllHisRcList"
    } else {
        "getAllCurrentList"
    };
    let mut payload = hot_base(if hk { "000003" } else { "" });
    payload["pageNo"] = json!(1);
    payload["pageSize"] = json!(100);
    let rank_data = hot_payload(endpoint, payload).await?;
    let ranks = arr(&rank_data["data"])?;
    let marks: Vec<String> = ranks
        .iter()
        .filter_map(|r| r["sc"].as_str())
        .map(|code| {
            if hk {
                format!("116.{}", code.split('|').nth(1).unwrap_or(code))
            } else if code.starts_with("SZ") {
                format!("0.{}", &code[2..])
            } else {
                format!("1.{}", &code[2..])
            }
        })
        .collect();
    let secids = marks.join(",");
    let quote = get_json(
        "https://push2.eastmoney.com/api/qt/ulist.np/get",
        &[
            ("ut", "f057cbcbce2a86e2866ab8877db1d059"),
            ("fltt", "2"),
            ("invt", "2"),
            ("fields", "f14,f3,f12,f2"),
            ("secids", &secids),
        ],
    )
    .await?;
    let quotes = arr(&quote["data"]["diff"])?;
    if quotes.len() != ranks.len() {
        return Err("人气榜与行情报价记录数量不匹配".into());
    }
    Ok(ranks
        .iter()
        .zip(quotes)
        .map(|(rank, q)| {
            let code = rank["sc"].as_str().unwrap_or_default();
            let price = number(&q["f2"]);
            let change = number(&q["f3"]);
            let mut row = json!({
                "当前排名":number(&rank["rk"]),
                "代码":if hk {code.split('|').nth(1).unwrap_or(code)} else {code},
                "股票名称":q["f14"],
                "最新价":price,
                "涨跌幅":change
            });
            if !hk {
                row["涨跌额"] = price
                    .as_f64()
                    .zip(change.as_f64())
                    .map(|(p, c)| json!(p * c / 100.0))
                    .unwrap_or(Value::Null);
                if rising {
                    row["排名较昨日变动"] = number(&rank["hrc"]);
                }
            }
            row
        })
        .collect())
}

async fn comment_data(function: &str, symbol: &str) -> Result<Vec<Value>, String> {
    let (report, columns, sort_col, sort_type, page_size) = match function {
        "stock_comment_detail_zlkp_jgcyd_em" => ("RPT_DMSK_TS_STOCKEVALUATE", "TRADE_DATE,ORG_PARTICIPATE", "TRADE_DATE", "-1", "500"),
        "stock_comment_detail_zhpj_lspf_em" => ("RPT_STOCK_HISTORYMARK", "TRADE_DATE,DIAGNOSE_DATE,TOTAL_SCORE", "DIAGNOSE_DATE", "1", "500"),
        "stock_comment_detail_scrd_focus_em" => ("RPT_STOCK_MARKETFOCUS", "TRADE_DATE,MARKET_FOCUS", "TRADE_DATE", "-1", "30"),
        "stock_comment_detail_scrd_desire_em" => ("RPT_STOCK_PARTICIPATION", "SECURITY_CODE,TRADE_DATE,PARTICIPATION_WISH,PARTICIPATION_WISH_5DAYS,PARTICIPATION_WISH_CHANGE,PARTICIPATION_WISH_5DAYSCHANGE", "TRADE_DATE", "-1", "30"),
        _ => return Err("不支持的千股千评接口".into()),
    };
    let filter = format!("(SECURITY_CODE=\"{symbol}\")");
    let data = get_json(
        "https://datacenter-web.eastmoney.com/api/data/v1/get",
        &[
            ("reportName", report),
            ("filter", &filter),
            ("columns", columns),
            ("source", "WEB"),
            ("client", "WEB"),
            ("sortColumns", sort_col),
            ("sortTypes", sort_type),
            ("pageSize", page_size),
        ],
    )
    .await?;
    let rows = match data["result"]["data"].as_array() {
        Some(v) => v,
        None => return Ok(Vec::new()),
    };
    let mut out: Vec<Value> = rows.iter().map(|r| match function {
        "stock_comment_detail_zlkp_jgcyd_em" => json!({"交易日":r["TRADE_DATE"],"机构参与度":number(&r["ORG_PARTICIPATE"]).as_f64().map(|n|json!(n*100.0)).unwrap_or_else(||number(&r["ORG_PARTICIPATE"]))}),
        "stock_comment_detail_zhpj_lspf_em" => json!({"交易日":r["DIAGNOSE_DATE"],"评分":number(&r["TOTAL_SCORE"])}),
        "stock_comment_detail_scrd_focus_em" => json!({"交易日":r["TRADE_DATE"],"用户关注指数":number(&r["MARKET_FOCUS"])}),
        _ => json!({"交易日期":r["TRADE_DATE"],"股票代码":r["SECURITY_CODE"],"参与意愿":r["PARTICIPATION_WISH"],"5日平均参与意愿":r["PARTICIPATION_WISH_5DAYS"],"参与意愿变化":r["PARTICIPATION_WISH_CHANGE"],"5日平均变化":r["PARTICIPATION_WISH_5DAYSCHANGE"]}),
    }).collect();
    out.sort_by(|a, b| a["交易日"].as_str().cmp(&b["交易日"].as_str()));
    Ok(out)
}

async fn fetch_comments() -> Result<Vec<Value>, String> {
    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get";
    let mut output = Vec::new();
    let mut page = 1usize;
    loop {
        let page_s = page.to_string();
        let value = get_json(url, &[
            ("sortColumns","SECURITY_CODE"),("sortTypes","1"),("pageSize","500"),("pageNumber",&page_s),
            ("reportName","RPT_DMSK_TS_STOCKNEW"),
            ("quoteColumns","f2~01~SECURITY_CODE~CLOSE_PRICE,f8~01~SECURITY_CODE~TURNOVERRATE,f3~01~SECURITY_CODE~CHANGE_RATE,f9~01~SECURITY_CODE~PE_DYNAMIC"),
            ("columns","ALL"),("filter",""),("token","894050c76af8597a853f5b408b759f5d"),
        ]).await?;
        let rows = value["result"]["data"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        for (i, r) in rows.iter().enumerate() {
            output.push(json!({
                "序号":output.len()+1,"代码":r["SECURITY_CODE"],"名称":r["SECURITY_NAME_ABBR"],
                "最新价":r["CLOSE_PRICE"],"涨跌幅":r["CHANGE_RATE"],"换手率":r["TURNOVERRATE"],
                "市盈率":r["PE_DYNAMIC"],"主力成本":r["MAIN_COST"],"机构参与度":r["ORG_PARTICIPATE"],
                "综合得分":r["SCORE"],"上升":r["RISE"],"目前排名":r["CURRENT_RANK"],
                "关注指数":r["MARKET_FOCUS"],"交易日":r["TRADE_DATE"]
            }));
            let _ = i;
        }
        let pages = value["result"]["pages"].as_u64().unwrap_or(page as u64) as usize;
        if page >= pages || rows.is_empty() {
            break;
        }
        page += 1;
    }
    Ok(output)
}

async fn baidu_hot(params: &StockParams) -> Result<Vec<Value>, String> {
    let symbol = param(params, "symbol", "A股");
    let market = match symbol {
        "全市场" | "全部" => "all",
        "A股" => "ab",
        "港股" => "hk",
        "美股" => "us",
        _ => return Err(format!("不支持的市场: {symbol}")),
    };
    let date = param(params, "date", "20250616");
    let time = param(params, "time", "今日");
    let now_hour = chrono::Local::now().format("%H").to_string();
    let data = get_json(
        "https://finance.pae.baidu.com/selfselect/listsugrecomm",
        &[
            ("bizType", "wisexmlnew"),
            ("dsp", "iphone"),
            ("product", "search"),
            ("style", "tablelist"),
            ("market", market),
            ("type", time),
            ("day", date),
            ("hour", &now_hour),
            ("pn", "0"),
            ("rn", "12"),
            ("finClientType", "pc"),
        ],
    )
    .await?;
    let rows = object_rows(&data["Result"]["list"]["body"])?;
    Ok(rows.iter().map(|r| json!({"名称/代码":r["name"],"涨跌幅":r["pxChangeRate"],"综合热度":number(&r["heat"])})).collect())
}

async fn xueqiu_hot(function: &str, symbol: &str) -> Result<Vec<Value>, String> {
    let order_by = match (function, symbol) {
        ("stock_hot_follow_xq", "最热门") => "follow",
        ("stock_hot_follow_xq", "本周新增") => "follow7d",
        ("stock_hot_tweet_xq", "最热门") => "tweet",
        ("stock_hot_tweet_xq", "本周新增") => "tweet7d",
        ("stock_hot_deal_xq", "最热门") => "deal",
        ("stock_hot_deal_xq", "本周新增") => "deal7d",
        _ => return Err(format!("不支持的雪球热榜类型: {symbol}")),
    };
    let endpoint = "https://xueqiu.com/service/v5/stock/screener/screen";
    let client = client()?;
    let home = client
        .get("https://xueqiu.com/hq")
        .send()
        .await
        .map_err(|e| format!("雪球首页请求失败: {e}"))?;
    let cookie = home
        .headers()
        .get(reqwest::header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let total = {
        let response = client
            .get(endpoint)
            .header("Referer", "https://xueqiu.com/hq")
            .header("Cookie", cookie)
            .query(&[
                ("category", "CN"),
                ("size", "200"),
                ("order", "desc"),
                ("order_by", order_by),
                ("only_count", "0"),
                ("page", "1"),
            ])
            .send()
            .await
            .map_err(|e| format!("雪球热榜请求失败: {e}"))?
            .error_for_status()
            .map_err(|e| format!("雪球热榜响应错误: {e}"))?;
        let value: Value = response
            .json()
            .await
            .map_err(|e| format!("解析雪球热榜 JSON 失败: {e}"))?;
        if value["data"].is_null() {
            return Err(format!("雪球热榜接口错误: {}", value["error_description"]));
        }
        value["data"]["count"].as_u64().unwrap_or(0) as usize
    };
    let pages = total.div_ceil(200);
    let field = order_by;
    let mut output = Vec::new();
    for page in 1..=pages {
        let page_s = page.to_string();
        let response = client
            .get(endpoint)
            .header("Referer", "https://xueqiu.com/hq")
            .header("Cookie", cookie)
            .query(&[
                ("category", "CN"),
                ("size", "200"),
                ("order", "desc"),
                ("order_by", order_by),
                ("only_count", "0"),
                ("page", &page_s),
            ])
            .send()
            .await
            .map_err(|e| format!("雪球热榜请求失败: {e}"))?
            .error_for_status()
            .map_err(|e| format!("雪球热榜响应错误: {e}"))?;
        let value: Value = response
            .json()
            .await
            .map_err(|e| format!("解析雪球热榜 JSON 失败: {e}"))?;
        let rows = object_rows(&value["data"]["list"])?;
        output.extend(rows.iter().map(|r|json!({"股票代码":r["symbol"],"股票简称":r["name"],"关注":number(&r[field]),"最新价":number(&r["current"])})));
    }
    Ok(output)
}

fn html_table_rows(html: &str) -> Result<Vec<Value>, String> {
    let document = scraper::Html::parse_document(html);
    let table_selector = scraper::Selector::parse("table").map_err(|e| e.to_string())?;
    let row_selector = scraper::Selector::parse("tr").map_err(|e| e.to_string())?;
    let cell_selector = scraper::Selector::parse("th, td").map_err(|e| e.to_string())?;
    let table = document
        .select(&table_selector)
        .next()
        .ok_or_else(|| "HTML 响应中没有表格".to_string())?;
    let mut records: Vec<Vec<String>> = table
        .select(&row_selector)
        .map(|row| {
            row.select(&cell_selector)
                .map(|c| c.text().collect::<String>().trim().to_string())
                .collect()
        })
        .filter(|row: &Vec<String>| !row.is_empty())
        .collect();
    if records.is_empty() {
        return Ok(Vec::new());
    }
    let headers = records.remove(0);
    Ok(records
        .into_iter()
        .map(|values| {
            let mut row = Row::new();
            for (i, header) in headers.iter().enumerate() {
                row.insert(
                    header.clone(),
                    values
                        .get(i)
                        .cloned()
                        .map(Value::String)
                        .unwrap_or(Value::Null),
                );
            }
            Value::Object(row)
        })
        .collect())
}

async fn ths_names(function: &str) -> Result<Vec<Value>, String> {
    let concept = function.contains("concept");
    let url = if concept {
        "https://q.10jqka.com.cn/gn/detail/code/307822/"
    } else {
        "https://q.10jqka.com.cn/thshy/detail/code/881272/"
    };
    let text = get_text(url, &[]).await?;
    let html = scraper::Html::parse_document(&text);
    let selector = scraper::Selector::parse("div.cate_inner a[href]").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = html
        .select(&selector)
        .filter_map(|a| {
            let href = a.value().attr("href")?;
            let code = href.trim_end_matches('/').rsplit('/').next()?;
            Some(json!({"name":a.text().collect::<String>().trim(),"code":code}))
        })
        .collect();
    if rows.is_empty() {
        return Err("同花顺板块列表解析为空".into());
    }
    Ok(rows)
}

async fn ths_info(function: &str, symbol: &str) -> Result<Vec<Value>, String> {
    let names = ths_names(function).await?;
    let record = names
        .iter()
        .find(|r| r["name"].as_str() == Some(symbol))
        .ok_or_else(|| format!("未找到同花顺板块: {symbol}"))?;
    let code = record["code"].as_str().ok_or("同花顺板块缺少代码")?;
    let url = if function.contains("concept") {
        format!("https://q.10jqka.com.cn/gn/detail/code/{code}/")
    } else {
        format!("https://q.10jqka.com.cn/thshy/detail/code/{code}/")
    };
    let text = get_text(&url, &[]).await?;
    let document = scraper::Html::parse_document(&text);
    let selector = scraper::Selector::parse("div.board-infos").map_err(|e| e.to_string())?;
    let info = document
        .select(&selector)
        .next()
        .ok_or("同花顺板块简介未找到")?;
    let dt = scraper::Selector::parse("dt").map_err(|e| e.to_string())?;
    let dd = scraper::Selector::parse("dd").map_err(|e| e.to_string())?;
    let keys: Vec<String> = info
        .select(&dt)
        .map(|e| e.text().collect::<String>().trim().to_string())
        .collect();
    let values: Vec<String> = info
        .select(&dd)
        .map(|e| e.text().collect::<String>().trim().replace('\n', "/"))
        .collect();
    Ok(keys
        .iter()
        .zip(values)
        .map(|(k, v)| json!({"项目":k,"值":v}))
        .collect())
}

async fn ths_index(function: &str, params: &StockParams) -> Result<Vec<Value>, String> {
    let symbol = param(
        params,
        "symbol",
        if function.contains("concept") {
            "阿里巴巴概念"
        } else {
            "元件"
        },
    );
    let names = ths_names(if function.contains("concept") {
        "stock_board_concept_name_ths"
    } else {
        "stock_board_industry_name_ths"
    })
    .await?;
    let board = names
        .iter()
        .find(|r| r["name"].as_str() == Some(symbol))
        .ok_or_else(|| format!("未找到同花顺板块: {symbol}"))?;
    let code = board["code"].as_str().ok_or("同花顺板块缺少代码")?;
    let html = get_text(
        &format!(
            "https://q.10jqka.com.cn/{}/detail/code/{code}/",
            if function.contains("concept") {
                "gn"
            } else {
                "thshy"
            }
        ),
        &[],
    )
    .await?;
    let inner_code = html
        .find("id=\"clid\"")
        .and_then(|i| html[i..].find("value=\"").map(|j| i + j + 7))
        .and_then(|i| html[i..].find('"').map(|j| &html[i..i + j]))
        .ok_or("同花顺响应未包含指数内部代码")?;
    let from = param(params, "start_date", "20200101");
    let to = param(params, "end_date", "20500101");
    let start_year = from
        .get(..4)
        .and_then(|s| s.parse::<i32>().ok())
        .ok_or("start_date 应为 YYYYMMDD")?;
    let end_year = to
        .get(..4)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(chrono::Utc::now().year());
    let mut output = Vec::new();
    for year in start_year..=end_year.min(chrono::Utc::now().year()) {
        let url = format!("https://d.10jqka.com.cn/v4/line/bk_{inner_code}/01/{year}.js");
        let text = get_text(&url, &[]).await?;
        let begin = text
            .find('{')
            .ok_or_else(|| format!("同花顺 {year} 年行情响应格式错误"))?;
        let end = text
            .rfind('}')
            .ok_or_else(|| format!("同花顺 {year} 年行情响应格式错误"))?;
        let json_text = &text[begin..=end];
        let value: Value = serde_json::from_str(json_text)
            .or_else(|_| {
                let data = json_text
                    .split("\"data\":\"")
                    .nth(1)
                    .and_then(|x| x.split('"').next())
                    .ok_or_else(|| serde_json::Error::io(std::io::Error::other("no data")))?;
                Ok::<Value, serde_json::Error>(
                    json!({"data":data.replace("\\\\","\\").replace("\\\"","\"")}),
                )
            })
            .map_err(|e| format!("解析同花顺年度行情失败: {e}"))?;
        let series = value["data"].as_str().ok_or("同花顺年度行情缺少 data")?;
        for line in series.split(';').filter(|s| !s.is_empty()) {
            let f: Vec<&str> = line.split(',').collect();
            if f.len() < 7 {
                continue;
            }
            if f[0] < from || f[0] > to {
                continue;
            }
            output.push(json!({"日期":f[0],"开盘价":number(&json!(f[1])),"最高价":number(&json!(f[2])),"最低价":number(&json!(f[3])),"收盘价":number(&json!(f[4])),"成交量":number(&json!(f[5])),"成交额":number(&json!(f[6]))}));
        }
    }
    Ok(output)
}

async fn ths_table(function: &str) -> Result<Vec<Value>, String> {
    let (url, rename): (&str, Vec<(&str, &str)>) = match function {
        "stock_board_concept_summary_ths" => ("http://q.10jqka.com.cn/gn/", vec![]),
        "stock_board_industry_summary_ths" => (
            "http://q.10jqka.com.cn/thshy/index/field/199112/order/desc/page/1/ajax/1/",
            vec![
                ("涨跌幅(%)", "涨跌幅"),
                ("总成交量（万手）", "总成交量"),
                ("总成交额（亿元）", "总成交额"),
                ("净流入（亿元）", "净流入"),
            ],
        ),
        "stock_xgsr_ths" => (
            "https://data.10jqka.com.cn/ipo/xgsr/field/SSRQ/order/desc/page/1/ajax/1/free/1/",
            vec![("发行价(元)", "发行价")],
        ),
        _ => (
            "https://data.10jqka.com.cn/ipo/syg/field/invest/order/desc/page/1/ajax/1/free/1/",
            vec![
                ("收盘价 （元）", "收盘价"),
                ("涨跌幅 （%）", "涨跌幅"),
                ("市值 （元）", "市值"),
                ("投资总额 （元）", "投资总额"),
                ("投资占市值比 （%）", "投资占市值比"),
            ],
        ),
    };
    let html = get_text(url, &[]).await?;
    let mut rows = html_table_rows(&html)?;
    for row in &mut rows {
        if let Some(obj) = row.as_object_mut() {
            for (from, to) in &rename {
                if let Some(v) = obj.remove(*from) {
                    obj.insert((*to).into(), v);
                }
            }
        }
    }
    Ok(rows)
}

async fn sina_sector(function: &str, params: &StockParams) -> Result<Vec<Value>, String> {
    if function == "stock_sector_detail" {
        let sector = param(params, "sector", "gn_gfgn");
        let count=get_json("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeStockCount",&[("node",sector)]).await?;
        let total = count
            .as_u64()
            .or_else(|| count.as_str().and_then(|v| v.parse().ok()))
            .unwrap_or(0) as usize;
        let pages = total.div_ceil(80);
        let mut output = Vec::new();
        for page in 1..=pages {
            let page_s = page.to_string();
            let value=get_json("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData",&[("page",&page_s),("num","80"),("sort","symbol"),("asc","1"),("node",sector),("symbol",""),("_s_r_a","page")]).await?;
            output.extend(arr(&value)?);
        }
        return Ok(output);
    }
    let indicator = param(params, "indicator", "新浪行业");
    let (url, extra) = match indicator {
        "新浪行业" => (
            "http://vip.stock.finance.sina.com.cn/q/view/newSinaHy.php",
            None,
        ),
        "启明星行业" => ("http://biz.finance.sina.com.cn/hq/qmxIndustryHq.php", None),
        "概念" => (
            "http://money.finance.sina.com.cn/q/view/newFLJK.php",
            Some(("param", "class")),
        ),
        "地域" => (
            "http://money.finance.sina.com.cn/q/view/newFLJK.php",
            Some(("param", "area")),
        ),
        "行业" => (
            "http://money.finance.sina.com.cn/q/view/newFLJK.php",
            Some(("param", "industry")),
        ),
        _ => return Err(format!("不支持的新浪板块类型: {indicator}")),
    };
    let text = if let Some((k, v)) = extra {
        get_text(url, &[(k, v)]).await?
    } else {
        get_text(url, &[]).await?
    };
    let start = text.find('{').ok_or("新浪板块响应不是 JSON")?;
    let data: Value =
        serde_json::from_str(&text[start..]).map_err(|e| format!("解析新浪板块响应失败: {e}"))?;
    let object = data.as_object().ok_or("新浪板块 JSON 不是对象")?;
    let headers = [
        "label",
        "板块",
        "公司家数",
        "平均价格",
        "涨跌额",
        "涨跌幅",
        "总成交量",
        "总成交额",
        "股票代码",
        "个股-涨跌幅",
        "个股-当前价",
        "个股-涨跌额",
        "股票名称",
    ];
    Ok(object
        .values()
        .filter_map(|v| v.as_str())
        .map(|s| {
            let f: Vec<&str> = s.split(',').collect();
            let mut row = Row::new();
            for (k, v) in headers.iter().zip(f) {
                row.insert((*k).into(), number(&json!(v)));
            }
            Value::Object(row)
        })
        .collect())
}

async fn sina_classify(symbol: &str) -> Result<Vec<Value>, String> {
    let data=get_json("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodes",&[]).await?;
    let groups = data
        .get(1)
        .and_then(|v| v.get(0))
        .and_then(|v| v.get(1))
        .and_then(Value::as_array)
        .ok_or("新浪分类响应层级异常")?;
    let group = groups
        .iter()
        .find(|g| g.get(0).and_then(Value::as_str) == Some(symbol))
        .or_else(|| {
            groups.iter().find(|g| {
                g.get(0)
                    .and_then(Value::as_str)
                    .map(|s| s.contains(symbol))
                    .unwrap_or(false)
            })
        })
        .ok_or_else(|| format!("新浪分类未找到: {symbol}"))?;
    let subs = group
        .get(1)
        .and_then(Value::as_array)
        .ok_or("新浪分类缺少子分类")?;
    let mut out = Vec::new();
    for sub in subs {
        let code = sub
            .get(2)
            .and_then(Value::as_str)
            .or_else(|| sub.get(1).and_then(Value::as_str))
            .unwrap_or("");
        let name = sub.get(0).and_then(Value::as_str).unwrap_or("");
        let count=get_json("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeStockCount",&[("node",code)]).await?;
        let n = count
            .as_u64()
            .or_else(|| count.as_str().and_then(|v| v.parse().ok()))
            .unwrap_or(0) as usize;
        for page in 1..=n.div_ceil(80) {
            let p = page.to_string();
            let value=get_json("http://vip.stock.finance.sina.com.cn/quotes_service/api/json_v2.php/Market_Center.getHQNodeData",&[("page",&p),("num","80"),("sort","symbol"),("asc","1"),("node",code),("symbol",""),("_s_r_a","init")]).await?;
            let mut rows = arr(&value)?;
            for row in &mut rows {
                if let Some(obj) = row.as_object_mut() {
                    obj.insert("class".into(), json!(name));
                }
            }
            out.extend(rows);
        }
    }
    Ok(out)
}

async fn irm_questions(symbol: &str) -> Result<Vec<Value>, String> {
    let client = client()?;
    let url = "https://irm.cninfo.com.cn/newircs/index/queryKeyboardInfo";
    let org: Value = client
        .post(url)
        .query(&[("_t", "1691144074")])
        .form(&[("keyWord", symbol)])
        .send()
        .await
        .map_err(|e| format!("互动易组织代码请求失败: {e}"))?
        .error_for_status()
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| format!("互动易 JSON 解析失败: {e}"))?;
    let org_id = org["data"][0]["secid"]
        .as_str()
        .ok_or("互动易未返回组织代码")?;
    let endpoint = "https://irm.cninfo.com.cn/newircs/company/question";
    let mut rows = Vec::new();
    for page in 1..=10 {
        let page_s = page.to_string();
        let value: Value = client
            .post(endpoint)
            .query(&[
                ("_t", "1691142650"),
                ("stockcode", symbol),
                ("orgId", org_id),
                ("pageSize", "1000"),
                ("pageNum", &page_s),
                ("keyWord", ""),
                ("startDay", ""),
                ("endDay", ""),
            ])
            .send()
            .await
            .map_err(|e| format!("互动易问题请求失败: {e}"))?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| format!("互动易问题 JSON 解析失败: {e}"))?;
        let Some(items) = value["rows"].as_array() else {
            break;
        };
        for r in items {
            let industry = r["trade"]
                .as_array()
                .and_then(|a| a.first())
                .cloned()
                .unwrap_or(r["trade"].clone());
            let industry_code = r["boardType"]
                .as_array()
                .and_then(|a| a.first())
                .cloned()
                .unwrap_or(r["boardType"].clone());
            rows.push(json!({"股票代码":r["stockCode"],"公司简称":r["companyShortName"],"行业":industry,"行业代码":industry_code,"问题":r["mainContent"],"提问者":r["authorName"],"来源":match r["pubClient"].as_str().unwrap_or(""){"2"=>"APP","5"=>"公众号","4"=>"网站",_=>"网站"},"提问时间":r["pubDate"],"更新时间":r["updateDate"],"提问者编号":r["author"],"问题编号":r["indexId"],"回答ID":r["attachedId"],"回答内容":r["attachedContent"],"回答者":r["attachedAuthor"]}));
        }
        if items.len() < 1000 {
            break;
        }
    }
    Ok(rows)
}

async fn irm_answer(symbol: &str) -> Result<Vec<Value>, String> {
    let value = get_json(
        "https://irm.cninfo.com.cn/newircs/question/getQuestionDetail",
        &[("questionId", symbol), ("_t", "1691146921")],
    )
    .await?;
    if value["data"]["replyDate"].is_null() {
        return Ok(Vec::new());
    }
    let d = &value["data"];
    Ok(vec![
        json!({"股票代码":d["stockCode"],"公司简称":d["shortName"],"问题":d["questionContent"],"回答内容":d["replyContent"],"提问者":d["questioner"],"提问时间":d["questionDate"],"回答时间":d["replyDate"]}),
    ])
}

async fn sse_questions(symbol: &str) -> Result<Vec<Value>, String> {
    let client = client()?;
    let endpoint = "https://sns.sseinfo.com/allcompany.do";
    let mut uid = None;
    for page in 1..=72 {
        let page_s = page.to_string();
        let value: Value = client
            .post(endpoint)
            .form(&[
                ("code", "0"),
                ("order", "2"),
                ("areaId", "0"),
                ("page", &page_s),
            ])
            .send()
            .await
            .map_err(|e| format!("上证 e 互动公司列表请求失败: {e}"))?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| format!("解析上证 e 互动公司列表失败: {e}"))?;
        let html = value["content"]
            .as_str()
            .ok_or("上证 e 互动响应缺少 content")?;
        let doc = scraper::Html::parse_fragment(html);
        let selector = scraper::Selector::parse("a[rel=tag]").map_err(|e| e.to_string())?;
        for a in doc.select(&selector) {
            let code = a
                .select(&scraper::Selector::parse("img").map_err(|e| e.to_string())?)
                .next()
                .and_then(|img| img.value().attr("src"))
                .and_then(|src| src.split('?').next())
                .and_then(|s| s.rsplit('/').next())
                .and_then(|s| s.split('.').next());
            if code == Some(symbol) {
                uid = a.value().attr("uid").map(str::to_string);
                break;
            }
        }
        if uid.is_some() {
            break;
        }
    }
    let uid = uid.ok_or_else(|| format!("上证 e 互动未找到股票代码: {symbol}"))?;
    let mut out = Vec::new();
    for page in 1.. {
        let p = page.to_string();
        let response = client
            .post("https://sns.sseinfo.com/ajax/userfeeds.do")
            .query(&[
                ("typeCode", "company"),
                ("type", "11"),
                ("pageSize", "100"),
                ("uid", &uid),
                ("page", &p),
            ])
            .send()
            .await
            .map_err(|e| format!("上证 e 互动问答请求失败: {e}"))?;
        let text = response
            .text()
            .await
            .map_err(|e| format!("读取上证 e 互动响应失败: {e}"))?;
        if text.len() < 300 || page > 100 {
            break;
        }
        let doc = scraper::Html::parse_document(&text);
        let content_sel = scraper::Selector::parse("div.m_feed_txt").map_err(|e| e.to_string())?;
        let date_sel = scraper::Selector::parse("div.m_feed_from").map_err(|e| e.to_string())?;
        let content: Vec<String> = doc
            .select(&content_sel)
            .map(|n| n.text().collect::<String>().trim().to_string())
            .collect();
        let dates: Vec<String> = doc
            .select(&date_sel)
            .map(|n| n.text().collect::<String>().trim().to_string())
            .collect();
        let authors: Vec<String> = doc
            .select(&scraper::Selector::parse("a[rel=face]").map_err(|e| e.to_string())?)
            .filter_map(|n| n.value().attr("title").map(str::to_string))
            .collect();
        for i in (0..content.len()).step_by(2) {
            let question = &content[i];
            let company = question
                .split('(')
                .next()
                .unwrap_or("")
                .trim_matches(':')
                .trim();
            let code = question
                .split('(')
                .nth(1)
                .and_then(|s| s.split(')').next())
                .unwrap_or("");
            out.push(json!({"股票代码":code,"公司简称":company,"问题":question.split_once(')').map(|(_,s)|s).unwrap_or(question),"回答":content.get(i+1).cloned().unwrap_or_default(),"问题时间":dates.get(i).cloned().unwrap_or_default(),"回答时间":dates.get(i+1).cloned().unwrap_or_default(),"问题来源":"","回答来源":"","用户名":authors.get(i/2).cloned().unwrap_or_default()}));
        }
    }
    Ok(out)
}

async fn inner_trade() -> Result<Vec<Value>, String> {
    let client = client()?;
    let home = client
        .get("https://xueqiu.com/")
        .send()
        .await
        .map_err(|e| format!("雪球首页请求失败: {e}"))?;
    let cookie = home
        .headers()
        .get(reqwest::header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let response = client
        .get("https://xueqiu.com/service/v5/stock/f10/cn/skholderchg")
        .header("Referer", "https://xueqiu.com/hq")
        .header("Cookie", cookie)
        .query(&[("size", "100000"), ("page", "1"), ("extend", "true")])
        .send()
        .await
        .map_err(|e| format!("雪球内部交易请求失败: {e}"))?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    let value: Value = response
        .json()
        .await
        .map_err(|e| format!("解析雪球内部交易 JSON 失败: {e}"))?;
    let rows = arr(&value["data"]["items"])?;
    Ok(rows.iter().filter_map(|r|r.as_array()).map(|r|json!({"股票代码":r.first().cloned().unwrap_or(Value::Null),"股票名称":r.get(1).cloned().unwrap_or(Value::Null),"变动人":r.get(2).cloned().unwrap_or(Value::Null),"变动日期":r.get(4).cloned().unwrap_or(Value::Null),"变动股数":number(r.get(5).unwrap_or(&Value::Null)),"成交均价":number(r.get(6).unwrap_or(&Value::Null)),"变动后持股数":number(r.get(7).unwrap_or(&Value::Null)),"与董监高关系":r.get(8).cloned().unwrap_or(Value::Null),"董监高职务":r.get(9).cloned().unwrap_or(Value::Null)})).collect())
}

async fn dispatch_inner(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    let symbol = param(params, "symbol", "");
    let result: Option<Vec<Value>> = match function {
        "stock_board_concept_name_em" => Some(eastmoney_board_names(true).await?),
        "stock_board_industry_name_em" => Some(eastmoney_board_names(false).await?),
        "stock_board_concept_spot_em" | "stock_board_industry_spot_em" => {
            let concept = function.contains("concept");
            let listing = eastmoney_board_names(concept).await?;
            let code = em_code_from_name(
                &listing,
                if symbol.is_empty() {
                    if concept {
                        "可燃冰"
                    } else {
                        "小金属"
                    }
                } else {
                    symbol
                },
            )?;
            let secid = format!("90.{code}");
            let value = get_json(
                "https://91.push2.eastmoney.com/api/qt/stock/get",
                &[
                    ("fields", "f43,f44,f45,f46,f47,f48,f170,f171,f168,f169"),
                    ("mpi", "1000"),
                    ("invt", "2"),
                    ("fltt", "1"),
                    ("secid", &secid),
                ],
            )
            .await?;
            let names = [
                ("f43", "最新"),
                ("f44", "最高"),
                ("f45", "最低"),
                ("f46", "开盘"),
                ("f47", "成交量"),
                ("f48", "成交额"),
                ("f170", "涨跌幅"),
                ("f171", "振幅"),
                ("f168", "换手率"),
                ("f169", "涨跌额"),
            ];
            Some(
                names
                    .iter()
                    .map(|(key, name)| {
                        let raw = number(&value["data"][key]);
                        let v = if *key == "f47" || *key == "f48" {
                            raw
                        } else {
                            raw.as_f64().map(|n| json!(n / 100.0)).unwrap_or(raw)
                        };
                        json!({"item":name,"value":v})
                    })
                    .collect(),
            )
        }
        "stock_board_concept_hist_em" | "stock_board_industry_hist_em" => {
            let concept = function.contains("concept");
            let period = param(params, "period", if concept { "daily" } else { "日k" });
            Some(
                board_hist(
                    concept,
                    if symbol.is_empty() {
                        if concept {
                            "绿色电力"
                        } else {
                            "小金属"
                        }
                    } else {
                        symbol
                    },
                    period,
                    param(params, "start_date", "20220101"),
                    param(
                        params,
                        "end_date",
                        if concept { "20221128" } else { "20220401" },
                    ),
                    param(params, "adjust", ""),
                    false,
                )
                .await?,
            )
        }
        "stock_board_concept_hist_min_em" | "stock_board_industry_hist_min_em" => {
            let concept = function.contains("concept");
            let default_symbol = if concept { "长寿药" } else { "小金属" };
            Some(
                board_hist(
                    concept,
                    if symbol.is_empty() {
                        default_symbol
                    } else {
                        symbol
                    },
                    param(params, "period", "5"),
                    "0",
                    "20500101",
                    "qfq",
                    true,
                )
                .await?,
            )
        }
        "stock_board_concept_cons_em" | "stock_board_industry_cons_em" => Some(
            eastmoney_members(
                function.contains("concept"),
                if symbol.is_empty() {
                    if function.contains("concept") {
                        "融资融券"
                    } else {
                        "小金属"
                    }
                } else {
                    symbol
                },
            )
            .await?,
        ),
        "stock_hot_rank_detail_em"
        | "stock_hot_rank_detail_realtime_em"
        | "stock_hot_keyword_em"
        | "stock_hot_rank_latest_em"
        | "stock_hot_rank_relate_em"
        | "stock_hk_hot_rank_detail_em"
        | "stock_hk_hot_rank_detail_realtime_em"
        | "stock_hk_hot_rank_latest_em" => Some(
            hot_history(
                function,
                if symbol.is_empty() {
                    if function.starts_with("stock_hk_") {
                        "00700"
                    } else {
                        "SZ000665"
                    }
                } else {
                    symbol
                },
            )
            .await?,
        ),
        "stock_hot_rank_em" => Some(hot_rank_list(false, false).await?),
        "stock_hot_up_em" => Some(hot_rank_list(false, true).await?),
        "stock_hk_hot_rank_em" => Some(hot_rank_list(true, false).await?),
        "stock_comment_em" => Some(fetch_comments().await?),
        "stock_comment_detail_zlkp_jgcyd_em"
        | "stock_comment_detail_zhpj_lspf_em"
        | "stock_comment_detail_scrd_focus_em"
        | "stock_comment_detail_scrd_desire_em" => {
            Some(comment_data(function, if symbol.is_empty() { "600000" } else { symbol }).await?)
        }
        "stock_hot_search_baidu" => Some(baidu_hot(params).await?),
        "stock_hot_follow_xq" | "stock_hot_tweet_xq" | "stock_hot_deal_xq" => {
            Some(xueqiu_hot(function, param(params, "symbol", "最热门")).await?)
        }
        _ => None,
    };
    if let Some(rows) = result {
        return Ok(Some(Value::Array(rows)));
    }
    match function {
        "stock_board_change_em" => {
            let data = get_json(
                "https://push2ex.eastmoney.com/getAllBKChanges",
                &[
                    ("ut", "7eea3edcaed734bea9cbfc24409ed989"),
                    ("dpt", "wzchanges"),
                    ("pageindex", "0"),
                    ("pagesize", "5000"),
                ],
            )
            .await?;
            let rows = arr(&data["data"]["allbk"])?;
            Ok(Some(Value::Array(rows.iter().map(|r|{
                let a=r.as_array();
                let ms=a.and_then(|v|v.get(6)).unwrap_or(&Value::Null);
                json!({"板块名称":a.and_then(|v|v.get(2)).cloned().unwrap_or(Value::Null),"涨跌幅":number(a.and_then(|v|v.get(3)).unwrap_or(&Value::Null)),"主力净流入":number(a.and_then(|v|v.get(4)).unwrap_or(&Value::Null)),"板块异动总次数":number(a.and_then(|v|v.get(5)).unwrap_or(&Value::Null)),"板块异动最频繁个股及所属类型-股票代码":ms["c"],"板块异动最频繁个股及所属类型-股票名称":ms["n"],"板块异动最频繁个股及所属类型-买卖方向":if ms["m"]==0{"大笔买入"}else{"大笔卖出"},"板块具体异动类型列表及出现次数":a.and_then(|v|v.get(7)).cloned().unwrap_or(Value::Null)})
            }).collect())))
        }
        "stock_changes_em" => {
            let map: HashMap<&str, &str> = [
                ("火箭发射", "8201"),
                ("快速反弹", "8202"),
                ("大笔买入", "8193"),
                ("封涨停板", "4"),
                ("打开跌停板", "32"),
                ("有大买盘", "64"),
                ("竞价上涨", "8207"),
                ("高开5日线", "8209"),
                ("向上缺口", "8211"),
                ("60日新高", "8213"),
                ("60日大幅上涨", "8215"),
                ("加速下跌", "8204"),
                ("高台跳水", "8203"),
                ("大笔卖出", "8194"),
                ("封跌停板", "8"),
                ("打开涨停板", "16"),
                ("有大卖盘", "128"),
                ("竞价下跌", "8208"),
                ("低开5日线", "8210"),
                ("向下缺口", "8212"),
                ("60日新低", "8214"),
                ("60日大幅下跌", "8216"),
            ]
            .iter()
            .copied()
            .collect();
            let typ = map
                .get(if symbol.is_empty() {
                    "大笔买入"
                } else {
                    symbol
                })
                .ok_or_else(|| format!("不支持的盘口异动类型: {symbol}"))?;
            let data = get_json(
                "https://push2ex.eastmoney.com/getAllStockChanges",
                &[
                    ("type", typ),
                    ("pageindex", "0"),
                    ("pagesize", "5000"),
                    ("ut", "7eea3edcaed734bea9cbfc24409ed989"),
                    ("dpt", "wzchanges"),
                ],
            )
            .await?;
            let rows = arr(&data["data"]["allstock"])?;
            Ok(Some(Value::Array(rows.iter().map(|r|{let a=r.as_array();json!({"时间":a.and_then(|v|v.first()).cloned().unwrap_or(Value::Null),"代码":a.and_then(|v|v.get(1)).cloned().unwrap_or(Value::Null),"名称":a.and_then(|v|v.get(3)).cloned().unwrap_or(Value::Null),"板块":symbol,"相关信息":a.and_then(|v|v.get(5)).cloned().unwrap_or(Value::Null)})}).collect())))
        }
        "stock_sector_spot" | "stock_sector_detail" => sina_sector(function, params)
            .await
            .map(|v| Some(Value::Array(v))),
        "stock_classify_sina" => sina_classify(if symbol.is_empty() {
            "热门概念"
        } else {
            symbol
        })
        .await
        .map(|v| Some(Value::Array(v))),
        "stock_board_concept_name_ths" | "stock_board_industry_name_ths" => {
            ths_names(function).await.map(|v| Some(Value::Array(v)))
        }
        "stock_board_concept_info_ths" | "stock_board_industry_info_ths" => ths_info(
            function,
            if symbol.is_empty() {
                if function.contains("concept") {
                    "阿里巴巴概念"
                } else {
                    "半导体"
                }
            } else {
                symbol
            },
        )
        .await
        .map(|v| Some(Value::Array(v))),
        "stock_board_concept_index_ths" | "stock_board_industry_index_ths" => {
            ths_index(function, params)
                .await
                .map(|v| Some(Value::Array(v)))
        }
        "stock_board_concept_summary_ths"
        | "stock_board_industry_summary_ths"
        | "stock_xgsr_ths"
        | "stock_ipo_benefit_ths" => ths_table(function).await.map(|v| Some(Value::Array(v))),
        "stock_irm_cninfo" => irm_questions(if symbol.is_empty() { "002594" } else { symbol })
            .await
            .map(|v| Some(Value::Array(v))),
        "stock_irm_ans_cninfo" => irm_answer(if symbol.is_empty() {
            "1513586704097333248"
        } else {
            symbol
        })
        .await
        .map(|v| Some(Value::Array(v))),
        "stock_sns_sseinfo" => sse_questions(if symbol.is_empty() { "603119" } else { symbol })
            .await
            .map(|v| Some(Value::Array(v))),
        "stock_inner_trade_xq" => inner_trade().await.map(|v| Some(Value::Array(v))),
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
    fn parses_eastmoney_kline_fields_into_named_columns() {
        let parsed = split_klines(
            &json!({"data":{"klines":["2025-01-02,1,2,3,0.5,100,200,4,5,6,7"]}}),
            false,
        )
        .unwrap();
        assert_eq!(parsed[0]["日期"], "2025-01-02");
        assert_eq!(parsed[0]["收盘"].as_f64(), Some(2.0));
        assert_eq!(parsed[0]["成交量"].as_f64(), Some(100.0));
    }

    #[test]
    fn maps_numeric_values_and_percent_fractions() {
        assert_eq!(number(&json!("1,234.5")).as_f64(), Some(1234.5));
        assert_eq!(percent_fraction(&json!("12.5%")).as_f64(), Some(0.125));
    }
}
