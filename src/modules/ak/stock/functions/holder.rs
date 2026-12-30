use serde_json::{json, Map, Value};

use super::StockParams;

const EM_URL: &str = "https://datacenter-web.eastmoney.com/api/data/v1/get";

fn param<'a>(params: &'a StockParams, name: &str, default: &'a str) -> &'a str {
    params.get(name).map(String::as_str).unwrap_or(default)
}

fn report_date(date: &str) -> String {
    if date.len() == 8 && date.bytes().all(|byte| byte.is_ascii_digit()) {
        format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..])
    } else {
        date.to_string()
    }
}

fn em_params(
    report: &str,
    sort_columns: &str,
    sort_types: &str,
    page_size: usize,
    filter: Option<String>,
) -> Vec<(String, String)> {
    let mut query = vec![
        ("reportName".into(), report.into()),
        ("columns".into(), "ALL".into()),
        ("sortColumns".into(), sort_columns.into()),
        ("sortTypes".into(), sort_types.into()),
        ("pageSize".into(), page_size.to_string()),
        ("pageNumber".into(), "1".into()),
        ("source".into(), "WEB".into()),
        ("client".into(), "WEB".into()),
    ];
    if let Some(filter) = filter.filter(|value| !value.is_empty()) {
        query.push(("filter".into(), filter));
    }
    query
}

async fn get_json(
    client: &reqwest::Client,
    url: &str,
    query: &[(String, String)],
) -> Result<Value, String> {
    client
        .get(url)
        .query(query)
        .send()
        .await
        .map_err(|error| format!("request {url}: {error}"))?
        .error_for_status()
        .map_err(|error| format!("HTTP response from {url}: {error}"))?
        .json::<Value>()
        .await
        .map_err(|error| format!("invalid JSON from {url}: {error}"))
}

async fn report_rows(
    client: &reqwest::Client,
    mut query: Vec<(String, String)>,
) -> Result<Vec<Value>, String> {
    let first = get_json(client, EM_URL, &query).await?;
    let result = first
        .get("result")
        .ok_or_else(|| format!("Eastmoney response omitted result: {first}"))?;
    let pages = result.get("pages").and_then(Value::as_u64).unwrap_or(0);
    if pages > 5000 {
        return Err(format!(
            "Eastmoney result has unreasonable page count: {pages}"
        ));
    }
    let mut rows = Vec::new();
    if let Some(data) = result.get("data").and_then(Value::as_array) {
        rows.extend(data.iter().cloned());
    }
    for page in 2..=pages {
        if let Some((_, value)) = query.iter_mut().find(|(key, _)| key == "pageNumber") {
            *value = page.to_string();
        }
        let response = get_json(client, EM_URL, &query).await?;
        let result = response
            .get("result")
            .ok_or_else(|| format!("Eastmoney response omitted result: {response}"))?;
        if let Some(data) = result.get("data").and_then(Value::as_array) {
            rows.extend(data.iter().cloned());
        }
    }
    Ok(rows)
}

fn project(rows: Vec<Value>, columns: &[(&str, &str)], sequence: Option<&str>) -> Value {
    Value::Array(
        rows.into_iter()
            .enumerate()
            .map(|(index, row)| {
                let mut output = Map::new();
                if let Some(name) = sequence {
                    output.insert(name.to_string(), json!(index + 1));
                }
                for (field, label) in columns {
                    output.insert(
                        (*label).to_string(),
                        row.get(*field).cloned().unwrap_or(Value::Null),
                    );
                }
                Value::Object(output)
            })
            .collect(),
    )
}

async fn em_report(
    client: &reqwest::Client,
    report: &str,
    sort: &str,
    direction: &str,
    filter: Option<String>,
    columns: &[(&str, &str)],
    sequence: Option<&str>,
) -> Result<Value, String> {
    let rows = report_rows(client, em_params(report, sort, direction, 500, filter)).await?;
    Ok(project(rows, columns, sequence))
}

fn data_array(value: &Value, key: &str) -> Result<Vec<Value>, String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .cloned()
        .ok_or_else(|| format!("response omitted array {key}: {value}"))
}

const HOLDING_CHANGE: &[(&str, &str)] = &[
    ("HOLDER_NAME", "股东名称"),
    ("HOLDER_TYPE", "股东类型"),
    ("HOLDER_NUM", "期末持股只数统计-总持有"),
    ("HOLDADD_NUM", "期末持股只数统计-新进"),
    ("HOLDUP_NUM", "期末持股只数统计-增加"),
    ("HOLDUNCHANGED_NUM", "期末持股只数统计-不变"),
    ("HOLDDOWN_NUM", "期末持股只数统计-减少"),
    ("HOLDER_MARKET_CAP", "流通市值统计"),
    ("SEAB_JOIN", "持有个股"),
];

const HOLDING_DETAIL: &[(&str, &str)] = &[
    ("HOLDER_NAME", "股东名称"),
    ("HOLDER_TYPE", "股东类型"),
    ("SECURITY_CODE", "股票代码"),
    ("SECURITY_NAME_ABBR", "股票简称"),
    ("END_DATE", "报告期"),
    ("HOLD_NUM", "期末持股-数量"),
    ("XZCHANGE", "期末持股-数量变化"),
    ("CHANGE_RATIO", "期末持股-数量变化比例"),
    ("HOLDNUM_CHANGE_NAME", "期末持股-持股变动"),
    ("HOLDER_MARKET_CAP", "期末持股-流通市值"),
    ("UPDATE_DATE", "公告日"),
];

