use serde_json::{Map, Value};
use std::time::{SystemTime, UNIX_EPOCH};

use super::StockParams;

const EM_DATA: &str = "https://datacenter-web.eastmoney.com/api/data/v1/get";
const EM_SECURITIES: &str = "https://datacenter.eastmoney.com/securities/api/data/v1/get";
const EM_OLD_API: &str = "https://datacenter.eastmoney.com/securities/api/data/get";
const CNINFO_API: &str = "https://webapi.cninfo.com.cn/api";
const FINANCE_ANALYSIS: &str = "https://emweb.securities.eastmoney.com/PC_HSF10/NewFinanceAnalysis";

fn arg<'a>(params: &'a StockParams, name: &str, default: &'a str) -> &'a str {
    params.get(name).map(String::as_str).unwrap_or(default)
}

fn as_rows(value: &Value) -> Result<Vec<Value>, String> {
    let rows = if let Some(rows) = value.as_array() {
        Some(rows)
    } else {
        value
            .get("result")
            .and_then(|v| v.get("data"))
            .and_then(Value::as_array)
            .or_else(|| value.get("data").and_then(Value::as_array))
            .or_else(|| value.get("records").and_then(Value::as_array))
            .or_else(|| value.get("announcements").and_then(Value::as_array))
            .or_else(|| value.get("prbookinfos").and_then(Value::as_array))
            .or_else(|| value.get("zygcfx").and_then(Value::as_array))
    };
    rows.cloned()
        .ok_or_else(|| "上游响应中没有可识别的表格数据".to_string())
}

async fn get_json(
    client: &reqwest::Client,
    url: &str,
    params: &[(String, String)],
) -> Result<Value, String> {
    let response = client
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
        .map_err(|e| format!("解析 {url} 响应失败: {e}"))
}

async fn post_json(
    client: &reqwest::Client,
    url: &str,
    params: &[(String, String)],
    form: bool,
) -> Result<Value, String> {
    let mut request = client.post(url);
    if url.contains("webapi.cninfo.com.cn/api/") {
        request = request.header("Accept-Enckey", cninfo_request_key()?);
    }
    let response = if form {
        request.form(params).send().await
    } else {
        request.query(params).send().await
    }
    .map_err(|e| format!("请求 {url} 失败: {e}"))?
    .error_for_status()
    .map_err(|e| format!("请求 {url} 返回错误状态: {e}"))?;
    response
        .json()
        .await
        .map_err(|e| format!("解析 {url} 响应失败: {e}"))
}

fn cninfo_request_key() -> Result<String, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs()
        .to_string();
    let padding = 16 - timestamp.len() % 16;
    let mut plaintext = timestamp.into_bytes();
    plaintext.extend(std::iter::repeat(padding as u8).take(padding));
    let key = *b"1234567887654321";
    let mut iv = key;
    let mut ciphertext = Vec::with_capacity(plaintext.len());
    for block in plaintext.chunks_exact(16) {
        let mut state = [0_u8; 16];
        for i in 0..16 {
            state[i] = block[i] ^ iv[i];
        }
        aes128_encrypt(&mut state, &key);
        ciphertext.extend_from_slice(&state);
        iv = state;
    }
    Ok(base64_encode(&ciphertext))
}

fn aes128_encrypt(state: &mut [u8; 16], key: &[u8; 16]) {
    const SBOX: [u8; 256] = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab,
        0x76, 0xca, 0x82, 0xc9, 0x7d, 0xfa, 0x59, 0x47, 0xf0, 0xad, 0xd4, 0xa2, 0xaf, 0x9c, 0xa4,
        0x72, 0xc0, 0xb7, 0xfd, 0x93, 0x26, 0x36, 0x3f, 0xf7, 0xcc, 0x34, 0xa5, 0xe5, 0xf1, 0x71,
        0xd8, 0x31, 0x15, 0x04, 0xc7, 0x23, 0xc3, 0x18, 0x96, 0x05, 0x9a, 0x07, 0x12, 0x80, 0xe2,
        0xeb, 0x27, 0xb2, 0x75, 0x09, 0x83, 0x2c, 0x1a, 0x1b, 0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6,
        0xb3, 0x29, 0xe3, 0x2f, 0x84, 0x53, 0xd1, 0x00, 0xed, 0x20, 0xfc, 0xb1, 0x5b, 0x6a, 0xcb,
        0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf, 0xd0, 0xef, 0xaa, 0xfb, 0x43, 0x4d, 0x33, 0x85, 0x45,
        0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8, 0x51, 0xa3, 0x40, 0x8f, 0x92, 0x9d, 0x38, 0xf5,
        0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2, 0xcd, 0x0c, 0x13, 0xec, 0x5f, 0x97, 0x44,
        0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73, 0x60, 0x81, 0x4f, 0xdc, 0x22, 0x2a,
        0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb, 0xe0, 0x32, 0x3a, 0x0a, 0x49,
        0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79, 0xe7, 0xc8, 0x37, 0x6d,
        0x8d, 0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08, 0xba, 0x78, 0x25,
        0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a, 0x70, 0x3e,
        0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e, 0xe1,
        0xf8, 0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf,
        0x8c, 0xa1, 0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb,
        0x16,
    ];
    let mut round_keys = [0_u8; 176];
    round_keys[..16].copy_from_slice(key);
    let mut generated = 16;
    let mut rcon = 1_u8;
    let mut temp = [0_u8; 4];
    while generated < round_keys.len() {
        temp.copy_from_slice(&round_keys[generated - 4..generated]);
        if generated % 16 == 0 {
            temp.rotate_left(1);
            for byte in &mut temp {
                *byte = SBOX[*byte as usize];
            }
            temp[0] ^= rcon;
            rcon = xtime(rcon);
        }
        for byte in temp {
            round_keys[generated] = round_keys[generated - 16] ^ byte;
            generated += 1;
        }
    }
    add_round_key(state, &round_keys[..16]);
    for round in 1..10 {
        for byte in state.iter_mut() {
            *byte = SBOX[*byte as usize];
        }
        shift_rows(state);
        mix_columns(state);
        add_round_key(state, &round_keys[round * 16..(round + 1) * 16]);
    }
    for byte in state.iter_mut() {
        *byte = SBOX[*byte as usize];
    }
    shift_rows(state);
    add_round_key(state, &round_keys[160..176]);
}

