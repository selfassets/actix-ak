use super::StockParams;
use scraper::{Html, Selector};
use serde_json::{json, Map, Value};

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36";
const SINA_ESG: &str = "https://global.finance.sina.com.cn/api/openapi.php/";
const THS_BASE: &str = "http://data.10jqka.com.cn";

pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    let value = match function {
        "stock_a_code_to_symbol" => {
            let symbol = param(params, "symbol", "000300");
            let market = if symbol.starts_with('6') || symbol.starts_with("900") {
                "sh"
            } else if symbol.starts_with('4') || symbol.starts_with('8') || symbol.starts_with("92")
            {
                "bj"
            } else {
                "sz"
            };
            json!(format!("{market}{symbol}"))
        }
        "stock_esg_msci_sina" => fetch_msci().await?,
        "stock_esg_rft_sina" => {
            fetch_esg(
                "EsgService.getRftEsgStocks",
                &[
                    "股票代码",
                    "ESG评分",
                    "ESG评分日期",
                    "环境总评",
                    "环境总评日期",
                    "社会责任总评",
                    "社会责任总评日期",
                    "治理总评",
                    "治理总评日期",
                    "争议总评",
                    "争议总评日期",
                    "行业",
                    "交易所",
                ],
                &[
                    ("symbol", "股票代码"),
                    ("esg_score", "ESG评分"),
                    ("esg_score_date", "ESG评分日期"),
                    ("env_score", "环境总评"),
                    ("env_score_date", "环境总评日期"),
                    ("social_score", "社会责任总评"),
                    ("social_score_date", "社会责任总评日期"),
                    ("governance_score", "治理总评"),
                    ("governance_score_date", "治理总评日期"),
                    ("zy_score", "争议总评"),
                    ("zy_score_date", "争议总评日期"),
                    ("industry", "行业"),
                    ("exchange", "交易所"),
                ],
                20_000,
            )
            .await?
        }
        "stock_esg_zd_sina" => {
            fetch_esg(
                "EsgService.getZdEsgStocks",
                &[
                    "股票代码",
                    "ESG评分",
                    "环境总评",
                    "社会责任总评",
                    "治理总评",
                    "评分日期",
                ],
                &[
                    ("ticker", "股票代码"),
                    ("esg_score", "ESG评分"),
                    ("environmental_score", "环境总评"),
                    ("social_score", "社会责任总评"),
                    ("governance_score", "治理总评"),
                    ("report_date", "评分日期"),
                ],
                100,
            )
            .await?
        }
        "stock_esg_hz_sina" => {
            fetch_esg(
                "EsgService.getHzEsgStocks",
                &[
                    "日期",
                    "股票代码",
                    "交易市场",
                    "股票名称",
                    "ESG评分",
                    "ESG等级",
                    "环境",
                    "环境等级",
                    "社会",
                    "社会等级",
                    "公司治理",
                    "公司治理等级",
                ],
                &[
                    ("date", "日期"),
                    ("symbol", "股票代码"),
                    ("market", "交易市场"),
                    ("name", "股票名称"),
                    ("esg_score", "ESG评分"),
                    ("esg_score_grade", "ESG等级"),
                    ("e_score", "环境"),
                    ("e_score_grade", "环境等级"),
                    ("s_score", "社会"),
                    ("s_score_grade", "社会等级"),
                    ("g_score", "公司治理"),
                    ("g_score_grade", "公司治理等级"),
                ],
                100,
            )
            .await?
        }
        "stock_rank_cxg_ths" => fetch_rank(function, param(params, "symbol", "创月新高")).await?,
        "stock_rank_cxd_ths" => fetch_rank(function, param(params, "symbol", "创月新低")).await?,
        "stock_rank_lxsz_ths"
        | "stock_rank_lxxd_ths"
        | "stock_rank_cxfl_ths"
        | "stock_rank_cxsl_ths"
        | "stock_rank_xstp_ths"
        | "stock_rank_xxtp_ths"
        | "stock_rank_ljqs_ths"
        | "stock_rank_ljqd_ths"
        | "stock_rank_xzjp_ths" => {
            let default = if function == "stock_rank_xstp_ths" || function == "stock_rank_xxtp_ths"
            {
                "500日均线"
            } else {
                ""
            };
            fetch_rank(function, param(params, "symbol", default)).await?
        }
        _ => return Ok(None),
    };
    Ok(Some(value))
}

fn param<'a>(params: &'a StockParams, name: &str, default: &'a str) -> &'a str {
    params.get(name).map(String::as_str).unwrap_or(default)
}