const ANALYSE: &[(&str, &str)] = &[
    ("HOLDER_NAME", "股东名称"),
    ("HOLDER_TYPE", "股东类型"),
    ("SECURITY_CODE", "股票代码"),
    ("SECURITY_NAME_ABBR", "股票简称"),
    ("END_DATE", "报告期"),
    ("HOLD_NUM", "期末持股-数量"),
    ("XZCHANGE", "期末持股-数量变化"),
    ("HOLD_RATIO_CHANGE", "期末持股-数量变化比例"),
    ("HOLDNUM_CHANGE_NAME", "期末持股-持股变动"),
    ("HOLDER_MARKET_CAP", "期末持股-流通市值"),
    ("UPDATE_DATE", "公告日"),
    ("D10_ADJCHRATE", "公告日后涨跌幅-10个交易日"),
    ("D30_ADJCHRATE", "公告日后涨跌幅-30个交易日"),
    ("D60_ADJCHRATE", "公告日后涨跌幅-60个交易日"),
];

const COOP: &[(&str, &str)] = &[
    ("HOLDER_NAME", "股东名称"),
    ("HOLDER_TYPE", "股东类型"),
    ("COOPERAT_HOLDER_NAME", "协同股东名称"),
    ("COOPERAT_HOLDER_TYPE", "协同股东类型"),
    ("COOPERAT_NUM", "协同次数"),
    ("PINGJIE", "个股详情"),
];

const PLEDGE_DETAIL: &[(&str, &str)] = &[
    ("SECURITY_CODE", "股票代码"),
    ("SECURITY_NAME_ABBR", "股票简称"),
    ("HOLDER_NAME", "股东名称"),
    ("PF_NUM", "质押股份数量"),
    ("PF_HOLD_RATIO", "占所持股份比例"),
    ("PF_TSR", "占总股本比例"),
    ("PF_ORG", "质押机构"),
    ("CLOSE_PRICE", "最新价"),
    ("CLOSE_FORWARD_ADJPRICE", "质押日收盘价"),
    ("OPENLINE", "预估平仓线"),
    ("PF_START_DATE", "质押开始日期"),
    ("ACTUAL_UNFREEZE_DATE", "质押结束日期"),
    ("UNFREEZE_STATE", "状态"),
    ("NOTICE_DATE", "公告日期"),
];