fn add_round_key(state: &mut [u8; 16], key: &[u8]) {
    for (state_byte, key_byte) in state.iter_mut().zip(key) {
        *state_byte ^= key_byte;
    }
}

fn shift_rows(state: &mut [u8; 16]) {
    let old = *state;
    for row in 0..4 {
        for column in 0..4 {
            state[row + 4 * column] = old[row + 4 * ((column + row) % 4)];
        }
    }
}

fn mix_columns(state: &mut [u8; 16]) {
    for column in 0..4 {
        let i = column * 4;
        let [a, b, c, d] = [state[i], state[i + 1], state[i + 2], state[i + 3]];
        let all = a ^ b ^ c ^ d;
        state[i] = a ^ all ^ xtime(a ^ b);
        state[i + 1] = b ^ all ^ xtime(b ^ c);
        state[i + 2] = c ^ all ^ xtime(c ^ d);
        state[i + 3] = d ^ all ^ xtime(d ^ a);
    }
}

fn xtime(value: u8) -> u8 {
    (value << 1) ^ if value & 0x80 == 0 { 0 } else { 0x1b }
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::new();
    for chunk in input.chunks(3) {
        let first = chunk[0] as u32;
        let second = chunk.get(1).copied().unwrap_or(0) as u32;
        let third = chunk.get(2).copied().unwrap_or(0) as u32;
        let word = (first << 16) | (second << 8) | third;
        output.push(TABLE[((word >> 18) & 0x3f) as usize] as char);
        output.push(TABLE[((word >> 12) & 0x3f) as usize] as char);
        output.push(if chunk.len() > 1 {
            TABLE[((word >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            TABLE[(word & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    output
}

fn pairs(items: &[(&str, String)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(key, value)| ((*key).to_string(), value.clone()))
        .collect()
}

fn date_filter(date: &str) -> Result<String, String> {
    if date.len() != 8 || !date.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("日期必须为 YYYYMMDD 格式: {date}"));
    }
    Ok(format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..8]))
}

fn optional_date(date: &str) -> Result<String, String> {
    if date.is_empty() {
        Ok(String::new())
    } else {
        date_filter(date)
    }
}

fn ths_market_code(code: &str) -> u16 {
    let code = code.trim();
    if code.starts_with("000")
        || code.starts_with("001")
        || code.starts_with("002")
        || code.starts_with("003")
        || code.starts_with("300")
        || code.starts_with("301")
        || code.starts_with("302")
    {
        33
    } else if code.starts_with("600")
        || code.starts_with("601")
        || code.starts_with("603")
        || code.starts_with("605")
        || code.starts_with("688")
        || code.starts_with("689")
    {
        17
    } else if code.starts_with("920") {
        151
    } else {
        0
    }
}

fn html_attribute(html: &str, id: &str, attribute: &str) -> Option<String> {
    let id_double = format!("id=\"{id}\"");
    let id_single = format!("id='{id}'");
    let start = html.find(&id_double).or_else(|| html.find(&id_single))?;
    let tag_start = html[..start].rfind('<')?;
    let tag_end = html[start..].find('>')? + start;
    let tag = &html[tag_start..=tag_end];
    for quote in ['"', '\''] {
        let needle = format!("{attribute}={quote}");
        if let Some(position) = tag.find(&needle) {
            let value_start = position + needle.len();
            let value_end = tag[value_start..].find(quote)? + value_start;
            return Some(tag[value_start..value_end].to_string());
        }
    }
    None
}

async fn eastmoney_pages(
    client: &reqwest::Client,
    url: &str,
    mut query: Vec<(String, String)>,
) -> Result<Value, String> {
    let first = get_json(client, url, &query).await?;
    let pages = first
        .pointer("/result/pages")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .min(100) as usize;
    let mut output = as_rows(&first)?;
    for page in 2..=pages {
        if let Some((_, value)) = query.iter_mut().find(|(key, _)| key == "pageNumber") {
            *value = page.to_string();
        } else {
            query.push(("pageNumber".into(), page.to_string()));
        }
        let response = get_json(client, url, &query).await?;
        output.extend(as_rows(&response)?);
    }
    Ok(Value::Array(output))
}

fn em_query(report: &str, filter: &str, sort: &str, page_size: &str) -> Vec<(String, String)> {
    pairs(&[
        ("reportName", report.into()),
        ("columns", "ALL".into()),
        ("filter", filter.into()),
        ("sortColumns", sort.into()),
        ("sortTypes", "-1,-1".into()),
        ("pageSize", page_size.into()),
        ("pageNumber", "1".into()),
    ])
}

fn code_secu(code: &str, suffix: &str) -> String {
    if code.ends_with(suffix) {
        code.to_string()
    } else {
        format!("{code}{suffix}")
    }
}

async fn finance_statement(
    client: &reqwest::Client,
    symbol: &str,
    kind: &str,
    yearly: bool,
    quarterly: bool,
) -> Result<Value, String> {
    let (date_url, data_url) = match kind {
        "balance" => ("zcfzbDateAjaxNew", "zcfzbAjaxNew"),
        "income" => ("lrbDateAjaxNew", "lrbAjaxNew"),
        _ => ("xjllbDateAjaxNew", "xjllbAjaxNew"),
    };
    let index_url = format!("{FINANCE_ANALYSIS}/Index");
    let index_response = client
        .get(&index_url)
        .query(&pairs(&[
            ("type", "web".into()),
            ("code", symbol.to_lowercase()),
        ]))
        .send()
        .await
        .map_err(|e| format!("请求 {index_url} 失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("请求 {index_url} 返回错误状态: {e}"))?;
    let index_html = index_response.text().await.map_err(|e| e.to_string())?;
    let company_type = html_attribute(&index_html, "hidctype", "value").unwrap_or("3".into());
    let date_type = if yearly { "1" } else { "0" };
    let dates = get_json(
        client,
        &format!("{FINANCE_ANALYSIS}/{date_url}"),
        &pairs(&[
            ("companyType", company_type.to_string()),
            ("reportDateType", date_type.into()),
            ("code", symbol.into()),
        ]),
    )
    .await?;
    let date_rows = as_rows(&dates)?;
    let mut output = Vec::new();
    let mut date_chunks = Vec::new();
    for row in date_rows {
        if let Some(date) = row.get("REPORT_DATE").and_then(Value::as_str) {
            let date = date.split(' ').next().unwrap_or(date);
            date_chunks.push(date.to_string());
        }
    }
    for chunk in date_chunks.chunks(5) {
        let query = pairs(&[
            ("companyType", company_type.to_string()),
            ("reportDateType", date_type.into()),
            ("reportType", if quarterly { "2" } else { "1" }.into()),
            ("dates", chunk.join(",")),
            ("code", symbol.into()),
        ]);
        let response = get_json(client, &format!("{FINANCE_ANALYSIS}/{data_url}"), &query).await?;
        output.extend(as_rows(&response)?);
    }
    Ok(Value::Array(output))
}

async fn run(function: &str, p: &StockParams) -> Result<Value, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; actix-ak/1.0)")
        .build()
        .map_err(|e| e.to_string())?;
    let date = arg(p, "date", "20240331");
    let date_dash = date_filter(date)?;
    let symbol = arg(p, "symbol", "600030");

    match function {
        "stock_zcfz_em" | "stock_zcfz_bj_em" | "stock_lrb_em" | "stock_xjll_em" => {
            let (report, market) = match function {
                "stock_zcfz_em" => ("RPT_DMSK_FN_BALANCE", " (TRADE_MARKET_CODE!=\"069001017\")"),
                "stock_zcfz_bj_em" => ("RPT_DMSK_FN_BALANCE", "(TRADE_MARKET_CODE=\"069001017\")"),
                "stock_lrb_em" => ("RPT_DMSK_FN_INCOME", " (TRADE_MARKET_CODE!=\"069001017\")"),
                _ => (
                    "RPT_DMSK_FN_CASHFLOW",
                    " (TRADE_MARKET_CODE!=\"069001017\")",
                ),
            };
            let filter = format!(
                "(SECURITY_TYPE_CODE in (\"058001001\",\"058001008\")){market}(REPORT_DATE='{date_dash}')"
            );
            eastmoney_pages(
                &client,
                EM_DATA,
                em_query(report, &filter, "NOTICE_DATE,SECURITY_CODE", "500"),
            )
            .await
        }
        "stock_yjbb_em" | "stock_yjkb_em" | "stock_yjyg_em" | "stock_yysj_em" => {
            let (url, report, mut filter) = match function {
                "stock_yjbb_em" => (
                    EM_DATA,
                    "RPT_LICO_FN_CPD",
                    format!("(REPORTDATE='{date_dash}')"),
                ),
                "stock_yjkb_em" => (
                    EM_SECURITIES,
                    "RPT_FCI_PERFORMANCEE",
                    format!("(SECURITY_TYPE_CODE in (\"058001001\",\"058001008\"))(TRADE_MARKET_CODE!=\"069001017\")(REPORT_DATE='{date_dash}')"),
                ),
                "stock_yjyg_em" => (
                    EM_SECURITIES,
                    "RPT_PUBLIC_OP_NEWPREDICT",
                    format!("(REPORT_DATE='{date_dash}')"),
                ),
                _ => (
                    EM_DATA,
                    "RPT_PUBLIC_BS_APPOIN",
                    format!("(REPORT_DATE='{date_dash}')"),
                ),
            };
            if function == "stock_yysj_em" {
                let market_filter = match arg(p, "symbol", "沪深A股") {
                    "沪市A股" => "(TRADE_MARKET_CODE in (\"069001001001\",\"069001001003\",\"069001001006\"))",
                    "科创板" => "(TRADE_MARKET_CODE=\"069001001006\")",
                    "深市A股" => "(SECURITY_TYPE_CODE=\"058001001\")(TRADE_MARKET_CODE in (\"069001002001\",\"069001002002\",\"069001002003\",\"069001002005\"))",
                    "创业板" => "(SECURITY_TYPE_CODE=\"058001001\")(TRADE_MARKET_CODE=\"069001002002\")",
                    "京市A股" => "(TRADE_MARKET_CODE=\"069001017\")",
                    "ST板" => "(TRADE_MARKET_CODE in (\"069001001003\",\"069001002005\"))",
                    _ => "(SECURITY_TYPE_CODE in (\"058001001\",\"058001008\"))(TRADE_MARKET_CODE!=\"069001017\")",
                };
                filter = format!("{market_filter}(REPORT_DATE='{date_dash}')");
            }
            let sort = if function == "stock_yjbb_em" || function == "stock_yjkb_em" {
                "UPDATE_DATE,SECURITY_CODE"
            } else {
                "NOTICE_DATE,SECURITY_CODE"
            };
            eastmoney_pages(&client, url, em_query(report, &filter, sort, "500")).await
        }
        "stock_sy_profile_em"
        | "stock_sy_yq_em"
        | "stock_sy_jz_em"
        | "stock_sy_em"
        | "stock_sy_hy_em" => {
            let (report, filter, size) = match function {
                "stock_sy_profile_em" => (
                    "RPT_GOODWILL_MARKETSTATISTICS",
                    "((GOODWILL_STATE=\"1\")( | IMPAIRMENT_STATE=\"1\"))(TRADE_BOARD=\"all\")"
                        .to_string(),
                    "5000",
                ),
                "stock_sy_yq_em" => (
                    "RPT_GOODWILL_STOCKPREDICT",
                    format!("(REPORT_DATE='{}')", date_dash),
                    "500",
                ),
                "stock_sy_jz_em" | "stock_sy_em" => (
                    "RPT_GOODWILL_STOCKDETAILS",
                    format!("(REPORT_DATE='{}')", date_dash),
                    "500",
                ),
                _ => (
                    "RPT_GOODWILL_INDUSTATISTICS",
                    format!("(REPORT_DATE='{}')", date_dash),
                    "500",
                ),
            };
            eastmoney_pages(
                &client,
                EM_DATA,
                em_query(report, &filter, "REPORT_DATE", size),
            )
            .await
        }
        "stock_zh_a_gbjg_em" => {
            let symbol = arg(p, "symbol", "603392.SH");
            let query = pairs(&[
                ("reportName", "RPT_F10_EH_EQUITY".into()),
                ("columns", "ALL".into()),
                ("filter", format!("(SECUCODE=\"{symbol}\")")),
                ("sortColumns", "END_DATE".into()),
                ("sortTypes", "-1".into()),
                ("pageSize", "500".into()),
                ("pageNumber", "1".into()),
            ]);
            eastmoney_pages(&client, EM_SECURITIES, query).await
        }
        "stock_balance_sheet_by_report_em"
        | "stock_balance_sheet_by_yearly_em"
        | "stock_profit_sheet_by_report_em"
        | "stock_profit_sheet_by_yearly_em"
        | "stock_profit_sheet_by_quarterly_em"
        | "stock_cash_flow_sheet_by_report_em"
        | "stock_cash_flow_sheet_by_yearly_em"
        | "stock_cash_flow_sheet_by_quarterly_em" => {
            let kind = if function.starts_with("stock_balance") {
                "balance"
            } else if function.starts_with("stock_profit") {
                "income"
            } else {
                "cash"
            };
            finance_statement(
                &client,
                arg(p, "symbol", "SH600519"),
                kind,
                function.contains("yearly"),
                function.contains("quarterly"),
            )
            .await
        }
        "stock_balance_sheet_by_report_delisted_em"
        | "stock_profit_sheet_by_report_delisted_em"
        | "stock_cash_flow_sheet_by_report_delisted_em" => {
            let symbol = arg(p, "symbol", "SZ000013");
            let (ticker, market) = symbol
                .get(2..)
                .zip(symbol.get(..2))
                .ok_or_else(|| format!("退市股票代码格式无效: {symbol}"))?;
            let secucode = format!("{ticker}.{market}");
            let typ = if function.starts_with("stock_balance") {
                ("RPT_F10_FINANCE_GBALANCE", "F10_FINANCE_GBALANCE")
            } else if function.starts_with("stock_profit") {
                ("RPT_F10_FINANCE_GINCOME", "APP_F10_GINCOME")
            } else {
                ("RPT_F10_FINANCE_GCASHFLOW", "APP_F10_GCASHFLOW")
            };
            eastmoney_pages(
                &client,
                EM_OLD_API,
                pairs(&[
                    ("type", typ.0.into()),
                    ("sty", typ.1.into()),
                    ("filter", format!("(SECUCODE=\"{secucode}\")")),
                    ("p", "1".into()),
                    ("ps", "200".into()),
                    ("sr", "-1".into()),
                    ("st", "REPORT_DATE".into()),
                    ("source", "HSF10".into()),
                    ("client", "PC".into()),
                ]),
            )
            .await
        }
        "stock_zygc_em" => {
            let response = get_json(
                &client,
                "https://emweb.securities.eastmoney.com/PC_HSF10/BusinessAnalysis/PageAjax",
                &pairs(&[("code", arg(p, "symbol", "SH688041").into())]),
            )
            .await?;
            as_rows(&response).map(Value::Array)
        }
        "stock_financial_hk_report_em" | "stock_financial_hk_analysis_indicator_em" => {
            let symbol = arg(
                p,
                "symbol",
                if function == "stock_financial_hk_report_em" {
                    "00700"
                } else {
                    "00853"
                },
            );
            let report = if function == "stock_financial_hk_analysis_indicator_em" {
                "RPT_HKF10_FN_MAININDICATOR"
            } else {
                match arg(p, "indicator", "资产负债表") {
                    "利润表" => "RPT_HKF10_FN_INCOME_PC",
                    "现金流量表" => "RPT_HKF10_FN_CASHFLOW_PC",
                    _ => "RPT_HKF10_FN_BALANCE_PC",
                }
            };
            let date_code = if arg(p, "period", "年度") == "年度" {
                "001"
            } else {
                "002"
            };
            let filter = if function == "stock_financial_hk_analysis_indicator_em" {
                if arg(p, "indicator", "年度") == "年度" {
                    format!("(SECUCODE=\"{}.HK\")(DATE_TYPE_CODE=\"001\")", symbol)
                } else {
                    format!("(SECUCODE=\"{}.HK\")", symbol)
                }
            } else {
                format!(
                    "(SECUCODE=\"{}.HK\")(DATE_TYPE_CODE=\"{}\")",
                    symbol, date_code
                )
            };
            eastmoney_pages(
                &client,
                EM_SECURITIES,
                em_query(report, &filter, "REPORT_DATE", "500"),
            )
            .await
        }
        "stock_financial_us_report_em" | "stock_financial_us_analysis_indicator_em" => {
            let raw_symbol = arg(p, "symbol", "TSLA");
            let symbol = code_secu(raw_symbol, ".US");
            let symbol = symbol.as_str();
            let (report, filter) = if function == "stock_financial_us_analysis_indicator_em" {
                let date_filter = match arg(p, "indicator", "年报") {
                    "单季报" => "(DATE_TYPE_CODE in (\"003\",\"006\",\"007\",\"008\"))",
                    "累计季报" => "(DATE_TYPE_CODE in (\"002\",\"004\"))",
                    _ => "(DATE_TYPE_CODE=\"001\")",
                };
                (
                    "RPT_USF10_FN_GMAININDICATOR",
                    format!("(SECUCODE=\"{symbol}\"){date_filter}"),
                )
            } else {
                let report = match arg(p, "indicator", "资产负债表") {
                    "综合损益表" => "RPT_USF10_FN_INCOME",
                    "现金流量表" => "RPT_USSK_FN_CASHFLOW",
                    _ => "RPT_USF10_FN_BALANCE",
                };
                (report, format!("(SECUCODE=\"{symbol}\")"))
            };
            let rows = eastmoney_pages(
                &client,
                EM_SECURITIES,
                em_query(report, &filter, "REPORT_DATE", "500"),
            )
            .await?;
            if function == "stock_financial_us_report_em" {
                let period = arg(p, "period", "年报");
                let expected = match period {
                    "单季报" => &["Q1", "Q2", "Q3", "Q4"][..],
                    "累计季报" => &["Q6", "Q9"][..],
                    _ => &["FY"][..],
                };
                Ok(Value::Array(
                    rows.as_array()
                        .into_iter()
                        .flatten()
                        .filter(|row| {
                            row.get("REPORT")
                                .and_then(Value::as_str)
                                .map(|report| expected.iter().any(|key| report.contains(key)))
                                .unwrap_or(false)
                        })
                        .cloned()
                        .collect(),
                ))
            } else {
                Ok(rows)
            }
        }
        "stock_financial_key_indicator_ths"
        | "stock_balance_sheet_ths"
        | "stock_profit_sheet_ths"
        | "stock_cash_flow_sheet_ths" => {
            let id = match function {
                "stock_financial_key_indicator_ths" => "client_stock_importance",
                "stock_balance_sheet_ths" => "client_stock_balance",
                "stock_profit_sheet_ths" => "client_stock_profit",
                _ => "client_stock_cashflow",
            };
            let period = match arg(p, "indicator", "按报告期") {
                "一季度" => "1",
                "二季度" => "2",
                "三季度" => "3",
                "四季度" | "按年度" => "4",
                _ => "0",
            };
            let query = pairs(&[
                ("code", arg(p, "symbol", "000063").into()),
                (
                    "id",
                    match id {
                        "client_stock_balance" => "client_stock_debt",
                        "client_stock_profit" => "client_stock_benefit",
                        "client_stock_cashflow" => "client_stock_cash",
                        other => other,
                    }
                    .into(),
                ),
                (
                    "market",
                    ths_market_code(arg(p, "symbol", "000063")).to_string(),
                ),
                ("type", "stock".into()),
                ("page", "1".into()),
                ("size", "50".into()),
                ("period", period.into()),
            ]);
            let response = get_json(
                &client,
                "https://basic.10jqka.com.cn/basicapi/finance/index/v1/app_data/",
                &query,
            )
            .await?;
            let periods = response
                .pointer("/data/data")
                .and_then(Value::as_array)
                .ok_or_else(|| "同花顺财务响应缺少 data.data".to_string())?;
            let mut rows = Vec::new();
            for record in periods {
                let mut row = Map::new();
                for (key, value) in [
                    ("report_date", record.get("date")),
                    ("report_name", record.get("report_name")),
                    ("report_period", record.get("report")),
                    ("quarter_name", record.get("quarter_name")),
                ] {
                    if let Some(value) = value {
                        row.insert(key.into(), value.clone());
                    }
                }
                if let Some(metrics) = record.get("index_list").and_then(Value::as_object) {
                    for (name, values) in metrics {
                        if let Some(fields) = values.as_object() {
                            let mut metric = fields.clone();
                            metric.insert("metric_name".into(), Value::String(name.clone()));
                            rows.push(Value::Object(metric));
                        } else {
                            let mut metric = row.clone();
                            metric.insert("metric_name".into(), Value::String(name.clone()));
                            metric.insert("value".into(), values.clone());
                            rows.push(Value::Object(metric));
                        }
                    }
                }
            }
            Ok(Value::Array(rows))
        }
        "stock_allotment_cninfo"
        | "stock_industry_change_cninfo"
        | "stock_share_change_cninfo"
        | "stock_industry_category_cninfo"
        | "stock_profile_cninfo"
        | "stock_ipo_summary_cninfo" => {
            let (path, params) = match function {
                "stock_allotment_cninfo" => (
                    "/stock/p_stock2232",
                    pairs(&[
                        ("scode", symbol.into()),
                        ("sdate", optional_date(arg(p, "start_date", "19700101"))?),
                        ("edate", optional_date(arg(p, "end_date", "22220222"))?),
                    ]),
                ),
                "stock_industry_change_cninfo" => (
                    "/stock/p_stock2110",
                    pairs(&[
                        ("scode", symbol.into()),
                        ("sdate", optional_date(arg(p, "start_date", "20091227"))?),
                        ("edate", optional_date(arg(p, "end_date", "20220713"))?),
                    ]),
                ),
                "stock_share_change_cninfo" => (
                    "/stock/p_stock2215",
                    pairs(&[
                        ("scode", symbol.into()),
                        ("sdate", optional_date(arg(p, "start_date", "20091227"))?),
                        ("edate", optional_date(arg(p, "end_date", "20241021"))?),
                    ]),
                ),
                "stock_industry_category_cninfo" => {
                    let indtype = match arg(p, "symbol", "巨潮行业分类标准") {
                        "证监会行业分类标准" => "008001",
                        "申银万国行业分类标准" => "008003",
                        "新财富行业分类标准" => "008004",
                        "国资委行业分类标准" => "008005",
                        "巨潮产业细分标准" => "008006",
                        "天相行业分类标准" => "008007",
                        "全球行业分类标准" => "008008",
                        _ => "008002",
                    };
                    (
                        "/stock/p_public0002",
                        pairs(&[
                            ("indcode", "".into()),
                            ("indtype", indtype.into()),
                            ("format", "json".into()),
                        ]),
                    )
                }
                "stock_profile_cninfo" => {
                    ("/sysapi/p_sysapi1133", pairs(&[("scode", symbol.into())]))
                }
                _ => ("/sysapi/p_sysapi1134", pairs(&[("scode", symbol.into())])),
            };
            let response =
                post_json(&client, &format!("{CNINFO_API}{path}"), &params, false).await?;
            let rows = as_rows(&response)?;
            Ok(Value::Array(rows))
        }
        "stock_report_disclosure" => {
            let period = arg(p, "period", "2021年报");
            let year = period.get(..4).unwrap_or("2021");
            let suffix = if period.contains("一季") {
                "03-31"
            } else if period.contains("半年") {
                "06-30"
            } else if period.contains("三季") {
                "09-30"
            } else {
                "12-31"
            };
            let market = match arg(p, "market", "沪深京") {
                "深市" => "sz",
                "深主板" => "szmb",
                "创业板" => "szcn",
                "沪市" => "sh",
                "沪主板" => "shmb",
                "科创板" => "shkcp",
                "北交所" => "bj",
                _ => "szsh",
            };
            let response = post_json(
                &client,
                "http://www.cninfo.com.cn/new/information/getPrbookInfo",
                &pairs(&[
                    ("sectionTime", format!("{year}-{suffix}")),
                    ("firstTime", "".into()),
                    ("lastTime", "".into()),
                    ("market", market.into()),
                    ("stockCode", "".into()),
                    ("orderClos", "".into()),
                    ("isDesc", "".into()),
                    ("pagesize", "10000".into()),
                    ("pagenum", "1".into()),
                ]),
                false,
            )
            .await?;
            as_rows(&response).map(Value::Array)
        }
        "stock_zh_a_disclosure_report_cninfo" | "stock_zh_a_disclosure_relation_cninfo" => {
            let market = match arg(p, "market", "沪深京") {
                "港股" => "hke",
                "三板" => "third",
                "基金" => "fund",
                "债券" => "bond",
                "监管" => "regulator",
                "预披露" => "pre_disclosure",
                _ => "szse",
            };
            let start = date_filter(arg(p, "start_date", "20230618"))?;
            let end = date_filter(arg(p, "end_date", "20231219"))?;
            let startend = format!("{start}~{end}");
            let mut output = Vec::new();
            for page in 1..=10 {
                let mut query = vec![
                    ("pageNum".into(), page.to_string()),
                    ("pageSize".into(), "30".into()),
                    ("column".into(), market.into()),
                    (
                        "tabName".into(),
                        if function == "stock_zh_a_disclosure_relation_cninfo" {
                            "relation"
                        } else {
                            "fulltext"
                        }
                        .into(),
                    ),
                    ("plate".into(), "".into()),
                    ("stock".into(), arg(p, "symbol", "000001").into()),
                    ("searchkey".into(), arg(p, "keyword", "").into()),
                    ("secid".into(), "".into()),
                    ("category".into(), arg(p, "category", "").into()),
                    ("trade".into(), "".into()),
                    ("seDate".into(), startend.clone()),
                    ("sortName".into(), "".into()),
                    ("sortType".into(), "".into()),
                    ("isHLtitle".into(), "true".into()),
                ];
                let response = post_json(
                    &client,
                    "http://www.cninfo.com.cn/new/hisAnnouncement/query",
                    &query,
                    true,
                )
                .await?;
                let rows = response
                    .get("announcements")
                    .and_then(Value::as_array)
                    .ok_or_else(|| "巨潮资讯公告响应缺少 announcements".to_string())?;
                if rows.is_empty() {
                    break;
                }
                output.extend(rows.iter().cloned());
                if let Some((_, value)) = query.iter_mut().find(|(key, _)| key == "pageNum") {
                    *value = (page + 1).to_string();
                }
            }
            Ok(Value::Array(output))
        }
        "stock_management_change_ths" | "stock_shareholder_change_ths" | "stock_zyjs_ths" => {
            let symbol = arg(
                p,
                "symbol",
                if function == "stock_zyjs_ths" {
                    "000066"
                } else {
                    "688981"
                },
            );
            let path = if function == "stock_zyjs_ths" {
                "operate.html"
            } else {
                "event.html"
            };
            let url = format!("https://basic.10jqka.com.cn/new/{symbol}/{path}");
            let response = client
                .get(&url)
                .header(
                    "Referer",
                    format!("https://basic.10jqka.com.cn/new/{symbol}/"),
                )
                .send()
                .await
                .map_err(|e| format!("请求 {url} 失败: {e}"))?
                .error_for_status()
                .map_err(|e| format!("请求 {url} 返回错误状态: {e}"))?;
            let html = response.text().await.map_err(|e| e.to_string())?;
            html_rows(&html, function, symbol)
        }
        _ => Err(format!("未实现的财务函数: {function}")),
    }
}

fn html_rows(html: &str, function: &str, symbol: &str) -> Result<Value, String> {
    if function == "stock_zyjs_ths" {
        let mut row = Map::new();
        let mut remaining = html;
        while let Some(start) = remaining.find("<li") {
            remaining = &remaining[start..];
            let Some(open_end) = remaining.find('>') else {
                break;
            };
            remaining = &remaining[open_end + 1..];
            let Some(end) = remaining.find("</li>") else {
                break;
            };
            let content = plain_text(&remaining[..end]);
            remaining = &remaining[end + 5..];
            if let Some((key, value)) = content.split_once('：') {
                row.insert(
                    key.trim().to_string(),
                    Value::String(value.trim().to_string()),
                );
            }
        }
        if row.is_empty() {
            return Err("同花顺主营介绍页面没有识别到 li 字段".into());
        }
        row.insert("股票代码".into(), Value::String(symbol.to_string()));
        return Ok(Value::Array(vec![Value::Object(row)]));
    }
    let mut rows = Vec::new();
    let mut headers: Vec<String> = Vec::new();
    let mut remaining = html;
    while let Some(start) = remaining.find("<tr") {
        remaining = &remaining[start..];
        let Some(end) = remaining.find("</tr>") else {
            break;
        };
        let tr = &remaining[..end];
        remaining = &remaining[end + 5..];
        let mut cells = Vec::new();
        let mut is_header = false;
        for tag in ["th", "td"] {
            let mut cell_text = tr;
            let mut tag_cells = Vec::new();
            while let Some(start) = cell_text.find(&format!("<{tag}")) {
                cell_text = &cell_text[start..];
                let Some(open_end) = cell_text.find('>') else {
                    break;
                };
                cell_text = &cell_text[open_end + 1..];
                let close = format!("</{tag}>");
                let Some(end) = cell_text.find(&close) else {
                    break;
                };
                tag_cells.push(plain_text(&cell_text[..end]));
                cell_text = &cell_text[end + close.len()..];
            }
            if !tag_cells.is_empty() {
                cells = tag_cells;
                is_header = tag == "th";
                break;
            }
        }
        if cells.is_empty() {
            continue;
        }
        if is_header {
            headers = cells;
            continue;
        }
        let mut row = Map::new();
        for (index, value) in cells.into_iter().enumerate() {
            let name = headers
                .get(index)
                .filter(|header| !header.is_empty())
                .cloned()
                .unwrap_or_else(|| format!("列{}", index + 1));
            row.insert(name, Value::String(value));
        }
        rows.push(Value::Object(row));
    }
    if rows.is_empty() && html.is_empty() {
        return Err(format!("{function} 返回空页面"));
    }
    Ok(Value::Array(rows))
}

fn plain_text(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    for character in html.chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(character),
            _ => {}
        }
    }
    text.replace("&nbsp;", "")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .trim()
        .to_string()
}

pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    const FUNCTIONS: &[&str] = &[
        "stock_allotment_cninfo",
        "stock_zh_a_disclosure_relation_cninfo",
        "stock_zh_a_disclosure_report_cninfo",
        "stock_financial_hk_analysis_indicator_em",
        "stock_financial_hk_report_em",
        "stock_balance_sheet_ths",
        "stock_cash_flow_sheet_ths",
        "stock_financial_key_indicator_ths",
        "stock_management_change_ths",
        "stock_profit_sheet_ths",
        "stock_shareholder_change_ths",
        "stock_financial_us_analysis_indicator_em",
        "stock_financial_us_report_em",
        "stock_zh_a_gbjg_em",
        "stock_industry_category_cninfo",
        "stock_industry_change_cninfo",
        "stock_ipo_summary_cninfo",
        "stock_profile_cninfo",
        "stock_lrb_em",
        "stock_xjll_em",
        "stock_zcfz_bj_em",
        "stock_zcfz_em",
        "stock_share_change_cninfo",
        "stock_sy_em",
        "stock_sy_hy_em",
        "stock_sy_jz_em",
        "stock_sy_profile_em",
        "stock_sy_yq_em",
        "stock_balance_sheet_by_report_delisted_em",
        "stock_balance_sheet_by_report_em",
        "stock_balance_sheet_by_yearly_em",
        "stock_cash_flow_sheet_by_quarterly_em",
        "stock_cash_flow_sheet_by_report_delisted_em",
        "stock_cash_flow_sheet_by_report_em",
        "stock_cash_flow_sheet_by_yearly_em",
        "stock_profit_sheet_by_quarterly_em",
        "stock_profit_sheet_by_report_delisted_em",
        "stock_profit_sheet_by_report_em",
        "stock_profit_sheet_by_yearly_em",
        "stock_yjbb_em",
        "stock_report_disclosure",
        "stock_yjkb_em",
        "stock_yjyg_em",
        "stock_yysj_em",
        "stock_zygc_em",
        "stock_zyjs_ths",
    ];
    if !FUNCTIONS.contains(&function) {
        return Ok(None);
    }
    run(function, params).await.map(friendly_columns).map(Some)
}

fn friendly_columns(value: Value) -> Value {
    let aliases = [
        ("SECURITY_CODE", "股票代码"),
        ("SECURITY_NAME_ABBR", "股票简称"),
        ("SECUCODE", "证券代码"),
        ("NOTICE_DATE", "公告日期"),
        ("REPORT_DATE", "报告日期"),
        ("REPORTDATE", "报告期"),
        ("REPORT_TYPE", "报告类型"),
        ("DATE_TYPE_CODE", "报告期类型"),
        ("END_DATE", "截止日期"),
        ("ORG_NAME", "机构名称"),
        ("INDUSTRY_NAME", "所处行业"),
        ("REPORT", "报告期名称"),
        ("STD_ITEM_CODE", "项目代码"),
        ("AMOUNT", "金额"),
        ("ITEM_NAME", "项目名称"),
    ];
    let Value::Array(rows) = value else {
        return value;
    };
    Value::Array(
        rows.into_iter()
            .map(|row| {
                let Value::Object(object) = row else {
                    return row;
                };
                let mut normalized = Map::new();
                for (key, value) in object {
                    let name = aliases
                        .iter()
                        .find(|(source, _)| *source == key)
                        .map(|(_, destination)| *destination)
                        .unwrap_or(key.as_str());
                    normalized.insert(name.to_string(), value);
                }
                Value::Object(normalized)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::HashMap;

    #[test]
    fn extracts_eastmoney_and_cninfo_tabular_rows() {
        let eastmoney = json!({"result": {"data": [{"SECURITY_CODE": "600000"}]}});
        assert_eq!(
            as_rows(&eastmoney).unwrap(),
            vec![json!({"SECURITY_CODE": "600000"})]
        );
        let cninfo = json!({"records": [{"scode": "600000"}]});
        assert_eq!(as_rows(&cninfo).unwrap(), vec![json!({"scode": "600000"})]);
    }

    #[test]
    fn aes_and_base64_match_aes_128_known_vector() {
        let mut block = [
            0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd,
            0xee, 0xff,
        ];
        let key = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f,
        ];
        aes128_encrypt(&mut block, &key);
        assert_eq!(
            block,
            [
                0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30, 0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4,
                0xc5, 0x5a,
            ]
        );
        assert_eq!(base64_encode(&[0x4d, 0x61, 0x6e]), "TWFu");
    }

    #[test]
    fn reports_unknown_functions_without_dispatching() {
        let params = HashMap::new();
        assert_eq!(
            futures::executor::block_on(dispatch("not_a_finance_api", &params)).unwrap(),
            None
        );
    }
}
