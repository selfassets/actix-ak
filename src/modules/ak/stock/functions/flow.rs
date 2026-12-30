use serde_json::{json, Map, Value};

use super::StockParams;

const EM_DATA: &str = "https://datacenter-web.eastmoney.com/api/data/v1/get";
const EM_PUSH: &str = "https://push2.eastmoney.com/api/qt/clist/get";
const EM_HIST: &str = "https://push2his.eastmoney.com/api/qt/stock/fflow/daykline/get";

fn arg<'a>(params: &'a StockParams, name: &str, default: &'a str) -> &'a str {
    params.get(name).map(String::as_str).unwrap_or(default)
}

async fn get_json(
    client: &reqwest::Client,
    url: &str,
    query: &[(String, String)],
) -> Result<Value, String> {
    let response = client
        .get(url)
        .query(query)
        .header("User-Agent", "Mozilla/5.0 (compatible; actix-ak/1.0)")
        .send()
        .await
        .map_err(|e| format!("request {url}: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("request {url} returned {}", response.status()));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("read response from {url}: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("parse response from {url}: {e}"))
}

async fn post_json(
    client: &reqwest::Client,
    url: &str,
    query: &[(String, String)],
    body: Value,
) -> Result<Value, String> {
    let response = client
        .post(url)
        .query(query)
        .json(&body)
        .header("User-Agent", "Mozilla/5.0 (compatible; actix-ak/1.0)")
        .send()
        .await
        .map_err(|e| format!("request {url}: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("request {url} returned {}", response.status()));
    }
    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("read response from {url}: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("parse response from {url}: {e}"))
}

fn rows(value: Value) -> Result<Value, String> {
    for path in ["/data/klines", "/data/trends"] {
        if let Some(lines) = value.pointer(path).and_then(Value::as_array) {
            let keys = [
                "日期",
                "主力净流入",
                "主力净流入占比",
                "超大单净流入",
                "超大单净流入占比",
                "大单净流入",
                "大单净流入占比",
                "中单净流入",
                "中单净流入占比",
                "小单净流入",
                "小单净流入占比",
            ];
            return Ok(Value::Array(
                lines
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|line| {
                        let mut object = Map::new();
                        for (key, value) in keys.iter().zip(line.split(',')) {
                            if !key.is_empty() {
                                object.insert(key.to_string(), Value::String(value.to_string()));
                            }
                        }
                        Value::Object(object)
                    })
                    .collect(),
            ));
        }
    }
    let candidates = [
        value.pointer("/result/data"),
        value.pointer("/data/diff"),
        value.pointer("/data/data"),
        value.pointer("/result"),
        value.get("data"),
        Some(&value),
    ];
    for candidate in candidates.into_iter().flatten() {
        if candidate.is_array() {
            return Ok(candidate.clone());
        }
    }
    Err("response did not contain tabular data".to_string())
}

fn kline_rows(value: Value) -> Result<Value, String> {
    let lines = value
        .pointer("/data/klines")
        .and_then(Value::as_array)
        .ok_or_else(|| "response did not contain kline data".to_string())?;
    let keys = [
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
    ];
    Ok(Value::Array(
        lines
            .iter()
            .filter_map(Value::as_str)
            .map(|line| {
                let mut object = Map::new();
                for (key, value) in keys.iter().zip(line.split(',')) {
                    object.insert(key.to_string(), Value::String(value.to_string()));
                }
                Value::Object(object)
            })
            .collect(),
    ))
}

fn query(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
}

async fn report(
    client: &reqwest::Client,
    name: &str,
    filter: Option<String>,
    sort: &str,
    direction: &str,
) -> Result<Value, String> {
    let mut params = query(&[
        ("reportName", name),
        ("columns", "ALL"),
        ("pageNumber", "1"),
        ("pageSize", "500"),
        ("sortColumns", sort),
        ("sortTypes", direction),
        ("source", "WEB"),
        ("client", "WEB"),
    ]);
    if let Some(filter) = filter {
        params.push(("filter".to_string(), filter));
    }
    rows(get_json(client, EM_DATA, &params).await?)
}

fn date_filter(field: &str, start: &str, end: &str) -> String {
    format!("({field}>='{start}')({field}<='{end}')")
}

fn remap_rows(data: Value, mapping: &[(&str, &str)]) -> Value {
    let Some(items) = data.as_array() else {
        return data;
    };
    Value::Array(
        items
            .iter()
            .map(|item| {
                let Some(object) = item.as_object() else {
                    return item.clone();
                };
                let mut mapped = Map::new();
                for (key, value) in object {
                    let name = mapping
                        .iter()
                        .find(|(source, _)| *source == key)
                        .map(|(_, dest)| *dest)
                        .unwrap_or(key);
                    mapped.insert(name.to_string(), value.clone());
                }
                Value::Object(mapped)
            })
            .collect(),
    )
}

async fn eastmoney_list(
    client: &reqwest::Client,
    fs: &str,
    fields: &str,
    page_size: &str,
) -> Result<Value, String> {
    let params = query(&[
        ("pn", "1"),
        ("pz", page_size),
        ("po", "1"),
        ("np", "1"),
        ("fltt", "2"),
        ("invt", "2"),
        ("fid", "f62"),
        ("fs", fs),
        ("fields", fields),
    ]);
    rows(get_json(client, EM_PUSH, &params).await?)
}

async fn eastmoney_fund_history(client: &reqwest::Client, secid: &str) -> Result<Value, String> {
    let params = query(&[
        ("lmt", "0"),
        ("klt", "101"),
        ("secid", secid),
        ("fields1", "f1,f2,f3,f7"),
        ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
    ]);
    let value = get_json(client, EM_HIST, &params).await?;
    rows(value)
}

async fn report_dispatch(
    client: &reqwest::Client,
    function: &str,
    params: &StockParams,
) -> Result<Option<Value>, String> {
    let (default_start, default_end) = match function {
        "stock_hsgt_stock_statistics_em" => ("20240110", "20240110"),
        "stock_hsgt_institution_statistics_em" => ("20240812", "20240816"),
        "stock_hsgt_individual_detail_em" => ("20240801", "20240816"),
        "stock_lhb_detail_em" => ("20230403", "20230417"),
        "stock_lhb_jgmmtj_em" => ("20240417", "20240430"),
        "stock_lhb_hyyyb_em" => ("20261113", "20261113"),
        "stock_dzjy_mrmx" => ("20261113", "20261113"),
        "stock_dzjy_mrtj" => ("20261113", "20261113"),
        _ => ("", ""),
    };
    let start = arg(params, "start_date", default_start);
    let end = arg(params, "end_date", default_end);
    let symbol_default = match function {
        "stock_dzjy_mrmx" => "基金",
        "stock_dzjy_detail_em" => "601318",
        "stock_dzjy_hygtj" | "stock_dzjy_yybph" => "近三月",
        "stock_dzjy_hyyybtj" => "近3日",
        "stock_lhb_stock_statistic_em"
        | "stock_lhb_jgstatistic_em"
        | "stock_lhb_yybph_em"
        | "stock_lhb_traderstatistic_em" => "近一月",
        "stock_lhb_stock_detail_date_em" => "600077",
        "stock_lhb_stock_detail_em" => "000788",
        "stock_lhb_yyb_detail_em" => "10188715",
        "stock_hsgt_stock_statistics_em"
        | "stock_hsgt_institution_statistics_em"
        | "stock_hsgt_hist_em" => "北向资金",
        "stock_hsgt_individual_detail_em" | "stock_hsgt_individual_em" => "002008",
        _ => "",
    };
    let symbol = arg(params, "symbol", symbol_default);
    let period_default = if matches!(
        function,
        "stock_lhb_stock_statistic_em"
            | "stock_lhb_jgstatistic_em"
            | "stock_lhb_yybph_em"
            | "stock_lhb_traderstatistic_em"
    ) {
        "近一月"
    } else {
        symbol_default
    };
    let symbol = if symbol.is_empty() {
        period_default
    } else {
        symbol
    };
    let period = match symbol {
        "近三月" | "近3月" => "近三月",
        "近一月" | "近1月" => "近一月",
        "近一周" => "近一周",
        "近三日" | "近3日" => "近三日",
        other => other,
    };
    let (name, filter, sort, direction) = match function {
        "stock_account_statistics_em" => ("RPT_STOCK_OPEN_DATA", None, "TRADE_DATE", "-1"),
        "stock_margin_account_info" => ("RPTA_WEB_MARGIN_DAILYTRADE", None, "TRADE_DATE", "-1"),
        "stock_hsgt_fund_flow_summary_em" => ("RPT_MUTUAL_QUOTA", None, "TRADE_DATE", "-1"),
        "stock_hsgt_hist_em" => ("RPT_MUTUAL_DEAL_HISTORY", None, "TRADE_DATE", "-1"),
        "stock_hsgt_stock_statistics_em" => {
            let report_name = if symbol.contains("南向") {
                "RPT_MUTUAL_STOCK_HOLDRANKS"
            } else {
                "RPT_MUTUAL_STOCK_NORTHSTA"
            };
            (
                report_name,
                Some(date_filter("TRADE_DATE", start, end)),
                "TRADE_DATE",
                "-1",
            )
        }
        "stock_hsgt_institution_statistics_em" => (
            "PRT_MUTUAL_ORG_STA",
            Some(date_filter("TRADE_DATE", start, end)),
            "TRADE_DATE",
            "-1",
        ),
        "stock_hsgt_individual_detail_em" => (
            "RPT_MUTUAL_HOLD_DET",
            Some(format!(
                "(SECURITY_CODE='{}'){}",
                symbol,
                date_filter("TRADE_DATE", start, end)
            )),
            "TRADE_DATE",
            "-1",
        ),
        "stock_dzjy_sctj" => ("PRT_BLOCKTRADE_MARKET_STA", None, "TRADE_DATE", "-1"),
        "stock_dzjy_mrmx" => (
            "RPT_DATA_BLOCKTRADE",
            Some(date_filter("TRADE_DATE", start, end)),
            "TRADE_DATE",
            "-1",
        ),
        "stock_dzjy_detail_em" => (
            "RPT_DATA_BLOCKTRADE",
            Some(format!("(SECURITY_CODE='{symbol}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_dzjy_mrtj" => (
            "RPT_BLOCKTRADE_STA",
            Some(date_filter("TRADE_DATE", start, end)),
            "TRADE_DATE",
            "-1",
        ),
        "stock_dzjy_hygtj" => (
            "RPT_BLOCKTRADE_ACSTA",
            Some(format!("(STATISTICS_CYCLE='{period}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_dzjy_hyyybtj" => (
            "RPT_BLOCKTRADE_OPERATEDEPTSTATISTICS",
            Some(format!("(STATISTICS_CYCLE='{period}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_dzjy_yybph" => (
            "RPT_BLOCKTRADE_OPERATEDEPT_RANK",
            Some(format!("(STATISTICS_CYCLE='{period}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_lhb_detail_em" => (
            "RPT_DAILYBILLBOARD_DETAILSNEW",
            Some(date_filter("TRADE_DATE", start, end)),
            "SECURITY_CODE,TRADE_DATE",
            "1,-1",
        ),
        "stock_lhb_stock_statistic_em" => (
            "RPT_BILLBOARD_TRADEALL",
            Some(format!("(STATISTICS_CYCLE='{period}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_lhb_jgmmtj_em" => (
            "RPT_ORGANIZATION_TRADE_DETAILS",
            Some(date_filter("TRADE_DATE", start, end)),
            "TRADE_DATE",
            "-1",
        ),
        "stock_lhb_jgstatistic_em" => (
            "RPT_ORGANIZATION_SEATNEW",
            Some(format!("(STATISTICS_CYCLE='{period}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_lhb_hyyyb_em" => (
            "RPT_OPERATEDEPT_ACTIVE",
            Some(date_filter("TRADE_DATE", start, end)),
            "TRADE_DATE",
            "-1",
        ),
        "stock_lhb_yybph_em" => (
            "RPT_RATEDEPT_RETURNT_RANKING",
            Some(format!("(STATISTICS_CYCLE='{period}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_lhb_traderstatistic_em" => (
            "RPT_OPERATEDEPT_LIST_STATISTICS",
            Some(format!("(STATISTICS_CYCLE='{period}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_lhb_stock_detail_date_em" => (
            "RPT_LHB_BOARDDATE",
            Some(format!("(SECURITY_CODE='{symbol}')")),
            "TRADE_DATE",
            "-1",
        ),
        "stock_lhb_stock_detail_em" => {
            let report = if arg(params, "flag", "卖出") == "买入" {
                "RPT_LHB_BUYDETAILS"
            } else {
                "RPT_LHB_SELLDETAILS"
            };
            (
                report,
                Some(format!(
                    "(SECURITY_CODE='{symbol}')(TRADE_DATE='{date}')",
                    date = arg(params, "date", "20220315")
                )),
                "TRADE_DATE",
                "-1",
            )
        }
        "stock_lhb_yyb_detail_em" => (
            "RPT_OPERATEDEPT_TRADE_DETAILSNEW",
            Some(format!("(OPERATEDEPT_CODE='{symbol}')")),
            "TRADE_DATE",
            "-1",
        ),
        _ => return Ok(None),
    };
    let data = report(client, name, filter, sort, direction).await?;
    Ok(Some(remap_rows(
        data,
        &[
            ("TRADE_DATE", "交易日"),
            ("SECURITY_CODE", "股票代码"),
            ("SECURITY_NAME_ABBR", "股票简称"),
            ("OPERATEDEPT_NAME", "营业部名称"),
            ("CHANGE_RATE", "涨跌幅"),
            ("CLOSE_PRICE", "收盘价"),
            ("DEAL_AMOUNT", "成交额"),
        ],
    )))
}

/// Dispatches stock money-flow, margin, north/southbound and block-trade APIs.
pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; actix-ak/1.0)")
        .build()
        .map_err(|e| e.to_string())?;

    if let Some(result) = report_dispatch(&client, function, params).await? {
        return Ok(Some(result));
    }

    let symbol = arg(
        params,
        "symbol",
        match function {
            "stock_cyq_em" => "000001",
            "stock_fund_flow_individual_hist_em" => "600094",
            "stock_fund_flow_sector_hist_em" => "汽车服务",
            "stock_fund_flow_concept_hist_em" => "数据要素",
            "stock_fund_flow_sector_summary_em" => "电源设备",
            "stock_hsgt_hist_em" | "stock_hsgt_fund_min_em" => "北向资金",
            "stock_hsgt_individual_em" | "stock_hsgt_individual_detail_em" => "002008",
            _ => "",
        },
    );
    let date = arg(params, "date", "");
    let start = arg(params, "start_date", "");
    let end = arg(params, "end_date", "");

    let result = match function {
        "stock_cyq_em" => {
            let market = if symbol.starts_with('6') { "1" } else { "0" };
            let adjust = match arg(params, "adjust", "") {
                "qfq" => "1",
                "hfq" => "2",
                _ => "0",
            };
            let url = "https://push2his.eastmoney.com/api/qt/stock/kline/get";
            let query = query(&[
                ("secid", &format!("{market}.{symbol}")),
                ("klt", "101"),
                ("fqt", adjust),
                ("lmt", "1000"),
                ("fields1", "f1,f2,f3,f4,f5,f6"),
                ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
            ]);
            Some(kline_rows(get_json(&client, url, &query).await?)?)
        }
        "stock_fund_flow_individual_hist_em" => {
            let market = match arg(params, "market", "sh") {
                "sh" | "1" => "1",
                "sz" | "0" => "0",
                other => other,
            };
            Some(
                eastmoney_fund_history(
                    &client,
                    &format!("{market}.{}", arg(params, "symbol", "600094")),
                )
                .await?,
            )
        }
        "stock_fund_flow_market_em" => {
            let query = query(&[
                ("lmt", "0"),
                ("klt", "101"),
                ("secid", "1.000001"),
                ("fields1", "f1,f2,f3,f7"),
                ("fields2", "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61"),
            ]);
            Some(rows(get_json(&client, EM_HIST, &query).await?)?)
        }
        "stock_fund_flow_individual_rank_em"
        | "stock_fund_flow_sector_rank_em"
        | "stock_fund_flow_main_em" => {
            let fs = match function {
                "stock_fund_flow_individual_rank_em" => "m:0+t:6,m:0+t:80,m:1+t:2,m:1+t:23",
                "stock_fund_flow_sector_rank_em" => {
                    if arg(params, "sector_type", "行业资金流").contains("概念") {
                        "m:90+t:3"
                    } else {
                        "m:90+t:2"
                    }
                }
                _ => "m:0+t:6,m:0+t:80,m:1+t:2,m:1+t:23",
            };
            Some(
                eastmoney_list(
                    &client,
                    fs,
                    "f2,f3,f12,f14,f62,f64,f65,f66,f69,f72,f75,f78,f81",
                    "500",
                )
                .await?,
            )
        }
        "stock_fund_flow_sector_hist_em" | "stock_fund_flow_concept_hist_em" => {
            let is_concept = function == "stock_fund_flow_concept_hist_em";
            let fs = if is_concept { "m:90+t:3" } else { "m:90+t:2" };
            let candidates = eastmoney_list(&client, fs, "f12,f14", "500").await?;
            let code = candidates
                .as_array()
                .and_then(|items| {
                    items
                        .iter()
                        .find(|item| item["f14"].as_str().unwrap_or("") == symbol)
                })
                .and_then(|item| item["f12"].as_str())
                .ok_or_else(|| format!("sector {symbol:?} was not found"))?;
            Some(eastmoney_fund_history(&client, &format!("90.{code}")).await?)
        }
        "stock_fund_flow_sector_summary_em" => {
            let fs = if symbol.contains("概念") {
                "m:90+t:3"
            } else {
                "m:90+t:2"
            };
            Some(
                eastmoney_list(
                    &client,
                    fs,
                    "f2,f3,f12,f14,f62,f64,f65,f66,f69,f72,f75,f78,f81",
                    "500",
                )
                .await?,
            )
        }
        "stock_hsgt_individual_em" => {
            let filter = format!("(SECURITY_CODE='{}')", symbol);
            Some(
                report(
                    &client,
                    "RPT_MUTUAL_HOLD_DET",
                    Some(filter),
                    "TRADE_DATE",
                    "-1",
                )
                .await?,
            )
        }
        "stock_hk_ggt_components_em" => {
            let query = query(&[
                ("pn", "1"),
                ("pz", "500"),
                ("po", "1"),
                ("np", "1"),
                ("fltt", "2"),
                ("invt", "2"),
                ("fid", "f3"),
                ("fs", "b:MK0144"),
                ("fields", "f1,f2,f3,f4,f12,f14,f15,f16,f17,f18"),
            ]);
            Some(rows(
                get_json(
                    &client,
                    "https://33.push2.eastmoney.com/api/qt/clist/get",
                    &query,
                )
                .await?,
            )?)
        }
        "stock_hsgt_fund_min_em" => {
            let qname = if symbol == "南向资金" {
                "hsgtcs"
            } else {
                "hsgt"
            };
            let query = query(&[
                ("fields1", "f1,f2,f3"),
                ("fields2", "f51,f52,f53"),
                ("ut", "b2884a393a59ad64002292a3e90d46a5"),
                ("_", ""),
            ]);
            let mut query = query;
            query.push(("secid".to_string(), qname.to_string()));
            Some(rows(
                get_json(
                    &client,
                    "https://push2.eastmoney.com/api/qt/kamtbs.rtmin/get",
                    &query,
                )
                .await?,
            )?)
        }
        "stock_sgt_settlement_exchange_rate_szse" | "stock_sgt_reference_exchange_rate_szse" => {
            let report_type = if function.ends_with("reference_exchange_rate_szse") {
                "HKSZ_RMB"
            } else {
                "HKSZ_RMB"
            };
            let query = query(&[
                (" SHOWTYPE", "JSON"),
                ("CATALOGID", "1837_xx"),
                ("TABKEY", report_type),
            ]);
            Some(rows(
                get_json(&client, "https://www.szse.cn/api/report/ShowReport", &query).await?,
            )?)
        }
        "stock_sgt_reference_exchange_rate_sse" | "stock_sgt_settlement_exchange_rate_sse" => {
            let api_name = if function.ends_with("reference_exchange_rate_sse") {
                "HKEXSCHKSH"
            } else {
                "HKEXSCHKSH"
            };
            let query = query(&[
                ("sqlId", api_name),
                ("pageHelp.pageSize", "500"),
                ("pageHelp.pageNo", "1"),
                ("pageHelp.beginPage", "1"),
                ("pageHelp.cacheSize", "1"),
            ]);
            Some(rows(
                get_json(
                    &client,
                    "https://query.sse.com.cn/commonSoaQuery.do",
                    &query,
                )
                .await?,
            )?)
        }
        "stock_margin_bse" | "stock_margin_detail_bse" | "stock_margin_underlying_info_bse" => {
            let url = match function {
                "stock_margin_bse" => {
                    "https://www.bse.cn/rzrqjyyexxController/summaryInfoResult.do"
                }
                "stock_margin_detail_bse" => {
                    "https://www.bse.cn/rzrqjyyexxController/detailInfoResult.do"
                }
                _ => "https://www.bse.cn/rzrqbdzqController/infoResult.do",
            };
            let query = query(&[
                ("date", if date.is_empty() { "20260721" } else { date }),
                ("callback", "cb"),
            ]);
            let response = client
                .get(url)
                .query(&query)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if !response.status().is_success() {
                return Err(format!("request {url} returned {}", response.status()));
            }
            let body = response.text().await.map_err(|e| e.to_string())?;
            Some(parse_jsonp_rows(&body)?)
        }
        "stock_margin_underlying_info_szse" | "stock_margin_szse" | "stock_margin_detail_szse" => {
            let (url, report_id) = match function {
                "stock_margin_underlying_info_szse" => (
                    "https://www.szse.cn/api/report/ShowReport",
                    "RPTA_WEB_MARGIN_TRADING",
                ),
                "stock_margin_szse" => (
                    "https://www.szse.cn/api/report/ShowReport/data",
                    "RPTA_WEB_MARGIN_SUMMARY",
                ),
                _ => (
                    "https://www.szse.cn/api/report/ShowReport",
                    "RPTA_WEB_MARGIN_DETAIL",
                ),
            };
            let query = query(&[
                ("SHOWTYPE", "JSON"),
                ("CATALOGID", "1803"),
                ("TABKEY", report_id),
                ("txtDate", if date.is_empty() { "20240411" } else { date }),
                ("random", "0.1"),
            ]);
            Some(rows(get_json(&client, url, &query).await?)?)
        }
        "stock_margin_sse" | "stock_margin_detail_sse" => {
            let detail = function == "stock_margin_detail_sse";
            let query = if detail {
                query(&[
                    ("isPagination", "false"),
                    ("tabType", "mxtype"),
                    ("beginDate", if date.is_empty() { "20230922" } else { date }),
                    ("endDate", if date.is_empty() { "20230922" } else { date }),
                ])
            } else {
                query(&[
                    ("isPagination", "true"),
                    ("tabType", "sse"),
                    (
                        "beginDate",
                        if start.is_empty() { "20010106" } else { start },
                    ),
                    ("endDate", if end.is_empty() { "20230922" } else { end }),
                ])
            };
            Some(rows(
                get_json(
                    &client,
                    "https://query.sse.com.cn/marketdata/tradedata/queryMargin.do",
                    &query,
                )
                .await?,
            )?)
        }
        "stock_margin_ratio_pa" => {
            let url = "https://stock.pingan.com/fss/servlet/fsscoreapp/stockSource/mrgRatio";
            let result = post_json(
                &client,
                url,
                &[],
                json!({"date": if date.is_empty() { "20260113" } else { date }, "market": if symbol.is_empty() { "深市" } else { symbol }}),
            )
            .await?;
            Some(rows(
                result
                    .pointer("/data/list")
                    .cloned()
                    .unwrap_or_else(|| json!([])),
            )?)
        }
        "stock_margin_sse_js" | "stock_margin_szse_js" => {
            let index = if function == "stock_margin_sse_js" {
                "1"
            } else {
                "2"
            };
            let query = query(&[("_", "0")]);
            let result = get_json(
                &client,
                &format!("https://cdn.jin10.com/data_center/reports/fs_{index}.json"),
                &query,
            )
            .await?;
            Some(rows(result)?)
        }
        "stock_lhb_detail_daily_sina"
        | "stock_lhb_ggtj_sina"
        | "stock_lhb_yytj_sina"
        | "stock_lhb_jgzz_sina"
        | "stock_lhb_jgmx_sina" => {
            let url = match function {
                "stock_lhb_detail_daily_sina" => "https://vip.stock.finance.sina.com.cn/q/go.php/vInvestConsult/kind/lhb/index.phtml",
                "stock_lhb_ggtj_sina" => "https://vip.stock.finance.sina.com.cn/q/go.php/vInvestConsult/kind/lhb/area/ggtj/",
                "stock_lhb_yytj_sina" => "https://vip.stock.finance.sina.com.cn/q/go.php/vInvestConsult/kind/lhb/area/yytj/",
                "stock_lhb_jgzz_sina" => "https://vip.stock.finance.sina.com.cn/q/go.php/vInvestConsult/kind/lhb/area/jgzz/",
                _ => "https://vip.stock.finance.sina.com.cn/q/go.php/vInvestConsult/kind/lhb/area/jgmx/",
            };
            let query = if function == "stock_lhb_detail_daily_sina" {
                query(&[("tradedate", if date.is_empty() { "20240222" } else { date })])
            } else {
                query(&[("symbol", arg(params, "symbol", "5")), ("page", "1")])
            };
            let response = client
                .get(url)
                .query(&query)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if !response.status().is_success() {
                return Err(format!("request {url} returned {}", response.status()));
            }
            let html = response.text().await.map_err(|e| e.to_string())?;
            Some(parse_html_tables(&html)?)
        }
        "stock_lh_yyb_most" | "stock_lh_yyb_capital" | "stock_lh_yyb_control" => {
            let path = match function {
                "stock_lh_yyb_most" => "tab/sbcs/field/sbcs",
                "stock_lh_yyb_capital" => "tab/zjsl/field/zgczje",
                _ => "tab/btcz/field/xsjs",
            };
            let url = format!(
                "https://data.10jqka.com.cn/ifmarket/lhbyyb/type/1/{path}/sort/desc/page/1/"
            );
            let response = client.get(&url).send().await.map_err(|e| e.to_string())?;
            if !response.status().is_success() {
                return Err(format!("request {url} returned {}", response.status()));
            }
            Some(parse_html_tables(
                &response.text().await.map_err(|e| e.to_string())?,
            )?)
        }
        "stock_fund_flow_individual_ths"
        | "stock_fund_flow_concept_ths"
        | "stock_fund_flow_industry_ths"
        | "stock_fund_flow_big_deal_ths" => {
            let path = match function {
                "stock_fund_flow_individual_ths" => "ggzjl",
                "stock_fund_flow_concept_ths" => "gnzjl",
                "stock_fund_flow_industry_ths" => "hyzjl",
                _ => "ddzz",
            };
            let url = format!("https://data.10jqka.com.cn/funds/{path}/");
            let response = client
                .get(&url)
                .header("Referer", "https://data.10jqka.com.cn/")
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if !response.status().is_success() {
                return Err(format!("request {url} returned {}", response.status()));
            }
            Some(parse_html_tables(
                &response.text().await.map_err(|e| e.to_string())?,
            )?)
        }
        "stock_margin_account_info"
        | "stock_account_statistics_em"
        | "stock_hsgt_fund_flow_summary_em"
        | "stock_hsgt_hist_em"
        | "stock_hsgt_stock_statistics_em"
        | "stock_hsgt_institution_statistics_em"
        | "stock_hsgt_individual_detail_em"
        | "stock_dzjy_sctj"
        | "stock_dzjy_mrmx"
        | "stock_dzjy_detail_em"
        | "stock_dzjy_mrtj"
        | "stock_dzjy_hygtj"
        | "stock_dzjy_hyyybtj"
        | "stock_dzjy_yybph"
        | "stock_lhb_detail_em"
        | "stock_lhb_stock_statistic_em"
        | "stock_lhb_jgmmtj_em"
        | "stock_lhb_jgstatistic_em"
        | "stock_lhb_hyyyb_em"
        | "stock_lhb_yybph_em"
        | "stock_lhb_traderstatistic_em"
        | "stock_lhb_stock_detail_date_em"
        | "stock_lhb_stock_detail_em"
        | "stock_lhb_yyb_detail_em" => unreachable!(),
        _ => return Ok(None),
    };
    Ok(result)
}

fn parse_jsonp_rows(text: &str) -> Result<Value, String> {
    let start = text
        .find('(')
        .ok_or_else(|| "JSONP response has no opening parenthesis".to_string())?;
    let end = text
        .rfind(')')
        .ok_or_else(|| "JSONP response has no closing parenthesis".to_string())?;
    let value: Value = serde_json::from_str(&text[start + 1..end])
        .map_err(|e| format!("parse JSONP response: {e}"))?;
    rows(value)
}

fn parse_html_tables(html: &str) -> Result<Value, String> {
    let document = scraper::Html::parse_document(html);
    let table_selector = scraper::Selector::parse("table").map_err(|e| e.to_string())?;
    let row_selector = scraper::Selector::parse("tr").map_err(|e| e.to_string())?;
    let cell_selector = scraper::Selector::parse("th, td").map_err(|e| e.to_string())?;
    let table = document
        .select(&table_selector)
        .next()
        .ok_or_else(|| "HTML response did not contain a table".to_string())?;
    let mut iter = table.select(&row_selector);
    let headers: Vec<String> = iter
        .next()
        .map(|row| {
            row.select(&cell_selector)
                .map(|cell| cell.text().collect::<String>().trim().to_string())
                .collect()
        })
        .unwrap_or_default();
    if headers.is_empty() {
        return Err("HTML table did not contain a header row".to_string());
    }
    let result = iter
        .map(|row| {
            let values: Vec<String> = row
                .select(&cell_selector)
                .map(|cell| cell.text().collect::<String>().trim().to_string())
                .collect();
            let mut object = Map::new();
            for (index, header) in headers.iter().enumerate() {
                object.insert(
                    header.clone(),
                    values
                        .get(index)
                        .cloned()
                        .map(Value::String)
                        .unwrap_or(Value::Null),
                );
            }
            Value::Object(object)
        })
        .collect();
    Ok(Value::Array(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jsonp_payload_as_rows() {
        assert_eq!(
            parse_jsonp_rows("cb({\"data\":[{\"日期\":\"2024-01-01\"}]})").unwrap(),
            json!([{"日期":"2024-01-01"}])
        );
    }

    #[test]
    fn reports_missing_table_data() {
        assert!(rows(json!({"message": "no rows"})).is_err());
    }
}