async fn fund_hold(
    client: &reqwest::Client,
    params: &StockParams,
    detail: bool,
) -> Result<Value, String> {
    let symbol = param(params, "symbol", if detail { "008286" } else { "基金持仓" });
    let date = report_date(param(params, "date", "20260930"));
    if detail {
        let url = "https://datacenter-web.eastmoney.com/api/data/v1/get";
        let filter = format!("(HOLDER_CODE=\"{symbol}\")(REPORT_DATE='{date}')");
        let query: Vec<(String, String)> = vec![
            ("sortColumns".into(), "SECURITY_CODE".into()),
            ("sortTypes".into(), "-1".into()),
            ("pageSize".into(), "500".into()),
            ("pageNumber".into(), "1".into()),
            (
                "reportName".into(),
                "RPT_MAINDATA_MAIN_POSITIONDETAILS".into(),
            ),
            ("columns".into(), "ALL".into()),
            ("quoteColumns".into(), "".into()),
            ("filter".into(), filter),
            ("source".into(), "WEB".into()),
            ("client".into(), "WEB".into()),
        ];
        let response = get_json(client, url, &query).await?;
        let data = response
            .get("result")
            .and_then(|value| value.get("data"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let columns = [
            ("SECURITY_CODE", "股票代码"),
            ("SECURITY_NAME_ABBR", "股票简称"),
            ("HOLD_NUM", "持股数"),
            ("HOLD_VALUE", "持股市值"),
            ("TOTAL_SHARES_RATIO", "占总股本比例"),
            ("FREE_SHARES_RATIO", "占流通股本比例"),
        ];
        return Ok(project(data, &columns, Some("序号")));
    }
    let category = match symbol {
        "基金持仓" => "1",
        "QFII持仓" => "2",
        "社保持仓" => "3",
        "券商持仓" => "4",
        "保险持仓" => "5",
        "信托持仓" => "6",
        _ => return Err(format!("unsupported symbol: {symbol}")),
    };
    let url = "https://data.eastmoney.com/dataapi/zlsj/list";
    let mut query = vec![
        ("date".into(), date),
        ("type".into(), category.into()),
        ("zjc".into(), "0".into()),
        ("sortField".into(), "HOULD_NUM".into()),
        ("sortDirec".into(), "1".into()),
        ("pageNum".into(), "1".into()),
        ("pageSize".into(), "500".into()),
        ("p".into(), "1".into()),
        ("pageNo".into(), "1".into()),
    ];
    let first = get_json(client, url, &query).await?;
    let pages = first.get("pages").and_then(Value::as_u64).unwrap_or(0);
    let mut rows = first
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for page in 2..=pages {
        for key in ["pageNum", "p", "pageNo"] {
            if let Some((_, value)) = query.iter_mut().find(|(name, _)| name == key) {
                *value = page.to_string();
            }
        }
        let response = get_json(client, url, &query).await?;
        rows.extend(data_array(&response, "data")?);
    }
    let columns = [
        ("SECURITY_CODE", "股票代码"),
        ("SECURITY_NAME_ABBR", "股票简称"),
        ("HOULD_NUM", "持有基金家数"),
        ("TOTAL_SHARES", "持股总数"),
        ("HOLD_VALUE", "持股市值"),
        ("HOLDCHA", "持股变化"),
        ("HOLDCHA_NUM", "持股变动数值"),
        ("HOLDCHA_RATIO", "持股变动比例"),
    ];
    Ok(project(rows, &columns, Some("序号")))
}

async fn simple_em(
    client: &reqwest::Client,
    url: &str,
    query: &[(String, String)],
    array_key: &str,
    columns: &[(&str, &str)],
) -> Result<Value, String> {
    let response = get_json(client, url, query).await?;
    Ok(project(
        data_array(&response, array_key)?,
        columns,
        Some("序号"),
    ))
}

pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; actix-ak/1.0)")
        .build()
        .map_err(|error| error.to_string())?;
    let result = match function {
        "stock_report_fund_hold" => fund_hold(&client, params, false).await?,
        "stock_report_fund_hold_detail" => fund_hold(&client, params, true).await?,
        "stock_gddh_em" => {
            let columns = [
                ("SECURITY_CODE", "代码"),
                ("SECURITY_NAME_ABBR", "简称"),
                ("MEETING_TITLE", "股东大会名称"),
                ("START_ADJUST_DATE", "召开开始日"),
                ("EQUITY_RECORD_DATE", "股权登记日"),
                ("ONSITE_RECORD_DATE", "现场登记日"),
                ("WEB_START_DATE", "网络投票时间-开始日"),
                ("WEB_END_DATE", "网络投票时间-结束日"),
                ("DECISION_NOTICE_DATE", "决议公告日"),
                ("NOTICE_DATE", "公告日"),
                ("SERIAL_NUM", "序列号"),
                ("PROPOSAL", "提案"),
            ];
            em_report(
                &client,
                "RPT_GENERALMEETING_DETAIL",
                "NOTICE_DATE",
                "-1",
                Some("(IS_LASTDATE=\"1\")".into()),
                &columns,
                None,
            )
            .await?
        }
        "stock_gdfx_free_holding_statistics_em" | "stock_gdfx_holding_statistics_em" => {
            let date = report_date(param(params, "date", "20260930"));
            let (report, filter) = if function == "stock_gdfx_free_holding_statistics_em" {
                (
                    "RPT_COOPFREEHOLDERS_ANALYSIS",
                    format!("(HOLDNUM_CHANGE_TYPE=\"001\")(END_DATE='{date}')"),
                )
            } else {
                (
                    "RPT_COOPHOLDERS_ANALYSIS",
                    format!("(HOLDNUM_CHANGE_TYPE=\"001\")(END_DATE='{date}')"),
                )
            };
            let columns = [
                ("HOLDER_NAME", "股东名称"),
                ("HOLDER_TYPE", "股东类型"),
                ("STATISTICS_TIMES", "统计次数"),
                ("AVG_CHANGE_10TD", "公告日后涨幅统计-10个交易日-平均涨幅"),
                ("MAX_CHANGE_10TD", "公告日后涨幅统计-10个交易日-最大涨幅"),
                ("MIN_CHANGE_10TD", "公告日后涨幅统计-10个交易日-最小涨幅"),
                ("AVG_CHANGE_30TD", "公告日后涨幅统计-30个交易日-平均涨幅"),
                ("MAX_CHANGE_30TD", "公告日后涨幅统计-30个交易日-最大涨幅"),
                ("MIN_CHANGE_30TD", "公告日后涨幅统计-30个交易日-最小涨幅"),
                ("AVG_CHANGE_60TD", "公告日后涨幅统计-60个交易日-平均涨幅"),
                ("MAX_CHANGE_60TD", "公告日后涨幅统计-60个交易日-最大涨幅"),
                ("MIN_CHANGE_60TD", "公告日后涨幅统计-60个交易日-最小涨幅"),
                ("SEAB_JOIN", "持有个股"),
            ];
            em_report(
                &client,
                report,
                "STATISTICS_TIMES,COOPERATION_HOLDER_MARK",
                "-1,-1",
                Some(filter),
                &columns,
                Some("序号"),
            )
            .await?
        }
        "stock_gdfx_free_holding_change_em" | "stock_gdfx_holding_change_em" => {
            let date = report_date(param(params, "date", "20260930"));
            let report = if function == "stock_gdfx_free_holding_change_em" {
                "RPT_FREEHOLDERS_BASIC_INFO"
            } else {
                "RPT_HOLDERS_BASIC_INFO"
            };
            em_report(
                &client,
                report,
                "HOLDER_NUM,HOLDER_NEW",
                "-1,-1",
                Some(format!("(END_DATE='{date}')")),
                HOLDING_CHANGE,
                Some("序号"),
            )
            .await?
        }
        "stock_gdfx_free_top_10_em" | "stock_gdfx_top_10_em" => {
            let symbol = param(params, "symbol", "sh688686").to_uppercase();
            let date = report_date(param(
                params,
                "date",
                if function == "stock_gdfx_free_top_10_em" {
                    "20240930"
                } else {
                    "20260930"
                },
            ));
            let free = function == "stock_gdfx_free_top_10_em";
            let url = if free {
                "https://emweb.securities.eastmoney.com/PC_HSF10/ShareholderResearch/PageSDLTGD"
            } else {
                "https://emweb.securities.eastmoney.com/PC_HSF10/ShareholderResearch/PageSDGD"
            };
            let query = vec![("code".into(), symbol), ("date".into(), date)];
            let response = get_json(&client, url, &query).await?;
            let key = if free { "sdltgd" } else { "sdgd" };
            let data = response
                .get(key)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let columns: &[(&str, &str)] = if free {
                &[
                    ("HOLDER_NAME", "股东名称"),
                    ("HOLDER_TYPE", "股东性质"),
                    ("SHARES_TYPE", "股份类型"),
                    ("HOLD_NUM", "持股数"),
                    ("FREE_HOLDNUM_RATIO", "占总流通股本持股比例"),
                    ("HOLD_NUM_CHANGE", "增减"),
                    ("CHANGE_RATIO", "变动比率"),
                ]
            } else {
                &[
                    ("HOLDER_NAME", "股东名称"),
                    ("SHARES_TYPE", "股份类型"),
                    ("HOLD_NUM", "持股数"),
                    ("HOLD_NUM_RATIO", "占总股本持股比例"),
                    ("HOLD_NUM_CHANGE", "增减"),
                    ("CHANGE_RATIO", "变动比率"),
                ]
            };
            project(data, columns, Some("名次"))
        }
        "stock_gdfx_free_holding_detail_em" | "stock_gdfx_holding_detail_em" => {
            let date = report_date(param(
                params,
                "date",
                if function == "stock_gdfx_free_holding_detail_em" {
                    "20260930"
                } else {
                    "20230331"
                },
            ));
            let is_free = function == "stock_gdfx_free_holding_detail_em";
            let filter = if is_free {
                format!("(END_DATE='{date}')")
            } else {
                format!(
                    "(HOLDER_NEWTYPE=\"{}\") (HOLDNUM_CHANGE_NAME=\"{}\") (END_DATE='{date}')",
                    param(params, "indicator", "个人"),
                    param(params, "symbol", "新进")
                )
            };
            let fields: &[(&str, &str)] = if is_free {
                HOLDING_DETAIL
            } else {
                &[
                    ("HOLDER_NAME", "股东名称"),
                    ("HOLDER_NEWTYPE", "股东类型"),
                    ("SECURITY_CODE", "股票代码"),
                    ("SECURITY_NAME_ABBR", "股票简称"),
                    ("END_DATE", "报告期"),
                    ("HOLD_NUM", "期末持股-数量"),
                    ("HOLD_NUM_CHANGE", "期末持股-数量变化"),
                    ("HOLD_RATIO_CHANGE", "期末持股-数量变化比例"),
                    ("HOLDNUM_CHANGE_NAME", "期末持股-持股变动"),
                    ("HOLDER_MARKET_CAP", "期末持股-流通市值"),
                    ("NOTICE_DATE", "公告日"),
                    ("RANK", "股东排名"),
                ]
            };
            let (report, sort, direction, size) = if is_free {
                (
                    "RPT_F10_EH_FREEHOLDERS",
                    "UPDATE_DATE,SECURITY_CODE,HOLDER_RANK",
                    "-1,1,1",
                    2000,
                )
            } else {
                (
                    "RPT_DMSK_HOLDERS",
                    "NOTICE_DATE,SECURITY_CODE,RANK",
                    "-1,1,1",
                    50,
                )
            };
            let mut query = em_params(report, sort, direction, size, Some(filter));
            let rows = report_rows(&client, std::mem::take(&mut query)).await?;
            project(rows, fields, Some("序号"))
        }
        "stock_gdfx_free_holding_analyse_em" | "stock_gdfx_holding_analyse_em" => {
            let date = report_date(param(
                params,
                "date",
                if function == "stock_gdfx_free_holding_analyse_em" {
                    "20230930"
                } else {
                    "20230331"
                },
            ));
            let (report, sort, direction, fields): (&str, &str, &str, &[(&str, &str)]) =
                if function == "stock_gdfx_free_holding_analyse_em" {
                    (
                        "RPT_CUSTOM_F10_EH_FREEHOLDERS_JOIN_FREEHOLDER_SHAREANALYSIS",
                        "UPDATE_DATE,SECURITY_CODE,HOLDER_RANK",
                        "-1,1,1",
                        ANALYSE,
                    )
                } else {
                    (
                        "RPT_CUSTOM_DMSK_HOLDERS_JOIN_HOLDER_SHAREANALYSIS",
                        "NOTICE_DATE,SECURITY_CODE,RANK",
                        "-1,1,1",
                        ANALYSE,
                    )
                };
            em_report(
                &client,
                report,
                sort,
                direction,
                Some(format!("(END_DATE='{date}')")),
                fields,
                Some("序号"),
            )
            .await?
        }
        "stock_gdfx_free_holding_teamwork_em" | "stock_gdfx_holding_teamwork_em" => {
            let symbol = param(params, "symbol", "社保");
            let filter = (symbol != "全部").then(|| format!("(HOLDER_TYPE=\"{symbol}\")"));
            let report = if function == "stock_gdfx_free_holding_teamwork_em" {
                "RPT_COOPFREEHOLDER"
            } else {
                "RPT_TENHOLDERS_COOPHOLDERS"
            };
            em_report(
                &client,
                report,
                "COOPERAT_NUM,HOLDER_NEW,COOPERAT_HOLDER_NEW",
                "-1,-1,-1",
                filter,
                COOP,
                Some("序号"),
            )
            .await?
        }
        "stock_zh_a_gdhs" => {
            let symbol = param(params, "symbol", "20230930");
            let latest = symbol == "最新";
            let report = if latest {
                "RPT_HOLDERNUMLATEST"
            } else {
                "RPT_HOLDERNUM_DET"
            };
            let filter = (!latest).then(|| format!("(END_DATE='{}')", report_date(symbol)));
            let columns = [
                ("SECURITY_CODE", "代码"),
                ("SECURITY_NAME_ABBR", "名称"),
                ("f2", "最新价"),
                ("f3", "涨跌幅"),
                ("HOLDER_NUM", "股东户数-本次"),
                ("PRE_HOLDER_NUM", "股东户数-上次"),
                ("HOLDER_NUM_CHANGE", "股东户数-增减"),
                ("HOLDER_NUM_RATIO", "股东户数-增减比例"),
                ("INTERVAL_CHRATE", "区间涨跌幅"),
                ("END_DATE", "股东户数统计截止日-本次"),
                ("PRE_END_DATE", "股东户数统计截止日-上次"),
                ("AVG_MARKET_CAP", "户均持股市值"),
                ("AVG_HOLD_NUM", "户均持股数量"),
                ("TOTAL_MARKET_CAP", "总市值"),
                ("TOTAL_A_SHARES", "总股本"),
                ("HOLD_NOTICE_DATE", "公告日期"),
            ];
            let mut query = em_params(
                report,
                "HOLD_NOTICE_DATE,SECURITY_CODE",
                "-1,-1",
                500,
                filter,
            );
            query.push(("quoteColumns".into(), "f2,f3".into()));
            let response_rows = report_rows(&client, query).await?;
            project(response_rows, &columns, None)
        }
        "stock_zh_a_gdhs_detail_em" => {
            let symbol = param(params, "symbol", "000001");
            let filter = format!("(SECURITY_CODE=\"{symbol}\")");
            let columns = [
                ("END_DATE", "股东户数统计截止日"),
                ("INTERVAL_CHRATE", "区间涨跌幅"),
                ("HOLDER_NUM", "股东户数-本次"),
                ("PRE_HOLDER_NUM", "股东户数-上次"),
                ("HOLDER_NUM_CHANGE", "股东户数-增减"),
                ("HOLDER_NUM_RATIO", "股东户数-增减比例"),
                ("AVG_MARKET_CAP", "户均持股市值"),
                ("AVG_HOLD_NUM", "户均持股数量"),
                ("TOTAL_MARKET_CAP", "总市值"),
                ("TOTAL_A_SHARES", "总股本"),
                ("CHANGE_SHARES", "股本变动"),
                ("CHANGE_REASON", "股本变动原因"),
                ("HOLD_NOTICE_DATE", "股东户数公告日期"),
                ("SECURITY_CODE", "代码"),
                ("SECURITY_NAME_ABBR", "名称"),
            ];
            let rows = report_rows(
                &client,
                em_params("RPT_HOLDERNUM_DET", "END_DATE", "-1", 500, Some(filter)),
            )
            .await?;
            project(rows, &columns, None)
        }
        "stock_ggcg_em" => {
            let symbol = param(params, "symbol", "全部");
            let filter = match symbol {
                "全部" => None,
                "股东增持" => Some("(DIRECTION=\"增持\")".into()),
                "股东减持" => Some("(DIRECTION=\"减持\")".into()),
                _ => return Err(format!("unsupported symbol: {symbol}")),
            };
            let cols = [
                ("SECURITY_CODE", "代码"),
                ("SECURITY_NAME_ABBR", "名称"),
                ("NEWEST_PRICE", "最新价"),
                ("CHANGE_RATE_QUOTES", "涨跌幅"),
                ("HOLDER_NAME", "股东名称"),
                ("DIRECTION", "持股变动信息-增减"),
                ("CHANGE_SHARES", "持股变动信息-变动数量"),
                ("CHANGE_RATIO", "持股变动信息-占总股本比例"),
                ("FREE_RATIO", "持股变动信息-占流通股比例"),
                ("HOLD_NUM", "变动后持股情况-持股总数"),
                ("HOLD_RATIO", "变动后持股情况-占总股本比例"),
                ("FREE_HOLD_NUM", "变动后持股情况-持流通股数"),
                ("FREE_HOLD_RATIO", "变动后持股情况-占流通股比例"),
                ("START_DATE", "变动开始日"),
                ("END_DATE", "变动截止日"),
                ("NOTICE_DATE", "公告日"),
            ];
            em_report(
                &client,
                "RPT_SHARE_HOLDER_INCREASE",
                "END_DATE,SECURITY_CODE,EITIME",
                "-1,-1,-1",
                filter,
                &cols,
                None,
            )
            .await?
        }
        "stock_gpzy_profile_em" => {
            let cols = [
                ("TRADE_DATE", "交易日期"),
                ("PM_RATIO", "A股质押总比例"),
                ("PLEDGE_CO_NUM", "质押公司数量"),
                ("DAILY_STATISTICS", "质押笔数"),
                ("TOTAL_PLEDGED_SHARES", "质押总股数"),
                ("PLEDGE_MARKET_VALUE", "质押总市值"),
                ("CSI_300_INDEX", "沪深300指数"),
                ("CSI_300_CHG", "涨跌幅"),
            ];
            em_report(
                &client,
                "RPT_CSDC_STATISTICS",
                "TRADE_DATE",
                "-1",
                None,
                &cols,
                None,
            )
            .await?
        }
        "stock_gpzy_pledge_ratio_em" => {
            let date = report_date(param(params, "date", "20240906"));
            let cols = [
                ("SECURITY_CODE", "股票代码"),
                ("SECURITY_NAME_ABBR", "股票简称"),
                ("TRADE_DATE", "交易日期"),
                ("INDUSTRY", "所属行业"),
                ("PLEDGE_RATIO", "质押比例"),
                ("REPURCHASE_BALANCE", "质押股数"),
                ("PLEDGE_MARKET_CAP", "质押市值"),
                ("PLEDGE_DEAL_NUM", "质押笔数"),
                ("REPURCHASE_UNLIMITED_BALANCE", "无限售股质押数"),
                ("REPURCHASE_LIMITED_BALANCE", "限售股质押数"),
                ("Y1_CLOSE_ADJCHRATE", "近一年涨跌幅"),
                ("INDUSTRY_CODE", "所属行业代码"),
            ];
            em_report(
                &client,
                "RPT_CSDC_LIST",
                "PLEDGE_RATIO",
                "-1",
                Some(format!("(TRADE_DATE='{date}')")),
                &cols,
                Some("序号"),
            )
            .await?
        }
        "stock_gpzy_pledge_ratio_detail_em" | "stock_gpzy_individual_pledge_ratio_detail_em" => {
            let filter = if function == "stock_gpzy_individual_pledge_ratio_detail_em" {
                let symbol = params
                    .get("symbol")
                    .ok_or("stock_gpzy_individual_pledge_ratio_detail_em requires symbol")?;
                Some(format!("(SECURITY_CODE=\"{symbol}\")"))
            } else {
                None
            };
            em_report(
                &client,
                "RPTA_APP_ACCUMDETAILS",
                "NOTICE_DATE",
                "-1",
                filter,
                PLEDGE_DETAIL,
                Some("序号"),
            )
            .await?
        }
        "stock_gpzy_distribute_statistics_company_em"
        | "stock_gpzy_distribute_statistics_bank_em" => {
            let filter = if function == "stock_gpzy_distribute_statistics_company_em" {
                "(PFORG_TYPE=\"证券Ⅱ\")"
            } else {
                "(PFORG_TYPE=\"银行Ⅱ\")"
            };
            let cols = [
                ("SECURITY_NAME_ABBR", "质押机构"),
                ("ORG_NUM", "质押公司数量"),
                ("PLEDGE_DEAL_NUM", "质押笔数"),
                ("PLEDGE_NUM", "质押数量"),
                ("WARNING_STATE_1_RATE", "未达预警线比例"),
                ("WARNING_STATE_2_RATE", "达到预警线未达平仓线比例"),
                ("WARNING_STATE_3_RATE", "达到平仓线比例"),
            ];
            em_report(
                &client,
                "RPT_GDZY_ZYJG_SUM",
                "ORG_NUM",
                "-1",
                Some(filter.into()),
                &cols,
                Some("序号"),
            )
            .await?
        }
        "stock_gpzy_industry_data_em" => {
            let cols = [
                ("INDUSTRY", "行业"),
                ("AVERAGE_PLEDGE_RATIO", "平均质押比例"),
                ("ORG_NUM", "公司家数"),
                ("PLEDGE_TOTAL_NUM", "质押总笔数"),
                ("TOTAL_PLEDGE_SHARES", "质押总股本"),
                ("PLEDGE_TOTAL_MARKETCAP", "最新质押市值"),
                ("TRADE_DATE", "统计时间"),
            ];
            em_report(
                &client,
                "RPT_CSDC_INDUSTRY_STATISTICS",
                "AVERAGE_PLEDGE_RATIO",
                "-1",
                None,
                &cols,
                Some("序号"),
            )
            .await?
        }
        "stock_jgdy_tj_em" | "stock_jgdy_detail_em" => {
            let date = report_date(param(
                params,
                "date",
                if function == "stock_jgdy_tj_em" {
                    "20261101"
                } else {
                    "20261118"
                },
            ));
            let detail = function == "stock_jgdy_detail_em";
            let cols: &[(&str, &str)] = if detail {
                &[
                    ("SECURITY_CODE", "代码"),
                    ("SECURITY_NAME_ABBR", "名称"),
                    ("CLOSE_PRICE", "最新价"),
                    ("CHANGE_RATE", "涨跌幅"),
                    ("RECEIVE_OBJECT", "调研机构"),
                    ("ORG_TYPE", "机构类型"),
                    ("INVESTIGATORS", "调研人员"),
                    ("RECEIVE_WAY_EXPLAIN", "接待方式"),
                    ("RECEPTIONIST", "接待人员"),
                    ("RECEIVE_PLACE", "接待地点"),
                    ("RECEIVE_START_DATE", "调研日期"),
                    ("NOTICE_DATE", "公告日期"),
                ]
            } else {
                &[
                    ("SECURITY_CODE", "代码"),
                    ("SECURITY_NAME_ABBR", "名称"),
                    ("CLOSE_PRICE", "最新价"),
                    ("CHANGE_RATE", "涨跌幅"),
                    ("SUM", "接待机构数量"),
                    ("RECEIVE_WAY", "接待方式"),
                    ("RECEPTIONIST", "接待人员"),
                    ("RECEIVE_PLACE", "接待地点"),
                    ("RECEIVE_START_DATE", "接待日期"),
                    ("NOTICE_DATE", "公告日期"),
                ]
            };
            let (report, filter, sort) = if detail {
                (
                    "RPT_ORG_SURVEY",
                    format!("(IS_SOURCE=\"1\")(RECEIVE_START_DATE>'{date}')"),
                    "NOTICE_DATE,RECEIVE_START_DATE,SECURITY_CODE,NUMBERNEW",
                )
            } else {
                (
                    "RPT_ORG_SURVEYNEW",
                    format!("(NUMBERNEW=\"1\")(IS_SOURCE=\"1\")(NOTICE_DATE>'{date}')"),
                    "NOTICE_DATE,SUM,RECEIVE_START_DATE,SECURITY_CODE",
                )
            };
            em_report(
                &client,
                report,
                sort,
                "-1,-1,-1,1",
                Some(filter),
                cols,
                Some("序号"),
            )
            .await?
        }
        "stock_yzxdr_em" => {
            let date = report_date(param(params, "date", "20240930"));
            let url = "https://datacenter.eastmoney.com/api/data/get";
            let query: Vec<(String, String)> = vec![
                ("type".into(), "RPTA_WEB_YZXDRINDEX".into()),
                ("sty".into(), "ALL".into()),
                ("source".into(), "WEB".into()),
                ("p".into(), "1".into()),
                ("ps".into(), "500".into()),
                ("st".into(), "noticedate".into()),
                ("sr".into(), "-1".into()),
                ("filter".into(), format!("(enddate='{date}')")),
                ("var".into(), "mwUyirVm".into()),
                ("rt".into(), "53575609".into()),
            ];
            let response = client
                .get(url)
                .query(&query)
                .send()
                .await
                .map_err(|error| error.to_string())?
                .error_for_status()
                .map_err(|error| error.to_string())?
                .text()
                .await
                .map_err(|error| error.to_string())?;
            let start = response
                .find('{')
                .ok_or_else(|| "Eastmoney JSONP omitted object".to_string())?;
            let end = response
                .rfind('}')
                .ok_or_else(|| "Eastmoney JSONP omitted closing object".to_string())?;
            let response: Value = serde_json::from_str(&response[start..=end])
                .map_err(|error| format!("invalid Eastmoney JSONP: {error}"))?;
            let rows = response
                .get("result")
                .and_then(|r| r.get("data"))
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let cols = [
                ("SCODE", "股票代码"),
                ("SNAME", "股票简称"),
                ("HOLDER", "一致行动人"),
                ("RANK", "股东排名"),
                ("HOLDNUM", "持股数量"),
                ("HOLDPRO", "持股比例"),
                ("CHANGENUM", "持股数量变动"),
                ("INDUSTRY", "行业"),
                ("NOTICEDATE", "公告日期"),
            ];
            project(rows, &cols, Some("序号"))
        }
        "stock_gpzy_pledge_ratio_chinaclear" => chinaclear(&client, params).await?,
        "stock_institute_hold" => institute_hold(&client, param(params, "symbol", "20051")).await?,
        "stock_institute_hold_detail" => {
            institute_hold_detail(
                &client,
                param(params, "symbol", "600433"),
                param(params, "quarter", "20201"),
            )
            .await?
        }
        _ => return Ok(None),
    };
    Ok(Some(result))
}