async fn get_json(url: &str) -> Result<Value, String> {
    reqwest::Client::new()
        .get(url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::REFERER, "https://finance.sina.com.cn/")
        .send()
        .await
        .map_err(|e| format!("request {url}: {e}"))?
        .error_for_status()
        .map_err(|e| format!("response {url}: {e}"))?
        .json::<Value>()
        .await
        .map_err(|e| format!("parse JSON from {url}: {e}"))
}

fn nested_data(value: &Value) -> &Value {
    value
        .get("result")
        .and_then(|v| v.get("data"))
        .unwrap_or(&Value::Null)
}

fn json_rows(rows: &[Value], columns: &[&str], mapping: &[(&str, &str)]) -> Value {
    let output: Vec<Value> = rows
        .iter()
        .map(|row| {
            let mut object = Map::new();
            for column in columns {
                let source = mapping
                    .iter()
                    .find(|(_, target)| target == column)
                    .map(|(key, _)| *key)
                    .unwrap_or("");
                object.insert(
                    (*column).to_owned(),
                    row.get(source).cloned().unwrap_or(Value::Null),
                );
            }
            Value::Object(object)
        })
        .collect();
    Value::Array(output)
}

async fn fetch_esg(
    endpoint: &str,
    columns: &[&str],
    mapping: &[(&str, &str)],
    page_size: usize,
) -> Result<Value, String> {
    let url = format!("{SINA_ESG}{endpoint}?p=1&num={page_size}");
    let first = get_json(&url).await?;
    let data = nested_data(&first);
    let total = data.get("total").and_then(value_usize).unwrap_or(0);
    let total_pages = total.div_ceil(page_size);
    let mut rows = Vec::new();
    if page_size > 1000 {
        if let Some(page_rows) = data.get("data").and_then(Value::as_array) {
            rows.extend(page_rows.iter().cloned());
        }
    } else {
        for page in 1..=total_pages {
            let value = if page == 1 {
                first.clone()
            } else {
                get_json(&format!("{SINA_ESG}{endpoint}?p={page}&num={page_size}")).await?
            };
            if let Some(page_rows) = nested_data(&value).get("data").and_then(Value::as_array) {
                rows.extend(page_rows.iter().cloned());
            }
        }
    }
    let mut output = json_rows(&rows, columns, mapping);
    if let Some(records) = output.as_array_mut() {
        for record in records {
            for column in columns.iter().filter(|name| name.ends_with("日期")) {
                if let Some(date) = record.get(*column).and_then(Value::as_str) {
                    record[*column] = json!(date.get(..10).unwrap_or(date));
                }
            }
            for column in [
                "环境总评",
                "社会责任总评",
                "治理总评",
                "环境",
                "社会",
                "公司治理",
            ] {
                if let Some(value) = record.get(column).cloned() {
                    if !value.is_null() {
                        record[column] = number_value(&value);
                    }
                }
            }
        }
    }
    Ok(output)
}

async fn fetch_msci() -> Result<Value, String> {
    let endpoint = "EsgService.getMsciEsgStocks";
    let columns = [
        "股票代码",
        "ESG评分",
        "环境总评",
        "社会责任总评",
        "治理总评",
        "评级日期",
        "交易市场",
    ];
    let mapping = [
        ("symbol", "股票代码"),
        ("esg_rating", "ESG评分"),
        ("env_score", "环境总评"),
        ("social_score", "社会责任总评"),
        ("governance_score", "治理总评"),
        ("quarter_date", "评级日期"),
        ("market", "交易市场"),
    ];
    let url = format!("{SINA_ESG}{endpoint}?p=1&num=100");
    let first = get_json(&url).await?;
    let total = nested_data(&first)
        .get("total")
        .and_then(value_usize)
        .unwrap_or(0);
    let mut rows = Vec::new();
    for page in 1..=total.div_ceil(100) {
        let value = if page == 1 {
            first.clone()
        } else {
            get_json(&format!("{SINA_ESG}{endpoint}?p={page}&num=100")).await?
        };
        if let Some(page_rows) = nested_data(&value).get("data").and_then(Value::as_array) {
            rows.extend(page_rows.iter().cloned());
        }
    }
    let mut output = Vec::new();
    for mut item in json_rows(&rows, &columns, &mapping)
        .as_array()
        .cloned()
        .unwrap_or_default()
    {
        for field in ["环境总评", "社会责任总评", "治理总评"] {
            if let Some(value) = item.get(field).cloned() {
                item[field] = number_value(&value);
            }
        }
        if let Some(date) = item.get("评级日期").and_then(Value::as_str) {
            item["评级日期"] = json!(date.get(..10).unwrap_or(date));
        }
        output.push(item);
    }
    Ok(Value::Array(output))
}

