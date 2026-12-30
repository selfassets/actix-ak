use serde_json::{json, Map, Value};
use std::io::Cursor;

use super::StockParams;
use calamine::Reader;

const EM_URL: &str = "https://datacenter-web.eastmoney.com/api/data/v1/get";
const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

fn arg(params: &StockParams, name: &str, default: &str) -> String {
    params
        .get(name)
        .filter(|value| !value.is_empty())
        .cloned()
        .unwrap_or_else(|| default.to_owned())
}

fn dashed_date(date: &str) -> String {
    if date.len() == 8 {
        format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..])
    } else {
        date.to_owned()
    }
}

fn rows_from_json(value: &Value) -> Vec<Value> {
    let rows = value
        .pointer("/result/data")
        .or_else(|| value.pointer("/data"))
        .or_else(|| value.pointer("/result/records"))
        .or_else(|| value.pointer("/records"));
    match rows {
        Some(Value::Array(rows)) => rows.clone(),
        _ => Vec::new(),
    }
}

fn jsonp_value(text: &str) -> Result<Value, String> {
    if let Ok(value) = serde_json::from_str(text) {
        return Ok(value);
    }
    let start = text
        .find('{')
        .ok_or_else(|| "响应中未找到 JSON 对象".to_owned())?;
    let end = text
        .rfind('}')
        .filter(|end| *end >= start)
        .ok_or_else(|| "响应中的 JSON 对象不完整".to_owned())?;
    serde_json::from_str(&text[start..=end]).map_err(|error| error.to_string())
}

async fn get_text(
    client: &reqwest::Client,
    url: &str,
    query: &[(String, String)],
) -> Result<String, String> {
    let response = client
        .get(url)
        .query(query)
        .header("User-Agent", UA)
        .send()
        .await
        .map_err(|error| format!("GET {url}: {error}"))?
        .error_for_status()
        .map_err(|error| format!("GET {url}: {error}"))?;
    response
        .text()
        .await
        .map_err(|error| format!("读取 {url} 响应失败: {error}"))
}

async fn post_form_text(
    client: &reqwest::Client,
    url: &str,
    form: &[(String, String)],
) -> Result<String, String> {
    let response = client
        .post(url)
        .form(form)
        .header("User-Agent", UA)
        .send()
        .await
        .map_err(|error| format!("POST {url}: {error}"))?
        .error_for_status()
        .map_err(|error| format!("POST {url}: {error}"))?;
    response
        .text()
        .await
        .map_err(|error| format!("读取 {url} 响应失败: {error}"))
}

async fn get_json(
    client: &reqwest::Client,
    url: &str,
    query: &[(String, String)],
) -> Result<Value, String> {
    let text = get_text(client, url, query).await?;
    jsonp_value(&text).map_err(|error| format!("解析 {url} JSON 失败: {error}"))
}

fn pairs(items: &[(&str, String)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect()
}

fn xlsx_rows(bytes: &[u8]) -> Result<Vec<Value>, String> {
    let mut workbook: calamine::Xlsx<_> = calamine::Reader::new(Cursor::new(bytes))
        .map_err(|error| format!("解析深交所工作簿失败: {error}"))?;
    let range = workbook
        .worksheet_range_at(0)
        .ok_or_else(|| "深交所工作簿没有工作表".to_owned())?
        .map_err(|error| error.to_string())?;
    let mut lines = range.rows();
    let headers: Vec<String> = lines
        .next()
        .unwrap_or(&[])
        .iter()
        .map(|cell| cell.to_string())
        .collect();
    Ok(lines
        .map(|line| {
            let mut object = Map::new();
            for (index, cell) in line.iter().enumerate() {
                if let Some(name) = headers.get(index) {
                    object.insert(name.clone(), json!(cell.to_string()));
                }
            }
            Value::Object(object)
        })
        .collect())
}

async fn em_rows(
    client: &reqwest::Client,
    report: &str,
    sort_columns: &str,
    sort_types: &str,
    page_size: &str,
    filter: Option<&str>,
    columns: &str,
) -> Result<Vec<Value>, String> {
    let mut query = vec![
        ("reportName".to_owned(), report.to_owned()),
        ("sortColumns".to_owned(), sort_columns.to_owned()),
        ("sortTypes".to_owned(), sort_types.to_owned()),
        ("pageSize".to_owned(), page_size.to_owned()),
        ("pageNumber".to_owned(), "1".to_owned()),
        ("columns".to_owned(), columns.to_owned()),
        ("source".to_owned(), "WEB".to_owned()),
        ("client".to_owned(), "WEB".to_owned()),
    ];
    if let Some(filter) = filter {
        query.push(("filter".to_owned(), filter.to_owned()));
    }
    let first = get_json(client, EM_URL, &query).await?;
    let pages = first
        .pointer("/result/pages")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .clamp(1, 200);
    let mut result = rows_from_json(&first);
    for page in 2..=pages {
        if let Some((_, value)) = query.iter_mut().find(|(key, _)| key == "pageNumber") {
            *value = page.to_string();
        }
        let response = get_json(client, EM_URL, &query).await?;
        result.extend(rows_from_json(&response));
    }
    Ok(result)
}

fn rename_rows(rows: Vec<Value>, mappings: &[(&str, &str)], numbered: bool) -> Vec<Value> {
    rows.into_iter()
        .enumerate()
        .map(|(index, row)| {
            let mut output = Map::new();
            if numbered {
                output.insert("序号".to_owned(), json!(index + 1));
            }
            if let Some(fields) = row.as_object() {
                for (key, value) in fields {
                    let name = mappings
                        .iter()
                        .find(|(source, _)| *source == key)
                        .map(|(_, destination)| *destination)
                        .unwrap_or(key);
                    if name != "-" && name != "_" {
                        output.insert(name.to_owned(), value.clone());
                    }
                }
            }
            Value::Object(output)
        })
        .collect()
}

fn em_ipo_columns() -> &'static str {
    "SECURITY_CODE,STATE,REG_ADDRESS,INFO_CODE,CSRC_INDUSTRY,ACCEPT_DATE,DECLARE_ORG,PREDICT_LISTING_MARKET,LAW_FIRM,ACCOUNT_FIRM,ORG_CODE,UPDATE_DATE,RECOMMEND_ORG,IS_REGISTRATION"
}

fn register_rows(rows: Vec<Value>) -> Vec<Value> {
    let mut output = rename_rows(
        rows,
        &[
            ("DECLARE_ORG", "企业名称"),
            ("STATE", "最新状态"),
            ("REG_ADDRESS", "注册地"),
            ("CSRC_INDUSTRY", "行业"),
            ("RECOMMEND_ORG", "保荐机构"),
            ("LAW_FIRM", "律师事务所"),
            ("ACCOUNT_FIRM", "会计师事务所"),
            ("UPDATE_DATE", "更新日期"),
            ("ACCEPT_DATE", "受理日期"),
            ("PREDICT_LISTING_MARKET", "拟上市地点"),
            ("INFO_CODE", "招股说明书"),
        ],
        true,
    );
    for row in &mut output {
        if let Some(code) = row.get("招股说明书").and_then(Value::as_str) {
            row["招股说明书"] = json!(format!("https://pdf.dfcfw.com/pdf/H2_{code}_1.pdf"));
        }
    }
    output
}