async fn institute_hold(client: &reqwest::Client, symbol: &str) -> Result<Value, String> {
    let url = "https://vip.stock.finance.sina.com.cn/q/go.php/vComStockHold/kind/jgcg/index.phtml";
    let mut parts = symbol.chars().collect::<Vec<_>>();
    if parts.is_empty() {
        return Err("stock_institute_hold requires a report quarter".into());
    }
    let quarter = parts.pop().unwrap().to_string();
    let report_date = parts.into_iter().collect::<String>();
    let response = client
        .get(url)
        .query(&[
            ("p", "1"),
            ("num", "10000"),
            ("reportdate", report_date.as_str()),
            ("quarter", quarter.as_str()),
        ])
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    let bytes = response.bytes().await.map_err(|error| error.to_string())?;
    let html = encoding_rs::GBK.decode(&bytes).0;
    let document = scraper::Html::parse_document(&html);
    let selector = scraper::Selector::parse("table tr").map_err(|error| error.to_string())?;
    let cell_selector = scraper::Selector::parse("th, td").map_err(|error| error.to_string())?;
    let mut rows = Vec::new();
    for row in document.select(&selector).skip(1) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|cell| cell.text().collect::<String>().trim().to_string())
            .collect();
        if cells.len() < 7 {
            continue;
        }
        let mut object = Map::new();
        for (i, label) in [
            "证券代码",
            "证券简称",
            "机构数",
            "机构数变化",
            "持股比例",
            "持股比例增幅",
            "占流通股比例",
            "占流通股比例增幅",
        ]
        .iter()
        .enumerate()
        {
            if let Some(value) = cells.get(i) {
                object.insert((*label).into(), Value::String(value.clone()));
            }
        }
        if let Some(code) = object.get("证券代码").and_then(Value::as_str) {
            object.insert("证券代码".into(), json!(format!("{:0>6}", code)));
        }
        rows.push(Value::Object(object));
    }
    Ok(Value::Array(rows))
}