fn value_usize(value: &Value) -> Option<usize> {
    value
        .as_u64()
        .map(|n| n as usize)
        .or_else(|| value.as_str()?.parse().ok())
}

fn number_value(value: &Value) -> Value {
    if let Some(number) = value.as_f64() {
        return json!(number);
    }
    let text = value
        .as_str()
        .unwrap_or("")
        .trim()
        .trim_end_matches('%')
        .replace(',', "");
    text.parse::<f64>().map(|n| json!(n)).unwrap_or(Value::Null)
}

struct RankSpec {
    path: String,
    columns: Vec<&'static str>,
    map: Vec<usize>,
}

fn rank_spec(function: &str, symbol: &str) -> Result<RankSpec, String> {
    let (path, columns, map, code): (&str, Vec<&'static str>, Vec<usize>, Option<String>) =
        match function {
            "stock_rank_cxg_ths" | "stock_rank_cxd_ths" => {
                let level = match (function, symbol) {
                    ("stock_rank_cxg_ths", "创月新高") | ("stock_rank_cxd_ths", "创月新低") => {
                        "4"
                    }
                    ("stock_rank_cxg_ths", "半年新高") | ("stock_rank_cxd_ths", "半年新低") => {
                        "3"
                    }
                    ("stock_rank_cxg_ths", "一年新高") | ("stock_rank_cxd_ths", "一年新低") => {
                        "2"
                    }
                    ("stock_rank_cxg_ths", "历史新高") | ("stock_rank_cxd_ths", "历史新低") => {
                        "1"
                    }
                    _ => return Err(format!("invalid symbol {symbol:?} for {function}")),
                };
                let high = function == "stock_rank_cxg_ths";
                let feature = if high { "前期高点" } else { "前期低点" };
                let date = if high {
                    "前期高点日期"
                } else {
                    "前期低点日期"
                };
                (
                    if high { "/rank/cxg" } else { "/rank/cxd" },
                    vec![
                        "序号",
                        "股票代码",
                        "股票简称",
                        "涨跌幅",
                        "换手率",
                        "最新价",
                        feature,
                        date,
                    ],
                    vec![0, 1, 2, 3, 4, 5, 6, 7],
                    Some(level.to_owned()),
                )
            }
            "stock_rank_lxsz_ths" | "stock_rank_lxxd_ths" => {
                let up = function == "stock_rank_lxsz_ths";
                (
                    if up { "/rank/lxsz" } else { "/rank/lxxd" },
                    vec![
                        "序号",
                        "股票代码",
                        "股票简称",
                        "收盘价",
                        "最高价",
                        "最低价",
                        if up { "连涨天数" } else { "连跌天数" },
                        "连续涨跌幅",
                        "累计换手率",
                        "所属行业",
                    ],
                    vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
                    None,
                )
            }
            "stock_rank_cxfl_ths" | "stock_rank_cxsl_ths" => {
                let high = function == "stock_rank_cxfl_ths";
                (
                    if high { "/rank/cxfl" } else { "/rank/cxsl" },
                    vec![
                        "序号",
                        "股票代码",
                        "股票简称",
                        "涨跌幅",
                        "最新价",
                        "成交量",
                        "基准日成交量",
                        if high { "放量天数" } else { "缩量天数" },
                        "阶段涨跌幅",
                        "所属行业",
                    ],
                    vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
                    None,
                )
            }
            "stock_rank_xstp_ths" | "stock_rank_xxtp_ths" => {
                let code = ma_period(symbol)?;
                (
                    if function == "stock_rank_xstp_ths" {
                        "/rank/xstp"
                    } else {
                        "/rank/xxtp"
                    },
                    vec![
                        "序号",
                        "股票代码",
                        "股票简称",
                        "最新价",
                        "成交额",
                        "成交量",
                        "涨跌幅",
                        "换手率",
                    ],
                    vec![0, 1, 2, 3, 4, 5, 6, 7],
                    Some(code.to_string()),
                )
            }
            "stock_rank_ljqs_ths" | "stock_rank_ljqd_ths" => {
                let up = function == "stock_rank_ljqs_ths";
                (
                    if up { "/rank/ljqs" } else { "/rank/ljqd" },
                    vec![
                        "序号",
                        "股票代码",
                        "股票简称",
                        "最新价",
                        if up {
                            "量价齐升天数"
                        } else {
                            "量价齐跌天数"
                        },
                        "阶段涨幅",
                        "累计换手率",
                        "所属行业",
                    ],
                    vec![0, 1, 2, 3, 4, 5, 6, 7],
                    None,
                )
            }
            "stock_rank_xzjp_ths" => (
                "/ajax/xzjp",
                vec![
                    "序号",
                    "举牌公告日",
                    "股票代码",
                    "股票简称",
                    "现价",
                    "涨跌幅",
                    "举牌方",
                    "增持数量",
                    "交易均价",
                    "增持数量占总股本比例",
                    "变动后持股总数",
                    "变动后持股比例",
                ],
                vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
                None,
            ),
            _ => return Err(format!("unknown rank function {function}")),
        };
    let mut route = path.to_owned();
    if let Some(code) = &code {
        if function == "stock_rank_cxg_ths" || function == "stock_rank_cxd_ths" {
            route.push_str(&format!("/board/{code}/field/stockcode/order/asc"));
        } else {
            route.push_str(&format!("/board/{code}/order/asc"));
        }
    } else if function == "stock_rank_lxsz_ths" || function == "stock_rank_lxxd_ths" {
        route.push_str("/field/lxts/order/desc");
    } else if function == "stock_rank_cxfl_ths"
        || function == "stock_rank_cxsl_ths"
        || function == "stock_rank_ljqs_ths"
        || function == "stock_rank_ljqd_ths"
    {
        route.push_str("/field/count/order/desc");
    } else if function == "stock_rank_xzjp_ths" {
        route.push_str("/field/DECLAREDATE/order/desc");
    }
    Ok(RankSpec {
        path: route,
        columns,
        map,
    })
}

fn ma_period(symbol: &str) -> Result<u16, String> {
    match symbol {
        "5日均线" => Ok(5),
        "10日均线" => Ok(10),
        "20日均线" => Ok(20),
        "30日均线" => Ok(30),
        "60日均线" => Ok(60),
        "90日均线" => Ok(90),
        "250日均线" => Ok(250),
        "500日均线" => Ok(500),
        _ => Err(format!("invalid moving-average symbol {symbol:?}")),
    }
}

async fn fetch_rank(function: &str, symbol: &str) -> Result<Value, String> {
    let spec = rank_spec(function, symbol)?;
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .map_err(|e| format!("build request client: {e}"))?;
    let mut rows = Vec::new();
    let pages = if function == "stock_rank_xzjp_ths" {
        1
    } else {
        500
    };
    for page in 1..=pages {
        let url = format!(
            "{THS_BASE}{}{}/",
            spec.path,
            rank_page_suffix(function, page)
        );
        let response = client
            .get(&url)
            .header(reqwest::header::REFERER, "http://data.10jqka.com.cn/")
            .send()
            .await
            .map_err(|e| format!("request {url}: {e}"))?
            .error_for_status()
            .map_err(|e| format!("response {url}: {e}"))?;
        let html = response
            .text()
            .await
            .map_err(|e| format!("read {url}: {e}"))?;
        let (page_rows, total_pages) = parse_rank_page(&html, function, &spec)?;
        let empty_page = page_rows.is_empty();
        rows.extend(page_rows);
        if function == "stock_rank_xzjp_ths" || page >= total_pages || empty_page {
            break;
        }
        if rows.len() >= 5000 {
            break;
        }
    }
    Ok(Value::Array(rows))
}

fn rank_page_suffix(function: &str, page: usize) -> String {
    if function == "stock_rank_xzjp_ths" {
        "/ajax/1/free/1".to_owned()
    } else if function == "stock_rank_cxg_ths" || function == "stock_rank_cxd_ths" {
        format!("/page/{page}/ajax/1")
    } else if function == "stock_rank_lxsz_ths" || function == "stock_rank_lxxd_ths" {
        format!("/page/{page}/ajax/1")
    } else if function == "stock_rank_xstp_ths" || function == "stock_rank_xxtp_ths" {
        format!("/ajax/1/page/{page}")
    } else {
        format!("/ajax/1/page/{page}")
    }
}

fn parse_rank_page(
    html: &str,
    function: &str,
    spec: &RankSpec,
) -> Result<(Vec<Value>, usize), String> {
    let document = Html::parse_document(html);
    let table_selector = Selector::parse("table.m-table").map_err(|e| e.to_string())?;
    let row_selector = Selector::parse("tbody tr").map_err(|e| e.to_string())?;
    let cell_selector = Selector::parse("td").map_err(|e| e.to_string())?;
    let page_selector = Selector::parse("span.page_info").map_err(|e| e.to_string())?;
    let total_pages = document
        .select(&page_selector)
        .next()
        .and_then(|e| {
            e.text()
                .collect::<String>()
                .split('/')
                .nth(1)?
                .trim()
                .parse::<usize>()
                .ok()
        })
        .unwrap_or(1);
    let Some(table) = document.select(&table_selector).next() else {
        return Err(format!("THS returned no table for {function}"));
    };
    let mut result = Vec::new();
    for row in table.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|cell| clean_text(&cell.text().collect::<String>()))
            .collect();
        let required = if function == "stock_rank_xzjp_ths" {
            12
        } else {
            spec.map.len()
        };
        if cells.len() < required {
            continue;
        }
        let mut object = Map::new();
        for (index, column) in spec.columns.iter().enumerate() {
            let source_index = spec.map[index];
            let mut value = cells.get(source_index).cloned().unwrap_or_default();
            if *column == "股票代码" && value.chars().all(|c| c.is_ascii_digit()) && value.len() < 6
            {
                value = format!("{:0>6}", value);
            }
            object.insert(
                (*column).to_owned(),
                normalize_rank_value(function, column, &value),
            );
        }
        result.push(Value::Object(object));
    }
    Ok((result, total_pages))
}