fn html_table_rows(html: &str, table_index: usize) -> Result<Vec<Value>, String> {
    let document = scraper::Html::parse_document(html);
    let table_selector = scraper::Selector::parse("table").map_err(|error| error.to_string())?;
    let row_selector = scraper::Selector::parse("tr").map_err(|error| error.to_string())?;
    let cell_selector = scraper::Selector::parse("th, td").map_err(|error| error.to_string())?;
    let tables: Vec<_> = document.select(&table_selector).collect();
    let table = tables
        .get(table_index)
        .ok_or_else(|| format!("HTML 中没有第 {} 个表格", table_index + 1))?;
    let mut headers: Vec<String> = Vec::new();
    let mut result = Vec::new();
    for row in table.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|cell| cell.text().collect::<String>().trim().to_owned())
            .collect();
        if cells.is_empty() {
            continue;
        }
        if headers.is_empty()
            && row
                .select(&cell_selector)
                .any(|cell| cell.value().name() == "th")
        {
            headers = cells;
            continue;
        }
        if headers.is_empty() {
            headers = (0..cells.len())
                .map(|index| format!("列{}", index + 1))
                .collect();
        }
        let mut object = Map::new();
        for (index, value) in cells.iter().enumerate() {
            if let Some(header) = headers.get(index) {
                object.insert(header.clone(), json!(value));
            }
        }
        if !object.is_empty() {
            result.push(Value::Object(object));
        }
    }
    Ok(result)
}

async fn html_table(
    client: &reqwest::Client,
    url: &str,
    index: usize,
    query: &[(String, String)],
) -> Result<Vec<Value>, String> {
    let html = get_text(client, url, query).await?;
    html_table_rows(&html, index).map_err(|error| format!("解析 {url} 表格失败: {error}"))
}

fn fields_mapping() -> &'static [(&'static str, &'static str)] {
    &[
        ("SECURITY_CODE", "股票代码"),
        ("SECURITY_NAME_ABBR", "股票简称"),
        ("SECURITY_NAME", "股票简称"),
        ("SECUCODE", "带市场标识股票代码"),
        ("ISSUE_PRICE", "发行价格"),
        ("LATELY_PRICE", "最新价"),
        ("NEW_PRICE", "最新价"),
        ("APPLY_DATE", "申购日期"),
        ("LISTING_DATE", "上市日期"),
        ("ISSUE_NUM", "发行总数"),
        ("ONLINE_ISSUE_NUM", "网上发行"),
        ("ONLINE_ISSUE_LWR", "中签率"),
        ("ISSUE_PE_RATIO", "发行市盈率"),
        ("INDUSTRY_PE_RATIO", "行业市盈率"),
        ("ISSUE_DATE", "发行日期"),
        ("INFO_CODE", "招股说明书"),
        ("APPLY_CODE", "申购代码"),
        ("TRADE_MARKET", "交易所"),
        ("MARKET_TYPE", "板块"),
        ("TOP_APPLY_MARKETCAP", "顶格申购需配市值"),
        ("ONLINE_APPLY_UPPER", "申购上限"),
        ("BALLOT_NUM_DATE", "中签号公布日"),
        ("BALLOT_PAY_DATE", "中签缴款日期"),
        ("AFTER_ISSUE_PE", "发行市盈率"),
        ("INDUSTRY_PE_NEW", "行业市盈率"),
        ("INITIAL_MULTIPLE", "询价累计报价倍数"),
        ("OFFLINE_EP_OBJECT", "配售对象报价家数"),
        ("CONTINUOUS_1WORD_NUM", "连续一字板数量"),
        ("TOTAL_CHANGE", "涨幅"),
        ("PROFIT", "每中一签获利"),
        ("REPORT_DATE", "报告期"),
        ("BONUS_RATIO", "送转股份-送转总比例"),
        ("BONUS_RATIO_SEND", "送转股份-送股比例"),
        ("TRANSFER_RATIO", "送转股份-转股比例"),
        ("DIVIDEND_RATIO", "现金分红-现金分红比例"),
        ("DIVIDEND_YIELD", "现金分红-股息率"),
        ("EPSJB", "每股收益"),
        ("BPS", "每股净资产"),
        ("CAPITAL_RESERVE", "每股公积金"),
        ("UNASSIGN_PROFIT", "每股未分配利润"),
        ("PARENT_NETPROFIT", "净利润同比增长"),
        ("TOTAL_SHARES", "总股本"),
        ("PLAN_PROGRESS", "方案进度"),
        ("PREPLAN_NOTICE_DATE", "预案公告日"),
        ("LATEST_NOTICE_DATE", "最新公告日期"),
        ("PLAN_NOTICE_DATE", "业绩披露日期"),
        ("ISSUE_LISTING_DATE", "增发上市日期"),
        ("TRADE_DATE", "交易日"),
        ("SECURITYSHORTNAME", "股票简称"),
        ("DIM_SCODE", "股票代码"),
        ("FREE_DATE", "解禁时间"),
        ("CURRENT_FREE_SHARES", "实际解禁数量"),
        ("ABLE_FREE_SHARES", "解禁数量"),
        ("LIFT_MARKET_CAP", "实际解禁市值"),
        ("FREE_RATIO", "占流通市值比例"),
        ("FREE_SHARES_TYPE", "限售股类型"),
        ("NEW", "解禁前一交易日收盘价"),
        ("B20_ADJCHRATE", "解禁前20日涨跌幅"),
        ("A20_ADJCHRATE", "解禁后20日涨跌幅"),
        ("STATE", "最新状态"),
        ("DECLARE_ORG", "企业名称"),
        ("REG_ADDRESS", "注册地"),
        ("CSRC_INDUSTRY", "行业"),
        ("RECOMMEND_ORG", "保荐机构"),
        ("LAW_FIRM", "律师事务所"),
        ("ACCOUNT_FIRM", "会计师事务所"),
        ("UPDATE_DATE", "更新日期"),
        ("ACCEPT_DATE", "受理日期"),
        ("PREDICT_LISTING_MARKET", "拟上市地点"),
        ("EVENT_TYPE", "事件类型"),
        ("EVENT_CONTENT", "具体事项"),
        ("SECURITY_NAME_ABBR", "简称"),
        ("ISSUE_NUM", "发行数量(股)"),
        ("REVIEW_DATE", "上会日期"),
        ("REVIEW_STATE", "审核状态"),
        ("ORG_NAME", "企业名称"),
    ]
}