async fn institute_hold_detail(
    client: &reqwest::Client,
    symbol: &str,
    quarter: &str,
) -> Result<Value, String> {
    let url = "https://vip.stock.finance.sina.com.cn/q/api/jsonp.php/var%20details=/ComStockHoldService.getJGCGDetail";
    let response = client
        .get(url)
        .query(&[("symbol", symbol), ("quarter", quarter)])
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?;
    let text = response.text().await.map_err(|error| error.to_string())?;
    let start = text
        .find('{')
        .ok_or_else(|| "Sina response missing JSON object".to_string())?;
    let end = text
        .rfind('}')
        .ok_or_else(|| "Sina response missing JSON end".to_string())?;
    let data: Value = serde_json::from_str(&text[start..=end])
        .map_err(|error| format!("invalid Sina JSONP: {error}"))?;
    let mut rows = Vec::new();
    if let Some(groups) = data.get("data").and_then(Value::as_object) {
        for (kind, group) in groups {
            if let Some(entries) = group.as_object() {
                for (key, item) in entries {
                    if key == "total" {
                        continue;
                    }
                    let mut row = Map::new();
                    let institution_type = key.split('_').next().unwrap_or(kind);
                    row.insert(
                        "持股机构类型".into(),
                        json!(institution_type
                            .replace("fund", "基金")
                            .replace("socialSecurity", "全国社保")
                            .replace("qfii", "QFII")
                            .replace("insurance", "保险")),
                    );
                    let labels = [
                        "持股机构代码",
                        "持股机构简称",
                        "持股机构全称",
                        "持股数",
                        "最新持股数",
                        "持股比例",
                        "最新持股比例",
                        "占流通股比例",
                        "最新占流通股比例",
                        "持股比例增幅",
                        "占流通股比例增幅",
                    ];
                    for (index, label) in labels.iter().enumerate() {
                        let key = index.to_string();
                        let value = item
                            .get(key.as_str())
                            .or_else(|| item.as_array().and_then(|values| values.get(index)));
                        if let Some(value) = value {
                            row.insert((*label).into(), value.clone());
                        }
                    }
                    rows.push(Value::Object(row));
                }
            }
        }
    }
    Ok(Value::Array(rows))
}