fn normalize_rank_value(function: &str, column: &str, text: &str) -> Value {
    let number_columns: &[&str] = match function {
        "stock_rank_cxg_ths" => &["序号", "涨跌幅", "换手率", "最新价", "前期高点"],
        "stock_rank_cxd_ths" => &["序号", "涨跌幅", "换手率", "最新价", "前期低点"],
        "stock_rank_lxsz_ths" => &[
            "序号",
            "收盘价",
            "最高价",
            "最低价",
            "连涨天数",
            "连续涨跌幅",
            "累计换手率",
        ],
        "stock_rank_lxxd_ths" => &[
            "序号",
            "收盘价",
            "最高价",
            "最低价",
            "连跌天数",
            "连续涨跌幅",
            "累计换手率",
        ],
        "stock_rank_cxfl_ths" => &["序号", "涨跌幅", "最新价", "放量天数", "阶段涨跌幅"],
        "stock_rank_cxsl_ths" => &["序号", "涨跌幅", "最新价", "缩量天数", "阶段涨跌幅"],
        "stock_rank_xstp_ths" | "stock_rank_xxtp_ths" => &["序号", "最新价", "涨跌幅", "换手率"],
        "stock_rank_ljqs_ths" => &["序号", "最新价", "量价齐升天数", "阶段涨幅", "累计换手率"],
        "stock_rank_ljqd_ths" => &["序号", "最新价", "量价齐跌天数", "阶段涨幅", "累计换手率"],
        _ => &[
            "序号",
            "现价",
            "涨跌幅",
            "交易均价",
            "增持数量占总股本比例",
            "变动后持股比例",
        ],
    };
    if number_columns.contains(&column) {
        return number_value(&json!(text));
    }
    if column == "股票代码" {
        return json!(text);
    }
    if column.ends_with("日期") || column == "举牌公告日" {
        return json!(text.get(..10).unwrap_or(text));
    }
    json!(text)
}