async fn baidu_calendar(
    client: &reqwest::Client,
    function: &str,
    params: &StockParams,
) -> Result<Vec<Value>, String> {
    let date = arg(params, "date", "20251126");
    let category = match function {
        "stock_calendar_suspend_baidu" => "notify_suspend",
        "stock_calendar_dividend_baidu" => "notify_divide",
        _ => "report_time",
    };
    let query = pairs(&[
        ("start_date", dashed_date(&date)),
        ("end_date", dashed_date(&date)),
        ("pn", "0".to_owned()),
        ("rn", "100".to_owned()),
        ("cate", category.to_owned()),
        ("finClientType", "pc".to_owned()),
    ]);
    let url = "https://finance.pae.baidu.com/sapi/v1/financecalendar";
    let cookie = match params.get("cookie").filter(|cookie| !cookie.is_empty()) {
        Some(cookie) => cookie.clone(),
        None => acquire_baidu_cookie(client).await?,
    };
    let response = client
        .get(url)
        .query(&query)
        .header("Accept", "application/vnd.finance-web.v1+json")
        .header("Referer", "https://finance.baidu.com/")
        .header("User-Agent", UA)
        .header("Cookie", cookie)
        .send()
        .await
        .map_err(|error| format!("GET {url}: {error}"))?
        .error_for_status()
        .map_err(|error| format!("GET {url}: {error}"))?
        .json::<Value>()
        .await
        .map_err(|error| format!("解析 {url} JSON 失败: {error}"))?;
    let target_date = dashed_date(&date);
    let list = response
        .pointer("/Result/calendarInfo")
        .and_then(Value::as_array)
        .and_then(|dates| {
            dates
                .iter()
                .find(|item| item.get("date") == Some(&json!(target_date)))
        })
        .and_then(|item| item.get("list"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(rename_rows(
        list,
        match function {
            "stock_calendar_suspend_baidu" => &[
                ("code", "股票代码"),
                ("name", "股票简称"),
                ("exchange", "交易所代码"),
                ("start", "停牌时间"),
                ("end", "复牌时间"),
                ("reason", "停牌事项说明"),
                ("date", "公告日期"),
            ],
            "stock_calendar_dividend_baidu" => &[
                ("code", "股票代码"),
                ("name", "股票简称"),
                ("exchange", "交易所"),
                ("diviDate", "除权日"),
                ("date", "报告期"),
                ("diviCash", "分红"),
                ("shareDivide", "送股"),
                ("transfer", "转增"),
                ("physical", "实物"),
            ],
            _ => &[
                ("code", "股票代码"),
                ("name", "股票简称"),
                ("exchange", "交易所"),
                ("reportType", "财报类型"),
                ("time", "发布时间"),
                ("marketValue", "市值"),
                ("date", "发布日期"),
            ],
        },
        false,
    ))
}

fn response_cookies(headers: &reqwest::header::HeaderMap) -> Vec<String> {
    headers
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .filter_map(|header| header.to_str().ok())
        .filter_map(|header| header.split(';').next())
        .filter(|cookie| cookie.contains('='))
        .map(str::to_owned)
        .collect()
}

async fn acquire_baidu_cookie(client: &reqwest::Client) -> Result<String, String> {
    let home = client
        .get("https://finance.baidu.com/calendar")
        .header("User-Agent", UA)
        .send()
        .await
        .map_err(|error| format!("获取百度财经日历 Cookie 失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("获取百度财经日历 Cookie 失败: {error}"))?;
    let mut cookie_parts = response_cookies(home.headers());
    let html = home
        .text()
        .await
        .map_err(|error| format!("读取百度财经日历页面失败: {error}"))?;
    for required in ["BAIDUID", "BAIDUID_BFESS"] {
        if !cookie_parts
            .iter()
            .any(|cookie| cookie.starts_with(&format!("{required}=")))
        {
            return Err(format!("百度日历页面没有返回 {required} Cookie"));
        }
    }

    let pattern =
        regex::Regex::new(r#"(?://hm\.baidu\.com/hm\.js\?\w+|https://hm\.baidu\.com/hm\.js\?\w+)"#)
            .map_err(|error| error.to_string())?;
    let analytics_url = pattern
        .find(&html)
        .map(|found| {
            let value = found.as_str();
            if value.starts_with("//") {
                format!("https:{value}")
            } else {
                value.to_owned()
            }
        })
        .ok_or_else(|| "百度财经日历页面未包含 hm.js 地址".to_owned())?;
    let analytics = client
        .get(&analytics_url)
        .header("User-Agent", UA)
        .header("Cookie", cookie_parts.join("; "))
        .send()
        .await
        .map_err(|error| format!("获取百度统计 Cookie 失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("获取百度统计 Cookie 失败: {error}"))?;
    cookie_parts.extend(response_cookies(analytics.headers()));
    for required in ["HMACCOUNT", "HMACCOUNT_BFESS"] {
        if !cookie_parts
            .iter()
            .any(|cookie| cookie.starts_with(&format!("{required}=")))
        {
            return Err(format!("百度统计脚本没有返回 {required} Cookie"));
        }
    }
    Ok(cookie_parts.join("; "))
}

async fn stock_info_sh(client: &reqwest::Client, symbol: &str) -> Result<Vec<Value>, String> {
    let stock_type = match symbol {
        "主板A股" => "1",
        "主板B股" => "2",
        "科创板" => "8",
        _ => return Err(format!("不支持的 symbol: {symbol}")),
    };
    let query = pairs(&[
        ("STOCK_TYPE", stock_type.to_owned()),
        ("REG_PROVINCE", "".to_owned()),
        ("CSRC_CODE", "".to_owned()),
        ("STOCK_CODE", "".to_owned()),
        ("sqlId", "COMMON_SSE_CP_GPJCTPZ_GPLB_GP_L".to_owned()),
        ("COMPANY_STATUS", "2,4,5,7,8".to_owned()),
        ("type", "inParams".to_owned()),
        ("isPagination", "true".to_owned()),
        ("pageHelp.cacheSize", "1".to_owned()),
        ("pageHelp.beginPage", "1".to_owned()),
        ("pageHelp.pageSize", "10000".to_owned()),
        ("pageHelp.pageNo", "1".to_owned()),
        ("pageHelp.endPage", "1".to_owned()),
    ]);
    let value = get_json(
        client,
        "https://query.sse.com.cn/sseQuery/commonQuery.do",
        &query,
    )
    .await?;
    let rows = value
        .get("result")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(rename_rows(
        rows,
        &[
            ("A_STOCK_CODE", "证券代码"),
            ("B_STOCK_CODE", "证券代码"),
            ("SEC_NAME_CN", "证券简称"),
            ("SEC_NAME_FULL", "证券全称"),
            ("COMPANY_ABBR", "公司简称"),
            ("FULL_NAME", "公司全称"),
            ("LIST_DATE", "上市日期"),
        ],
        false,
    ))
}

async fn stock_info_bj(client: &reqwest::Client) -> Result<Vec<Value>, String> {
    let mut form = pairs(&[
        ("page", "0".to_owned()),
        ("typejb", "T".to_owned()),
        ("xxfcbj[]", "2".to_owned()),
        ("xxzqdm", "".to_owned()),
        ("sortfield", "xxzqdm".to_owned()),
        ("sorttype", "asc".to_owned()),
    ]);
    let mut content = Vec::new();
    let first = post_form_text(
        client,
        "https://www.bse.cn/nqxxController/nqxxCnzq.do",
        &form,
    )
    .await?;
    let parse_page = |text: &str| -> Result<Value, String> {
        let start = text
            .find('[')
            .ok_or_else(|| "北交所响应中没有 JSON 数组".to_owned())?;
        let end = text
            .rfind(']')
            .filter(|end| *end >= start)
            .ok_or_else(|| "北交所响应中的 JSON 数组不完整".to_owned())?;
        serde_json::from_str(&text[start..=end])
            .map_err(|error| format!("解析北交所 JSON 失败: {error}"))
    };
    let first_value = parse_page(&first)?;
    let pages = first_value
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item.get("totalPages"))
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .clamp(1, 200);
    if let Some(rows) = first_value
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item.get("content"))
        .and_then(Value::as_array)
    {
        content.extend(rows.iter().cloned());
    }
    for page in 1..pages {
        if let Some((_, value)) = form.iter_mut().find(|(key, _)| key == "page") {
            *value = page.to_string();
        }
        let text = post_form_text(
            client,
            "https://www.bse.cn/nqxxController/nqxxCnzq.do",
            &form,
        )
        .await?;
        let value = parse_page(&text)?;
        if let Some(rows) = value
            .as_array()
            .and_then(|items| items.first())
            .and_then(|item| item.get("content"))
            .and_then(Value::as_array)
        {
            content.extend(rows.iter().cloned());
        }
    }
    Ok(rename_rows(
        content,
        &[
            ("fxssrq", "上市日期"),
            ("xxfxsgb", "流通股本"),
            ("xxhyzl", "所属行业"),
            ("xxjsrq", "报告日期"),
            ("xxssdq", "地区"),
            ("xxzbqs", "券商"),
            ("xxzgb", "总股本"),
            ("xxzqdm", "证券代码"),
            ("xxzqjc", "证券简称"),
        ],
        false,
    ))
}

async fn em_register(client: &reqwest::Client, function: &str) -> Result<Vec<Value>, String> {
    let filter = match function {
        "stock_register_kcb" => Some("(PREDICT_LISTING_MARKET=\"科创板\")"),
        "stock_register_cyb" => Some("(PREDICT_LISTING_MARKET=\"创业板\")"),
        "stock_register_bj" => Some("(PREDICT_LISTING_MARKET=\"北交所\")"),
        "stock_register_sh" => Some("(PREDICT_LISTING_MARKET=\"沪主板\")"),
        "stock_register_sz" => Some("(PREDICT_LISTING_MARKET=\"深主板\")"),
        "stock_register_db" => Some("(ORG_TYPE_CODE=\"03\")"),
        _ => None,
    };
    if function == "stock_register_db" {
        let rows = em_rows(
            client,
            "RPT_KCB_IPO",
            "NOTICE_DATE,SECURITY_CODE",
            "-1,-1",
            "500",
            Some("(ORG_TYPE_CODE=\"03\")"),
            "KCB_LB",
        )
        .await?;
        return Ok(rename_rows(
            rows,
            &[
                ("ORG_NAME", "企业名称"),
                ("SECURITY_CODE", "证券代码"),
                ("SECURITY_NAME_ABBR", "证券简称"),
                ("BUSINESS_SCOPE", "经营范围"),
                ("YEAR_1Y", "最近年度"),
                ("OPERATE_INCOME_1Y", "最近一年营业收入"),
                ("NETPROFIT_1Y", "最近一年净利润"),
                ("ACCUM_NETPROFIT_2Y", "最近两年累计净利润"),
                ("ACCUM_OPERATEINCOME_3Y", "最近三年累计营业收入"),
                ("ACCUM_RESEARCH_3Y", "最近三年累计研发投入"),
                ("RESEARCH_RATIO_3Y", "最近三年研发投入占比"),
                ("ACCUM_CASHFLOW_3Y", "最近三年累计经营现金流"),
                ("ZSZ", "总市值"),
            ],
            true,
        ));
    }
    let rows = em_rows(
        client,
        "RPT_IPO_INFOALLNEW",
        "UPDATE_DATE,ORG_CODE",
        "-1,-1",
        "500",
        filter,
        em_ipo_columns(),
    )
    .await?;
    Ok(register_rows(rows))
}

async fn eastmoney_stock_info(
    client: &reqwest::Client,
    function: &str,
    params: &StockParams,
) -> Result<Vec<Value>, String> {
    match function {
        "stock_dxsyl_em" => {
            let rows = em_rows(
                client,
                "RPTA_APP_IPOAPPLY",
                "LISTING_DATE,SECURITY_CODE",
                "-1,-1",
                "5000",
                Some("(APPLY_DATE>'2010-01-01')"),
                "ALL",
            )
            .await?;
            Ok(rename_rows(rows, fields_mapping(), true))
        }
        "stock_xgsglb_em" => {
            let symbol = arg(params, "symbol", "全部股票");
            let filter = match symbol.as_str() {
                "全部股票" => "(APPLY_DATE>'2010-01-01')",
                "沪市主板" => "(APPLY_DATE>'2010-01-01')(SECURITY_TYPE_CODE in (\"058001001\",\"058001008\"))(TRADE_MARKET_CODE in (\"069001001001\",\"069001001003\",\"069001001006\"))",
                "科创板" => "(APPLY_DATE>'2010-01-01')(SECURITY_TYPE_CODE in (\"058001001\",\"058001008\"))(TRADE_MARKET_CODE=\"069001001006\")",
                "深市主板" => "(APPLY_DATE>'2010-01-01')(SECURITY_TYPE_CODE=\"058001001\")(TRADE_MARKET_CODE in (\"069001002001\",\"069001002002\",\"069001002003\",\"069001002005\"))",
                "创业板" => "(APPLY_DATE>'2010-01-01')(SECURITY_TYPE_CODE=\"058001001\")(TRADE_MARKET_CODE=\"069001002002\")",
                "北交所" => "(APPLY_DATE>'2010-01-01')",
                _ => return Err(format!("不支持的 symbol: {symbol}")),
            };
            let report = if symbol == "北交所" {
                "RPT_NEEQ_ISSUEINFO_LIST"
            } else {
                "RPTA_APP_IPOAPPLY"
            };
            let rows = em_rows(
                client,
                report,
                "APPLY_DATE,SECURITY_CODE",
                "-1,-1",
                "5000",
                Some(filter),
                "ALL",
            )
            .await?;
            Ok(rename_rows(rows, fields_mapping(), true))
        }
        "stock_fhps_em" | "stock_fhps_detail_em" => {
            let date = arg(params, "date", "20231231");
            let code = arg(params, "symbol", "300073");
            let filter = if function == "stock_fhps_em" {
                format!("(REPORT_DATE='{}')", dashed_date(&date))
            } else {
                format!("(SECURITY_CODE=\"{code}\")")
            };
            let rows = em_rows(
                client,
                "RPT_SHAREBONUS_DET",
                if function == "stock_fhps_em" {
                    "PLAN_NOTICE_DATE"
                } else {
                    "REPORT_DATE"
                },
                "-1",
                "500",
                Some(&filter),
                "ALL",
            )
            .await?;
            Ok(rename_rows(rows, fields_mapping(), false))
        }
        "stock_ipo_declare_em" => {
            let rows = em_rows(
                client,
                "RPT_IPO_DECORGNEWEST",
                "END_DATE,SECURITY_CODE",
                "-1,-1",
                "500",
                None,
                "DECLARE_ORG,STATE,REG_ADDRESS,RECOMMEND_ORG,LAW_FIRM,ACCOUNT_FIRM,IS_SUBMIT,PREDICT_LISTING_MARKET,END_DATE,INFO_CODE,SECURITY_CODE,ORG_CODE,IS_REGISTER,STATE_CODE,DERIVE_SECURITY_CODE,ORG_CODE_OLD,IS_STATE",
            )
            .await?;
            Ok(rename_rows(
                rows,
                &[
                    ("DECLARE_ORG", "企业名称"),
                    ("STATE", "最新状态"),
                    ("REG_ADDRESS", "注册地"),
                    ("RECOMMEND_ORG", "保荐机构"),
                    ("LAW_FIRM", "律师事务所"),
                    ("ACCOUNT_FIRM", "会计师事务所"),
                    ("PREDICT_LISTING_MARKET", "拟上市地点"),
                    ("END_DATE", "更新日期"),
                ],
                true,
            ))
        }
        "stock_ipo_review_em" | "stock_ipo_tutor_em" => {
            let is_review = function == "stock_ipo_review_em";
            let (report, sort, columns) = if is_review {
                ("RPT_IPO_REVIEW", "REVIEW_DATE,ORG_CODE", "ALL")
            } else {
                (
                    "RPT_IPO_TUTRECORD",
                    "RECORD_DATE,TUTOR_OBJECT",
                    "TUTOR_OBJECT,ORG_CODE,TUTOR_ORG_CODE,TUTOR_ORG,TUTOR_PROCESS_STATE,REPORT_TYPE,DISPATCH_ORG,REPORT_TITLE,RECORD_DATE",
                )
            };
            let rows = em_rows(client, report, sort, "-1,-1", "500", None, columns).await?;
            Ok(rename_rows(
                rows,
                if is_review {
                    &[
                        ("ORG_NAME", "企业名称"),
                        ("SECURITY_NAME_ABBR", "股票简称"),
                        ("SECURITY_CODE", "股票代码"),
                        ("TRADE_MARKET", "上市板块"),
                        ("REVIEW_DATE", "上会日期"),
                        ("REVIEW_STATE", "审核状态"),
                        ("REVIEW_MEMBER", "发审委委员"),
                        ("LEAD_UNDERWRITER", "主承销商"),
                        ("ISSUE_NUM", "发行数量(股)"),
                        ("FINANCE_AMT_UPPER", "拟融资额(元)"),
                        ("NOTICE_DATE", "公告日期"),
                        ("LISTING_DATE", "上市日期"),
                    ]
                } else {
                    &[
                        ("TUTOR_OBJECT", "企业名称"),
                        ("TUTOR_ORG", "辅导机构"),
                        ("TUTOR_PROCESS_STATE", "辅导状态"),
                        ("REPORT_TYPE", "报告类型"),
                        ("DISPATCH_ORG", "派出机构"),
                        ("REPORT_TITLE", "报告标题"),
                        ("RECORD_DATE", "备案日期"),
                    ]
                },
                true,
            ))
        }
        "stock_register_all_em"
        | "stock_register_kcb"
        | "stock_register_cyb"
        | "stock_register_bj"
        | "stock_register_sh"
        | "stock_register_sz"
        | "stock_register_db" => em_register(client, function).await,
        "stock_repurchase_em" => {
            let rows = em_rows(
                client,
                "RPTA_WEB_GETHGLIST_NEW",
                "UPD,DIM_DATE,DIM_SCODE",
                "-1,-1,-1",
                "500",
                None,
                "ALL",
            )
            .await?;
            Ok(rename_rows(
                rows,
                &[
                    ("DIM_SCODE", "股票代码"),
                    ("SECURITYSHORTNAME", "股票简称"),
                    ("NEWPRICE", "最新价"),
                    ("REPURPRICECAP", "计划回购价格区间"),
                    ("REPURNUMLOWER", "计划回购数量区间-下限"),
                    ("REPURNUMCAP", "计划回购数量区间-上限"),
                    ("ZSZXX", "占公告前一日总股本比例-下限"),
                    ("ZSZSX", "占公告前一日总股本比例-上限"),
                    ("JEXX", "计划回购金额区间-下限"),
                    ("JESX", "计划回购金额区间-上限"),
                    ("DIM_TRADEDATE", "回购起始时间"),
                    ("REPURPROGRESS", "实施进度"),
                    ("REPURPRICELOWER1", "已回购股份价格区间-下限"),
                    ("REPURPRICECAP1", "已回购股份价格区间-上限"),
                    ("REPURNUM", "已回购股份数量"),
                    ("REPURAMOUNT", "已回购金额"),
                    ("UPDATEDATE", "最新公告日期"),
                ],
                true,
            ))
        }
        "stock_tfp_em" => {
            let date = dashed_date(&arg(params, "date", "20240426"));
            let filter = format!("(MARKET=\"全部\")(DATETIME='{date}')");
            let rows = em_rows(
                client,
                "RPT_CUSTOM_SUSPEND_DATA_INTERFACE",
                "SUSPEND_START_DATE",
                "-1",
                "500",
                Some(&filter),
                "ALL",
            )
            .await?;
            Ok(rename_rows(rows, fields_mapping(), true))
        }
        "stock_qbzf_em" => {
            let rows = em_rows(
                client,
                "RPT_SEO_DETAIL",
                "ISSUE_DATE",
                "-1",
                "500",
                None,
                "ALL",
            )
            .await?;
            Ok(rename_rows(
                rows,
                &[
                    ("SECURITY_CODE", "股票代码"),
                    ("SECURITY_NAME_ABBR", "股票简称"),
                    ("CORRECODE", "增发代码"),
                    ("SEO_TYPE", "发行方式"),
                    ("ISSUE_NUM", "发行总数"),
                    ("ONLINE_ISSUE_NUM", "网上发行"),
                    ("ISSUE_PRICE", "发行价格"),
                    ("NEW_PRICE", "最新价"),
                    ("ISSUE_DATE", "发行日期"),
                    ("ISSUE_LISTING_DATE", "增发上市日期"),
                    ("LOCKIN_PERIOD", "锁定期"),
                ],
                false,
            ))
        }
        "stock_pg_em" => {
            let rows = em_rows(
                client,
                "RPT_IPO_ALLOTMENT",
                "EQUITY_RECORD_DATE",
                "-1",
                "50000",
                None,
                "ALL",
            )
            .await?;
            Ok(rename_rows(rows, fields_mapping(), false))
        }
        "stock_restricted_release_summary_em" => {
            let symbol = arg(params, "symbol", "全部股票");
            let index = match symbol.as_str() {
                "全部股票" => "000300",
                "沪市A股" => "000001",
                "科创板" => "000688",
                "深市A股" | "创业板" => "399001",
                "京市A股" => "999999",
                _ => return Err(format!("不支持的 symbol: {symbol}")),
            };
            let start = dashed_date(&arg(params, "start_date", "20261006"));
            let end = dashed_date(&arg(params, "end_date", "20261113"));
            let filter =
                format!("(INDEX_CODE=\"{index}\")(FREE_DATE>='{start}')(FREE_DATE<='{end}')");
            let rows = em_rows(
                client,
                "RPT_LIFTDAY_STA",
                "FREE_DATE",
                "1",
                "500",
                Some(&filter),
                "ALL",
            )
            .await?;
            Ok(rename_rows(
                rows,
                &[
                    ("FREE_DATE", "解禁时间"),
                    ("LIFT_ORG_NUM", "当日解禁股票家数"),
                    ("LIFT_NUM", "实际解禁数量"),
                    ("MARKET_CAP", "实际解禁市值"),
                    ("INDEX_PRICE", "沪深300指数"),
                    ("CHANGE_RATE", "沪深300指数涨跌幅"),
                    ("PLAN_LIFT_NUM", "解禁数量"),
                ],
                true,
            ))
        }
        "stock_restricted_release_detail_em" => {
            let start = dashed_date(&arg(params, "start_date", "20221202"));
            let end = dashed_date(&arg(params, "end_date", "20241202"));
            let filter = format!("(FREE_DATE>='{start}')(FREE_DATE<='{end}')");
            let rows = em_rows(
                client,
                "RPT_LIFT_STAGE",
                "FREE_DATE,CURRENT_FREE_SHARES",
                "1,1",
                "500",
                Some(&filter),
                "SECURITY_CODE,SECURITY_NAME_ABBR,FREE_DATE,CURRENT_FREE_SHARES,ABLE_FREE_SHARES,LIFT_MARKET_CAP,FREE_RATIO,NEW,B20_ADJCHRATE,A20_ADJCHRATE,FREE_SHARES_TYPE,TOTAL_RATIO,NON_FREE_SHARES,BATCH_HOLDER_NUM",
            )
            .await?;
            Ok(rename_rows(rows, fields_mapping(), true))
        }
        "stock_restricted_release_queue_em" => {
            let symbol = arg(params, "symbol", "600000");
            let filter = format!("(SECURITY_CODE=\"{symbol}\")");
            let rows = em_rows(
                client,
                "RPT_LIFT_STAGE",
                "FREE_DATE",
                "-1",
                "500",
                Some(&filter),
                "SECURITY_CODE,SECURITY_NAME_ABBR,FREE_DATE,CURRENT_FREE_SHARES,ABLE_FREE_SHARES,LIFT_MARKET_CAP,FREE_RATIO,NEW,B20_ADJCHRATE,A20_ADJCHRATE,FREE_SHARES_TYPE,TOTAL_RATIO,NON_FREE_SHARES,BATCH_HOLDER_NUM",
            )
            .await?;
            Ok(rename_rows(rows, fields_mapping(), true))
        }
        "stock_restricted_release_stockholder_em" => {
            let symbol = arg(params, "symbol", "600000");
            let date = dashed_date(&arg(params, "date", "20200904"));
            let filter = format!("(SECURITY_CODE=\"{symbol}\")(FREE_DATE='{date}')");
            let rows = em_rows(
                client,
                "RPT_LIFT_GD",
                "ADD_LISTING_SHARES",
                "-1",
                "500",
                Some(&filter),
                "LIMITED_HOLDER_NAME,ADD_LISTING_SHARES,ACTUAL_LISTED_SHARES,ADD_LISTING_CAP,LOCK_MONTH,RESIDUAL_LIMITED_SHARES,FREE_SHARES_TYPE,PLAN_FEATURE",
            )
            .await?;
            Ok(rename_rows(
                rows,
                &[
                    ("LIMITED_HOLDER_NAME", "股东名称"),
                    ("ADD_LISTING_SHARES", "解禁数量"),
                    ("ACTUAL_LISTED_SHARES", "实际解禁数量"),
                    ("ADD_LISTING_CAP", "解禁市值"),
                    ("LOCK_MONTH", "锁定期"),
                    ("RESIDUAL_LIMITED_SHARES", "剩余未解禁数量"),
                    ("FREE_SHARES_TYPE", "限售股类型"),
                    ("PLAN_FEATURE", "进度"),
                ],
                true,
            ))
        }
        _ => Ok(Vec::new()),
    }
}

async fn finance_sina(
    client: &reqwest::Client,
    function: &str,
    params: &StockParams,
) -> Result<Vec<Value>, String> {
    let symbol = arg(
        params,
        "symbol",
        match function {
            "stock_financial_report_sina" => "sh600600",
            "stock_financial_abstract" | "stock_financial_analysis_indicator" => "600004",
            "stock_history_dividend_detail" => "000002",
            "stock_add_stock" => "688166",
            "stock_restricted_release_queue_sina" | "stock_circulate_stock_holder" => "600000",
            _ => "600004",
        },
    );
    match function {
        "stock_financial_report_sina" | "stock_financial_abstract" => {
            let source = if function == "stock_financial_abstract" {
                "gjzb"
            } else {
                match arg(params, "indicator", "资产负债表").as_str() {
                    "资产负债表" => "fzb",
                    "利润表" => "lrb",
                    "现金流量表" => "llb",
                    _ => return Err("indicator 必须为资产负债表、利润表或现金流量表".to_owned()),
                }
            };
            let paper_code = if function == "stock_financial_abstract" {
                format!("sh{symbol}")
            } else {
                symbol
            };
            let query = pairs(&[
                ("paperCode", paper_code),
                ("source", source.to_owned()),
                ("type", "0".to_owned()),
                ("page", "1".to_owned()),
                ("num", "1000".to_owned()),
            ]);
            let value = get_json(
                client,
                "https://quotes.sina.cn/cn/api/openapi.php/CompanyFinanceService.getFinanceReport2022",
                &query,
            )
            .await?;
            let data = value
                .pointer("/result/data")
                .cloned()
                .unwrap_or(Value::Null);
            let reports = data.get("report_list").and_then(Value::as_object);
            let mut result = Vec::new();
            if let Some(reports) = reports {
                for (date, report) in reports {
                    let items = report
                        .get("data")
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    let mut row = Map::new();
                    row.insert("报告日".to_owned(), json!(date));
                    for item in items {
                        if let (Some(key), Some(value)) = (
                            item.get("item_title").and_then(Value::as_str),
                            item.get("item_value"),
                        ) {
                            row.insert(key.to_owned(), value.clone());
                        }
                    }
                    result.push(Value::Object(row));
                }
            }
            Ok(result)
        }
        "stock_financial_analysis_indicator_em" => {
            let indicator = arg(params, "indicator", "按报告期");
            let (url, query) = if indicator == "按报告期" {
                (
                    "https://datacenter.eastmoney.com/securities/api/data/get",
                    pairs(&[
                        ("type", "RPT_F10_FINANCE_MAINFINADATA".to_owned()),
                        ("sty", "APP_F10_MAINFINADATA".to_owned()),
                        ("quoteColumns", "".to_owned()),
                        ("filter", format!("(SECUCODE=\"{symbol}\")")),
                        ("p", "1".to_owned()),
                        ("ps", "200".to_owned()),
                        ("sr", "-1".to_owned()),
                        ("st", "REPORT_DATE".to_owned()),
                        ("source", "HSF10".to_owned()),
                        ("client", "PC".to_owned()),
                    ]),
                )
            } else {
                (
                    "https://datacenter.eastmoney.com/securities/api/data/v1/get",
                    pairs(&[
                        ("reportName", "RPT_F10_QTR_MAINFINADATA".to_owned()),
                        ("columns", "ALL".to_owned()),
                        ("quoteColumns", "".to_owned()),
                        ("filter", format!("(SECUCODE=\"{symbol}\")")),
                        ("pageNumber", "1".to_owned()),
                        ("pageSize", "200".to_owned()),
                        ("sortTypes", "-1".to_owned()),
                        ("sortColumns", "REPORT_DATE".to_owned()),
                        ("source", "HSF10".to_owned()),
                        ("client", "PC".to_owned()),
                    ]),
                )
            };
            let value = get_json(client, url, &query).await?;
            Ok(rows_from_json(&value))
        }
        "stock_financial_analysis_indicator" => {
            let year = arg(params, "start_year", "1900");
            let url = format!("https://money.finance.sina.com.cn/corp/go.php/vFD_FinancialGuideLine/stockid/{symbol}/ctrl/{year}/displaytype/4.phtml");
            html_table(client, &url, 12, &[]).await
        }
        "stock_history_dividend" => html_table(
            client,
            "https://vip.stock.finance.sina.com.cn/q/go.php/vInvestConsult/kind/lsfh/index.phtml",
            0,
            &pairs(&[("p", "1".to_owned()), ("num", "50000".to_owned())]),
        )
        .await,
        "stock_history_dividend_detail" => {
            let indicator = arg(params, "indicator", "分红");
            let date = arg(params, "date", "");
            if !date.is_empty() {
                return html_table(
                    client,
                    "https://vip.stock.finance.sina.com.cn/corp/view/vISSUE_ShareBonusDetail.php",
                    12,
                    &pairs(&[
                        ("stockid", symbol),
                        ("type", "1".to_owned()),
                        ("end_date", date),
                    ]),
                )
                .await;
            }
            let index = if indicator == "分红" { 12 } else { 13 };
            let url = format!("https://vip.stock.finance.sina.com.cn/corp/go.php/vISSUE_ShareBonus/stockid/{symbol}.phtml");
            html_table(client, &url, index, &[]).await
        }
        "stock_ipo_info" | "stock_add_stock" => {
            let kind = if function == "stock_ipo_info" {
                "vISSUE_NewStock"
            } else {
                "vISSUE_AddStock"
            };
            let url = format!(
                "https://vip.stock.finance.sina.com.cn/corp/go.php/{kind}/stockid/{symbol}.phtml"
            );
            html_table(client, &url, 12, &[]).await
        }
        "stock_restricted_release_queue_sina" => {
            let url = format!("https://vip.stock.finance.sina.com.cn/q/go.php/vInvestConsult/kind/xsjj/index.phtml?symbol={symbol}");
            html_table(client, &url, 0, &[]).await
        }
        "stock_circulate_stock_holder" => {
            let url = format!("https://vip.stock.finance.sina.com.cn/corp/go.php/vCI_CirculateStockHolder/stockid/{symbol}.phtml");
            html_table(client, &url, 13, &[]).await
        }
        "stock_fund_stock_holder" => {
            let url = format!("https://vip.stock.finance.sina.com.cn/corp/go.php/vCI_FundStockHolder/stockid/{symbol}.phtml");
            html_table(client, &url, 13, &[]).await
        }
        "stock_main_stock_holder" => {
            let url = format!("https://vip.stock.finance.sina.com.cn/corp/go.php/vCI_StockHolder/stockid/{symbol}.phtml");
            html_table(client, &url, 13, &[]).await
        }
        _ => Ok(Vec::new()),
    }
}

async fn stock_info_other(
    client: &reqwest::Client,
    function: &str,
    params: &StockParams,
) -> Result<Vec<Value>, String> {
    match function {
        "stock_info_sh_name_code" => stock_info_sh(client, &arg(params, "symbol", "主板A股")).await,
        "stock_info_sh_delist" => {
            let symbol = arg(params, "symbol", "全部");
            let types = match symbol.as_str() {
                "全部" => "1,2,8",
                "沪市" => "1,2",
                "科创板" => "8",
                _ => return Err(format!("不支持的 symbol: {symbol}")),
            };
            let query = pairs(&[
                ("sqlId", "COMMON_SSE_CP_GPJCTPZ_GPLB_GP_L".to_owned()),
                ("isPagination", "true".to_owned()),
                ("STOCK_CODE", "".to_owned()),
                ("CSRC_CODE", "".to_owned()),
                ("REG_PROVINCE", "".to_owned()),
                ("STOCK_TYPE", types.to_owned()),
                ("COMPANY_STATUS", "3".to_owned()),
                ("type", "inParams".to_owned()),
                ("pageHelp.cacheSize", "1".to_owned()),
                ("pageHelp.beginPage", "1".to_owned()),
                ("pageHelp.pageSize", "500".to_owned()),
                ("pageHelp.pageNo", "1".to_owned()),
                ("pageHelp.endPage", "1".to_owned()),
            ]);
            let value = get_json(client, "https://query.sse.com.cn/commonQuery.do", &query).await?;
            let rows = value
                .get("result")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            Ok(rename_rows(
                rows,
                &[
                    ("COMPANY_ABBR", "公司简称"),
                    ("DELIST_DATE", "暂停上市日期"),
                    ("LIST_DATE", "上市日期"),
                    ("COMPANY_CODE", "公司代码"),
                ],
                false,
            ))
        }
        "stock_info_bj_name_code" => stock_info_bj(client).await,
        "stock_info_change_name" => {
            let symbol = arg(params, "symbol", "000503");
            let url = format!("https://vip.stock.finance.sina.com.cn/corp/go.php/vCI_CorpInfo/stockid/{symbol}.phtml");
            html_table(client, &url, 3, &[]).await
        }
        "stock_info_a_code_name" => {
            let sh = stock_info_sh(client, "主板A股").await?;
            let kcb = stock_info_sh(client, "科创板").await?;
            let mut rows = sh;
            rows.extend(kcb);
            let query = pairs(&[
                ("SHOWTYPE", "xlsx".to_owned()),
                ("CATALOGID", "1110".to_owned()),
                ("TABKEY", "tab1".to_owned()),
                ("random", "0.6935816432433362".to_owned()),
            ]);
            let response = client
                .get("https://www.szse.cn/api/report/ShowReport")
                .query(&query)
                .header("User-Agent", UA)
                .send()
                .await
                .map_err(|error| error.to_string())?
                .error_for_status()
                .map_err(|error| error.to_string())?;
            let bytes = response.bytes().await.map_err(|error| error.to_string())?;
            let sz_rows = xlsx_rows(&bytes)?;
            rows.extend(rename_rows(
                sz_rows,
                &[("A股代码", "证券代码"), ("A股简称", "证券简称")],
                false,
            ));

            rows.extend(stock_info_bj(client).await?);
            let mut merged = Vec::new();
            for mut row in rows {
                if let Some(object) = row.as_object_mut() {
                    if let Some(code) = object.remove("证券代码") {
                        object.insert("code".to_owned(), code);
                    }
                    if let Some(name) = object.remove("证券简称") {
                        object.insert("name".to_owned(), name);
                    }
                    merged.push(row);
                }
            }
            Ok(merged)
        }
        "stock_info_sz_name_code" | "stock_info_sz_delist" | "stock_info_sz_change_name" => {
            let (catalog, tab) = match function {
                "stock_info_sz_name_code" => {
                    let symbol = arg(params, "symbol", "A股列表");
                    let tab = match symbol.as_str() {
                        "A股列表" => "tab1",
                        "B股列表" => "tab2",
                        "CDR列表" => "tab3",
                        "AB股列表" => "tab4",
                        _ => return Err(format!("不支持的 symbol: {symbol}")),
                    };
                    ("1110", tab)
                }
                "stock_info_sz_delist" => {
                    let tab = match arg(params, "symbol", "终止上市公司").as_str() {
                        "暂停上市公司" => "tab1",
                        "终止上市公司" => "tab2",
                        symbol => return Err(format!("不支持的 symbol: {symbol}")),
                    };
                    ("1793_ssgs", tab)
                }
                _ => {
                    let tab = match arg(params, "symbol", "全称变更").as_str() {
                        "全称变更" => "tab1",
                        "简称变更" => "tab2",
                        symbol => return Err(format!("不支持的 symbol: {symbol}")),
                    };
                    ("SSGSGMXX", tab)
                }
            };
            let query = pairs(&[
                ("SHOWTYPE", "xlsx".to_owned()),
                ("CATALOGID", catalog.to_owned()),
                ("TABKEY", tab.to_owned()),
                ("random", "0.6935816432433362".to_owned()),
            ]);
            let response = client
                .get("https://www.szse.cn/api/report/ShowReport")
                .query(&query)
                .header("User-Agent", UA)
                .send()
                .await
                .map_err(|error| error.to_string())?
                .error_for_status()
                .map_err(|error| error.to_string())?;
            let bytes = response.bytes().await.map_err(|error| error.to_string())?;
            xlsx_rows(&bytes)
        }
        _ => Ok(Vec::new()),
    }
}

async fn ths_or_cninfo(
    client: &reqwest::Client,
    function: &str,
    params: &StockParams,
) -> Result<Vec<Value>, String> {
    match function {
        "stock_ipo_ths" | "stock_ipo_hk_ths" => {
            let path = if function == "stock_ipo_hk_ths" {
                "hkstock".to_owned()
            } else {
                let symbol = arg(params, "symbol", "全部A股");
                match symbol.as_str() {
                    "全部A股" => "all",
                    "沪市主板" => "hszb",
                    "深市主板" => "sszb",
                    "创业板" => "cyb",
                    "科创板" => "kcbsg",
                    "京市主板" => "bjzb",
                    _ => return Err(format!("不支持的 symbol: {symbol}")),
                }
                .to_owned()
            };
            let url = format!("https://data.10jqka.com.cn/ipo/xgsgyzq/{path}/");
            let html = get_text(client, &url, &[]).await?;
            let document = scraper::Html::parse_document(&html);
            let table = scraper::Selector::parse("table#maintable, table.m_table")
                .map_err(|error| error.to_string())?;
            let table = document
                .select(&table)
                .next()
                .ok_or_else(|| "同花顺页面未找到新股表格".to_owned())?;
            let rows_sel = scraper::Selector::parse("tr").map_err(|error| error.to_string())?;
            let cell_sel = scraper::Selector::parse("th, td").map_err(|error| error.to_string())?;
            let mut headers = Vec::new();
            let mut rows = Vec::new();
            for row in table.select(&rows_sel) {
                let cells: Vec<String> = row
                    .select(&cell_sel)
                    .map(|cell| cell.text().collect::<String>().trim().to_owned())
                    .collect();
                if cells.is_empty() {
                    continue;
                }
                if headers.is_empty()
                    && row
                        .select(&cell_sel)
                        .any(|cell| cell.value().name() == "th")
                {
                    headers = cells;
                    continue;
                }
                let mut object = Map::new();
                for (index, cell) in cells.iter().enumerate() {
                    object.insert(
                        headers
                            .get(index)
                            .cloned()
                            .unwrap_or_else(|| format!("列{}", index + 1)),
                        json!(cell),
                    );
                }
                rows.push(Value::Object(object));
            }
            Ok(rows)
        }
        "stock_fhps_detail_ths" => {
            let symbol = arg(params, "symbol", "603444");
            let url = format!("https://basic.10jqka.com.cn/new/{symbol}/bonus.html");
            html_table(client, &url, 0, &[]).await
        }
        "stock_hk_fhpx_detail_ths" => {
            let symbol = arg(params, "symbol", "0700");
            let url = format!("https://basic.10jqka.com.cn/176/HK{symbol}/bonus.html");
            html_table(client, &url, 0, &[]).await
        }
        "stock_dividend_cninfo" => {
            let symbol = arg(params, "symbol", "600009");
            let query = pairs(&[("scode", symbol)]);
            let text = post_form_text(
                client,
                "https://webapi.cninfo.com.cn/api/sysapi/p_sysapi1139",
                &query,
            )
            .await?;
            let value = jsonp_value(&text)?;
            let records = value
                .get("records")
                .and_then(Value::as_array)
                .cloned()
                .ok_or_else(|| "巨潮资讯响应中缺少 records".to_owned())?;
            Ok(rename_rows(
                records,
                &[
                    ("F006D", "实施方案公告日期"),
                    ("F044V", "分红类型"),
                    ("F011N", "转增比例"),
                    ("F010N", "送股比例"),
                    ("F012N", "派息比例"),
                    ("F018D", "股权登记日"),
                    ("F020D", "除权日"),
                    ("F023D", "派息日"),
                    ("F025D", "股份到账日"),
                    ("F007V", "实施方案分红说明"),
                    ("F001V", "报告时间"),
                ],
                false,
            ))
        }
        _ => Ok(Vec::new()),
    }
}

async fn other_html_apis(
    client: &reqwest::Client,
    function: &str,
    params: &StockParams,
) -> Result<Vec<Value>, String> {
    match function {
        "stock_gsrl_gsdt_em" => {
            let date = dashed_date(&arg(params, "date", "20230808"));
            let filter = format!("(TRADE_DATE='{date}')");
            let rows = em_rows(
                client,
                "RPT_ORGOP_ALL",
                "SECURITY_CODE",
                "1",
                "5000",
                Some(&filter),
                "SECURITY_CODE,SECUCODE,SECURITY_NAME_ABBR,EVENT_TYPE,EVENT_CONTENT,TRADE_DATE",
            )
            .await?;
            Ok(rename_rows(rows, fields_mapping(), true))
        }
        "stock_calendar_suspend_baidu"
        | "stock_calendar_dividend_baidu"
        | "stock_calendar_report_baidu" => baidu_calendar(client, function, params).await,
        _ => Ok(Vec::new()),
    }
}

/// Dispatches the stock issue/listing/dividend APIs by their public AkShare name.
pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    let client = reqwest::Client::builder()
        .user_agent(UA)
        .build()
        .map_err(|error| format!("创建 HTTP 客户端失败: {error}"))?;
    let result = match function {
        "stock_dxsyl_em"
        | "stock_xgsglb_em"
        | "stock_fhps_em"
        | "stock_fhps_detail_em"
        | "stock_ipo_declare_em"
        | "stock_ipo_review_em"
        | "stock_ipo_tutor_em"
        | "stock_register_all_em"
        | "stock_register_kcb"
        | "stock_register_cyb"
        | "stock_register_bj"
        | "stock_register_sh"
        | "stock_register_sz"
        | "stock_register_db"
        | "stock_repurchase_em"
        | "stock_tfp_em"
        | "stock_qbzf_em"
        | "stock_pg_em"
        | "stock_restricted_release_summary_em"
        | "stock_restricted_release_detail_em"
        | "stock_restricted_release_queue_em"
        | "stock_restricted_release_stockholder_em" => {
            Some(eastmoney_stock_info(&client, function, params).await?)
        }
        "stock_financial_report_sina"
        | "stock_financial_abstract"
        | "stock_financial_analysis_indicator_em"
        | "stock_financial_analysis_indicator"
        | "stock_history_dividend"
        | "stock_history_dividend_detail"
        | "stock_ipo_info"
        | "stock_add_stock"
        | "stock_restricted_release_queue_sina"
        | "stock_circulate_stock_holder"
        | "stock_fund_stock_holder"
        | "stock_main_stock_holder" => Some(finance_sina(&client, function, params).await?),
        "stock_info_sz_name_code"
        | "stock_info_sh_name_code"
        | "stock_info_bj_name_code"
        | "stock_info_sh_delist"
        | "stock_info_sz_delist"
        | "stock_info_sz_change_name"
        | "stock_info_change_name"
        | "stock_info_a_code_name" => Some(stock_info_other(&client, function, params).await?),
        "stock_ipo_ths"
        | "stock_ipo_hk_ths"
        | "stock_fhps_detail_ths"
        | "stock_hk_fhpx_detail_ths"
        | "stock_dividend_cninfo" => Some(ths_or_cninfo(&client, function, params).await?),
        "stock_gsrl_gsdt_em"
        | "stock_calendar_suspend_baidu"
        | "stock_calendar_dividend_baidu"
        | "stock_calendar_report_baidu" => Some(other_html_apis(&client, function, params).await?),
        _ => return Ok(None),
    };
    Ok(result.map(Value::Array))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wrapped_json_and_transforms_records() {
        let value =
            jsonp_value("callback({\"result\":{\"data\":[{\"SECURITY_CODE\":\"600000\"}]}});")
                .unwrap();
        let records = rename_rows(
            rows_from_json(&value),
            &[("SECURITY_CODE", "股票代码")],
            true,
        );
        assert_eq!(records, vec![json!({"序号": 1, "股票代码": "600000"})]);
    }

    #[test]
    fn html_table_parser_keeps_headings_and_cells() {
        let html = "<table><tr><th>代码</th><th>名称</th></tr><tr><td>600000</td><td>浦发银行</td></tr></table>";
        assert_eq!(
            html_table_rows(html, 0).unwrap(),
            vec![json!({"代码": "600000", "名称": "浦发银行"})]
        );
    }
}