async fn chinaclear(client: &reqwest::Client, params: &StockParams) -> Result<Value, String> {
    let supplied_date = param(params, "date", "");
    let date = if supplied_date.is_empty() {
        let today = chrono::Local::now().date_naive();
        let mut found = None;
        for offset in 0..15 {
            let candidate = (today - chrono::Duration::days(offset))
                .format("%Y%m%d")
                .to_string();
            let response = chinaclear_query(client, &candidate).await?;
            if response.get("rtnCode").and_then(Value::as_str) == Some("0000") {
                found = Some(candidate);
                break;
            }
        }
        found.ok_or("ChinaClear has no stock-pledge data in the last 15 days")?
    } else {
        supplied_date.to_string()
    };
    if date.len() != 8
        || !date.bytes().all(|byte| byte.is_ascii_digit())
        || date.as_str() < "20180309"
    {
        return Err(format!(
            "invalid ChinaClear date: {date}; expected YYYYMMDD on/after 20180309"
        ));
    }
    let value_date = format!("{}.{}.{}", &date[..4], &date[4..6], &date[6..]);
    let query = chinaclear_query(client, &date).await?;
    if query.get("rtnCode").and_then(Value::as_str) != Some("0000") {
        return Err(format!("no ChinaClear pledge data for {date}: {query}"));
    }
    let bytes = client
        .get("https://biz.chinaclear.cn/gpzy/exportStockPledgeInfoFile")
        .query(&[("queryDate", value_date.as_str()), ("type", "proportion")])
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/142.0.0.0 Safari/537.36")
        .header("Referer", "https://biz.chinaclear.cn/gpzy/helloGpzy")
        .header("Origin", "https://biz.chinaclear.cn")
        .header("Content-Type", "application/json;charset=utf-8")
        .header("X-Requested-With", "XMLHttpRequest")
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .bytes()
        .await
        .map_err(|error| error.to_string())?;
    parse_chinaclear_excel(&bytes)
}