fn clean_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn maps_stock_codes_and_defaults() {
        let params = StockParams::new();
        assert_eq!(dispatch("not_a_stock_api", &params).await.unwrap(), None);
        assert_eq!(
            dispatch("stock_a_code_to_symbol", &params)
                .await
                .unwrap()
                .unwrap(),
            "sz000300"
        );
        let params = StockParams::from([("symbol".to_owned(), "900901".to_owned())]);
        assert_eq!(
            dispatch("stock_a_code_to_symbol", &params)
                .await
                .unwrap()
                .unwrap(),
            "sh900901"
        );
        let params = StockParams::from([("symbol".to_owned(), "830001".to_owned())]);
        assert_eq!(
            dispatch("stock_a_code_to_symbol", &params)
                .await
                .unwrap()
                .unwrap(),
            "bj830001"
        );
    }

    #[test]
    fn parses_rank_table_rows() {
        let html = r#"<span class="page_info">1/2</span><table class="m-table J-ajax-table"><tbody>
            <tr><td>1</td><td><a>123</a></td><td>示例</td><td>1.5%</td><td>2.0</td><td>3</td><td>4</td><td>5%</td></tr>
        </tbody></table>"#;
        let spec = rank_spec("stock_rank_xstp_ths", "500日均线").unwrap();
        let (rows, pages) = parse_rank_page(html, "stock_rank_xstp_ths", &spec).unwrap();
        assert_eq!(pages, 2);
        assert_eq!(rows[0]["股票代码"], "000123");
        assert_eq!(rows[0]["涨跌幅"], 4.0);
    }
}