async fn chinaclear_query(client: &reqwest::Client, date: &str) -> Result<Value, String> {
    let value_date = format!("{}.{}.{}", &date[..4], &date[4..6], &date[6..]);
    client
        .post("https://biz.chinaclear.cn/gpzy/queryInfo")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/142.0.0.0 Safari/537.36")
        .header("Referer", "https://biz.chinaclear.cn/gpzy/helloGpzy")
        .header("Origin", "https://biz.chinaclear.cn")
        .header("Content-Type", "application/json;charset=utf-8")
        .header("X-Requested-With", "XMLHttpRequest")
        .json(&json!({"queryDate": value_date, "secCode": ""}))
        .send()
        .await
        .map_err(|error| error.to_string())?
        .error_for_status()
        .map_err(|error| error.to_string())?
        .json::<Value>()
        .await
        .map_err(|error| error.to_string())
}

fn parse_chinaclear_excel(bytes: &[u8]) -> Result<Value, String> {
    use calamine::{Reader, Xlsx};
    use std::io::Cursor;
    let mut workbook: Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(bytes))
        .map_err(|error| format!("invalid ChinaClear xlsx: {error}"))?;
    let sheet = workbook
        .worksheet_range_at(0)
        .ok_or("ChinaClear workbook has no sheets")?
        .map_err(|error| format!("invalid ChinaClear worksheet: {error}"))?;
    let mut rows = Vec::new();
    for cells in sheet.rows().skip(2) {
        if cells.len() < 8 {
            continue;
        }
        let code = cells[1].to_string();
        if code.trim().is_empty() {
            continue;
        }
        let mut item = Map::new();
        item.insert("序号".into(), json!(rows.len() + 1));
        item.insert("统计日期".into(), json!(cells[0].to_string()));
        item.insert("股票代码".into(), json!(code));
        item.insert("股票简称".into(), json!(cells[2].to_string()));
        for (i, name) in [
            "质押笔数",
            "无限售股份质押数量",
            "有限售股份质押数量",
            "A股总股本",
            "质押比例",
        ]
        .iter()
        .enumerate()
        {
            item.insert((*name).into(), json!(cells[i + 3].to_string()));
        }
        rows.push(Value::Object(item));
    }
    Ok(Value::Array(rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_aliases_and_sequence_numbers() {
        let rows = vec![json!({"CODE": "000001"}), json!({"CODE": "000002"})];
        let result = project(rows, &[("CODE", "股票代码")], Some("序号"));
        assert_eq!(result[0]["序号"], 1);
        assert_eq!(result[1]["股票代码"], "000002");
    }

    #[test]
    fn converts_compact_report_date() {
        assert_eq!(report_date("20260930"), "2026-09-30");
        assert_eq!(report_date("bad"), "bad");
    }
}
