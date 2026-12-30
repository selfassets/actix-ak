use super::StockParams;
use chrono::{Local, NaiveDate, Utc};
use scraper::{Html, Selector};
use serde_json::{json, Map, Value};

const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    let data = match function {
        "stock_a_below_net_asset_statistics" => {
            stock_a_below_net_asset_statistics(param(params, "symbol", "全部A股")).await?
        }
        "stock_a_high_low_statistics" => {
            stock_a_high_low_statistics(param(params, "symbol", "all")).await?
        }
        "stock_hk_indicator_eniu" => {
            stock_hk_indicator_eniu(
                param(params, "symbol", "hk01093"),
                param(params, "indicator", "市盈率"),
            )
            .await?
        }
        "stock_market_pe_lg" => stock_market_pe_lg(param(params, "symbol", "深证")).await?,
        "stock_index_pe_lg" => stock_index_pe_lg(param(params, "symbol", "沪深300")).await?,
        "stock_market_pb_lg" => stock_market_pb_lg(param(params, "symbol", "上证")).await?,
        "stock_index_pb_lg" => stock_index_pb_lg(param(params, "symbol", "上证50")).await?,
        "stock_a_all_pb" => stock_a_all_pb().await?,
        "stock_buffett_index_lg" => stock_buffett_index_lg().await?,
        "stock_a_congestion_lg" => stock_a_congestion_lg().await?,
        "stock_ebs_lg" => stock_ebs_lg().await?,
        "stock_a_gxl_lg" => stock_a_gxl_lg(param(params, "symbol", "上证A股")).await?,
        "stock_hk_gxl_lg" => stock_hk_gxl_lg().await?,
        "stock_hk_valuation_baidu" => {
            baidu_valuation(
                "hk",
                param(params, "symbol", "06969"),
                param(params, "indicator", "总市值"),
                param(params, "period", "近一年"),
                true,
            )
            .await?
        }
        "stock_market_activity_legu" => stock_market_activity_legu().await?,
        "stock_a_ttm_lyr" => stock_a_ttm_lyr().await?,
        "stock_us_valuation_baidu" => {
            baidu_valuation(
                "us",
                param(params, "symbol", "NVDA"),
                param(params, "indicator", "总市值"),
                param(params, "period", "近一年"),
                false,
            )
            .await?
        }
        "stock_value_em" => stock_value_em(param(params, "symbol", "300766")).await?,
        "stock_zh_valuation_baidu" => {
            baidu_valuation(
                "ab",
                param(params, "symbol", "002044"),
                param(params, "indicator", "总市值"),
                param(params, "period", "近一年"),
                false,
            )
            .await?
        }
        "stock_zh_vote_baidu" => {
            stock_zh_vote_baidu(
                param(params, "symbol", "000001"),
                param(params, "indicator", "指数"),
            )
            .await?
        }
        _ => return Ok(None),
    };
    Ok(Some(data))
}

fn param<'a>(params: &'a StockParams, name: &str, default: &'a str) -> &'a str {
    params.get(name).map(String::as_str).unwrap_or(default)
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .cookie_store(true)
        .build()
        .map_err(|e| format!("构建估值接口 HTTP 客户端失败: {e}"))
}

async fn get_json(
    client: &reqwest::Client,
    url: &str,
    query: &[(String, String)],
    referer: Option<&str>,
) -> Result<Value, String> {
    let mut request = client.get(url).query(query);
    if let Some(referer) = referer {
        request = request.header("Referer", referer);
    }
    let response = request
        .send()
        .await
        .map_err(|e| format!("请求估值数据失败 ({url}): {e}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("读取估值响应失败 ({url}): {e}"))?;
    if !status.is_success() {
        return Err(format!("估值接口 {url} 返回 HTTP {status}: {body}"));
    }
    serde_json::from_str(&body).map_err(|e| format!("解析估值接口 JSON 失败 ({url}): {e}"))
}

async fn get_text(client: &reqwest::Client, url: &str) -> Result<String, String> {
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求估值页面失败 ({url}): {e}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("读取估值页面失败 ({url}): {e}"))?;
    if !status.is_success() {
        return Err(format!("估值页面 {url} 返回 HTTP {status}"));
    }
    Ok(body)
}

fn json_rows(value: &Value, path: &[&str], source: &str) -> Result<Vec<Value>, String> {
    let mut current = value;
    for key in path {
        current = current
            .get(*key)
            .ok_or_else(|| format!("{source}响应缺少字段 {key}"))?;
    }
    current
        .as_array()
        .cloned()
        .ok_or_else(|| format!("{source}响应中的数据不是数组"))
}

fn object_rows(rows: Vec<Value>) -> Value {
    Value::Array(
        rows.into_iter()
            .filter(|row| row.is_object())
            .collect::<Vec<_>>(),
    )
}

fn date_only(value: &Value) -> Value {
    let Some(text) = value.as_str() else {
        return value.clone();
    };
    if let Ok(timestamp) = chrono::DateTime::parse_from_rfc3339(text) {
        return Value::String(
            (timestamp.with_timezone(&Utc) + chrono::Duration::hours(8))
                .format("%Y-%m-%d")
                .to_string(),
        );
    }
    let date = text
        .split('T')
        .next()
        .unwrap_or(text)
        .split(' ')
        .next()
        .unwrap_or(text);
    Value::String(date.to_owned())
}

fn numeric(value: &Value) -> Value {
    match value {
        Value::String(s) => s
            .replace(',', "")
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite())
            .map(|n| json!(n))
            .unwrap_or(Value::Null),
        Value::Number(_) => value.clone(),
        Value::Null => Value::Null,
        _ => Value::Null,
    }
}

fn renamed_row(
    row: &Value,
    columns: &[(&str, &str)],
    date_keys: &[&str],
    numeric_keys: &[&str],
) -> Value {
    let mut result = Map::new();
    for (from, to) in columns {
        if let Some(value) = row.get(*from) {
            let value = if date_keys.contains(to) {
                date_only(value)
            } else if numeric_keys.contains(to) {
                numeric(value)
            } else {
                value.clone()
            };
            result.insert((*to).to_owned(), value);
        }
    }
    Value::Object(result)
}

async fn legu_json_csrf(
    page: &str,
    endpoint: &str,
    query: Vec<(String, String)>,
) -> Result<Value, String> {
    let client = client()?;
    let html = get_text(&client, page).await?;
    let doc = Html::parse_document(&html);
    let selector = Selector::parse(r#"meta[name="_csrf"]"#)
        .map_err(|e| format!("解析乐咕乐股 CSRF 选择器失败: {e}"))?;
    let csrf = doc
        .select(&selector)
        .next()
        .and_then(|meta| meta.value().attr("content"))
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("乐咕乐股页面未找到 CSRF 令牌: {page}"))?;
    let mut query = query;
    query.push(("token".to_owned(), legu_token()));
    let response = client
        .get(endpoint)
        .query(&query)
        .header("Referer", page)
        .header("X-CSRF-Token", csrf)
        .send()
        .await
        .map_err(|e| format!("请求乐咕乐股数据失败 ({endpoint}): {e}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| format!("读取乐咕乐股响应失败: {e}"))?;
    if !status.is_success() {
        return Err(format!("乐咕乐股接口返回 HTTP {status}: {body}"));
    }
    serde_json::from_str(&body).map_err(|e| format!("解析乐咕乐股响应失败: {e}"))
}

fn legu_token() -> String {
    md5_hex(Local::now().format("%Y-%m-%d").to_string().as_bytes())
}

fn md5_hex(input: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    let mut message = input.to_vec();
    let bit_len = (message.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in message.chunks_exact(64) {
        let mut words = [0u32; 16];
        for (i, bytes) in chunk.chunks_exact(4).enumerate() {
            words[i] = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | (!b & d), i),
                16..=31 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let next = b.wrapping_add(
                a.wrapping_add(f)
                    .wrapping_add(K[i])
                    .wrapping_add(words[g])
                    .rotate_left(S[i]),
            );
            (a, d, c, b) = (d, c, b, next);
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    [a0, b0, c0, d0]
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

async fn stock_a_below_net_asset_statistics(symbol: &str) -> Result<Value, String> {
    let market = match symbol {
        "全部A股" => "1",
        "沪深300" => "000300.XSHG",
        "上证50" => "000016.SH",
        "中证500" => "000905.SH",
        _ => return Err(format!("不支持的 symbol: {symbol}")),
    };
    let client = client()?;
    let data = get_json(
        &client,
        "https://legulegu.com/stockdata/below-net-asset-statistics-data",
        &[
            ("marketId".into(), market.into()),
            ("token".into(), "325843825a2745a2a8f9b9e3355cb864".into()),
        ],
        Some("https://legulegu.com/stockdata/below-net-asset-statistics"),
    )
    .await?;
    let rows = data.as_array().cloned().ok_or("破净股统计响应不是数组")?;
    let mut result: Vec<Value> = rows
        .iter()
        .map(|row| {
            let below = numeric(&row["belowNetAsset"]);
            let total = numeric(&row["totalCompany"]);
            let ratio = match (below.as_f64(), total.as_f64()) {
                (Some(a), Some(b)) if b != 0.0 => json!((a / b * 10000.0).round() / 10000.0),
                _ => Value::Null,
            };
            json!({
                "date": date_only(&row["date"]),
                "below_net_asset": below,
                "total_company": total,
                "below_net_asset_ratio": ratio
            })
        })
        .collect();
    result.sort_by_key(|row| row["date"].as_str().unwrap_or("").to_owned());
    Ok(Value::Array(result))
}

async fn stock_a_high_low_statistics(symbol: &str) -> Result<Value, String> {
    if !["all", "sz50", "hs300", "zz500"].contains(&symbol) {
        return Err(format!("不支持的 symbol: {symbol}"));
    }
    let client = client()?;
    let url =
        format!("https://www.legulegu.com/stockdata/member-ship/get-high-low-statistics/{symbol}");
    let data = get_json(&client, &url, &[], None).await?;
    let mut rows = json_rows(&data, &[], "创新高低统计")?;
    for row in &mut rows {
        if let Some(object) = row.as_object_mut() {
            object.remove("indexCode");
            if let Some(date) = object.get("date").cloned() {
                object.insert("date".into(), date_only(&date));
            }
            for key in [
                "close", "high20", "low20", "high60", "low60", "high120", "low120",
            ] {
                if let Some(value) = object.get(key).cloned() {
                    object.insert(key.into(), numeric(&value));
                }
            }
        }
    }
    rows.sort_by_key(|row| row["date"].as_str().unwrap_or("").to_owned());
    Ok(Value::Array(rows))
}

async fn stock_hk_indicator_eniu(symbol: &str, indicator: &str) -> Result<Value, String> {
    let client = client()?;
    let url = if indicator == "港股" {
        let data = get_json(
            &client,
            "https://eniu.com/static/data/stock_list.json",
            &[],
            None,
        )
        .await?;
        let list = data.as_array().cloned().ok_or("亿牛港股列表不是数组")?;
        let filtered = list
            .into_iter()
            .filter(|row| row["stock_id"].as_str().is_some_and(|s| s.contains("hk")))
            .collect();
        return Ok(object_rows(filtered));
    } else {
        let metric = match indicator {
            "市盈率" => "peh",
            "市净率" => "pbh",
            "股息率" => "dvh",
            "ROE" => "roeh",
            _ => "marketvalueh",
        };
        format!("https://eniu.com/chart/{metric}/{symbol}")
    };
    let data = get_json(&client, &url, &[], None).await?;
    Ok(object_rows(
        data.as_array().cloned().ok_or("亿牛指标响应不是数组")?,
    ))
}

fn index_code(symbol: &str) -> Result<&'static str, String> {
    match symbol {
        "上证50" => Ok("000016.SH"),
        "沪深300" => Ok("000300.SH"),
        "上证380" => Ok("000009.SH"),
        "创业板50" => Ok("399673.SZ"),
        "中证500" => Ok("000905.SH"),
        "上证180" => Ok("000010.SH"),
        "深证红利" => Ok("399324.SZ"),
        "深证100" => Ok("399330.SZ"),
        "中证1000" => Ok("000852.SH"),
        "上证红利" => Ok("000015.SH"),
        "中证100" => Ok("000903.SH"),
        "中证800" => Ok("000906.SH"),
        _ => Err(format!("不支持的指数 symbol: {symbol}")),
    }
}

fn lg_data_rows(data: &Value, path: &[&str], source: &str) -> Result<Vec<Value>, String> {
    json_rows(data, path, source)
}

async fn stock_market_pe_lg(symbol: &str) -> Result<Value, String> {
    let (page, endpoint, market, columns) = match symbol {
        "上证" => (
            "https://legulegu.com/stockdata/shanghaiPE",
            "https://legulegu.com/api/stock-data/market-pe",
            "1",
            vec![("date", "日期"), ("close", "指数"), ("pe", "平均市盈率")],
        ),
        "深证" => (
            "https://legulegu.com/stockdata/shenzhenPE",
            "https://legulegu.com/api/stock-data/market-pe",
            "2",
            vec![("date", "日期"), ("close", "指数"), ("pe", "平均市盈率")],
        ),
        "创业板" => (
            "https://legulegu.com/stockdata/cybPE",
            "https://legulegu.com/api/stock-data/market-pe",
            "4",
            vec![("date", "日期"), ("close", "指数"), ("pe", "平均市盈率")],
        ),
        "科创版" => (
            "https://legulegu.com/stockdata/ke-chuang-ban-pe",
            "https://legulegu.com/api/stockdata/get-ke-chuang-ban-pe",
            "",
            vec![("date", "日期"), ("close", "总市值"), ("pe", "市盈率")],
        ),
        _ => return Err(format!("不支持的市场 symbol: {symbol}")),
    };
    let mut query = Vec::new();
    if !market.is_empty() {
        query.push(("marketId".into(), market.into()));
    }
    let data = legu_json_csrf(page, endpoint, query).await?;
    let rows = lg_data_rows(&data, &["data"], "乐咕市盈率")?;
    Ok(Value::Array(
        rows.iter()
            .map(|row| {
                renamed_row(
                    row,
                    &columns,
                    &["日期"],
                    &["指数", "总市值", "平均市盈率", "市盈率"],
                )
            })
            .collect(),
    ))
}

async fn stock_index_pe_lg(symbol: &str) -> Result<Value, String> {
    let code = index_code(symbol)?;
    let data = legu_json_csrf(
        "https://legulegu.com/stockdata/sz50-ttm-lyr",
        "https://legulegu.com/api/stockdata/index-basic-pe",
        vec![("indexCode".into(), code.into())],
    )
    .await?;
    let columns = [
        ("date", "日期"),
        ("close", "指数"),
        ("lyrPe", "等权静态市盈率"),
        ("addLyrPe", "静态市盈率"),
        ("middleLyrPe", "静态市盈率中位数"),
        ("ttmPe", "等权滚动市盈率"),
        ("addTtmPe", "滚动市盈率"),
        ("middleTtmPe", "滚动市盈率中位数"),
    ];
    Ok(Value::Array(
        lg_data_rows(&data, &["data"], "乐咕指数市盈率")?
            .iter()
            .map(|row| {
                renamed_row(
                    row,
                    &columns,
                    &["日期"],
                    &[
                        "指数",
                        "等权静态市盈率",
                        "静态市盈率",
                        "静态市盈率中位数",
                        "等权滚动市盈率",
                        "滚动市盈率",
                        "滚动市盈率中位数",
                    ],
                )
            })
            .collect(),
    ))
}

async fn stock_market_pb_lg(symbol: &str) -> Result<Value, String> {
    let (market, page) = match symbol {
        "上证" => ("1", "https://legulegu.com/stockdata/shanghaiPB"),
        "深证" => ("2", "https://legulegu.com/stockdata/shenzhenPB"),
        "创业板" => ("4", "https://legulegu.com/stockdata/cybPB"),
        "科创版" => ("7", "https://legulegu.com/stockdata/ke-chuang-ban-pb"),
        _ => return Err(format!("不支持的市场 symbol: {symbol}")),
    };
    let data = legu_json_csrf(
        page,
        "https://legulegu.com/api/stockdata/index-basic-pb",
        vec![("indexCode".into(), market.into())],
    )
    .await?;
    let columns = [
        ("date", "日期"),
        ("close", "指数"),
        ("addPb", "市净率"),
        ("pb", "等权市净率"),
        ("middlePb", "市净率中位数"),
    ];
    Ok(Value::Array(
        lg_data_rows(&data, &["data"], "乐咕市场市净率")?
            .iter()
            .map(|row| {
                renamed_row(
                    row,
                    &columns,
                    &["日期"],
                    &["指数", "市净率", "等权市净率", "市净率中位数"],
                )
            })
            .collect(),
    ))
}

async fn stock_index_pb_lg(symbol: &str) -> Result<Value, String> {
    let code = index_code(symbol)?;
    let data = legu_json_csrf(
        "https://legulegu.com/stockdata/zz500-ttm-lyr",
        "https://legulegu.com/api/stockdata/index-basic-pb",
        vec![("indexCode".into(), code.into())],
    )
    .await?;
    let columns = [
        ("date", "日期"),
        ("close", "指数"),
        ("addPb", "市净率"),
        ("pb", "等权市净率"),
        ("middlePb", "市净率中位数"),
    ];
    Ok(Value::Array(
        lg_data_rows(&data, &["data"], "乐咕指数市净率")?
            .iter()
            .map(|row| {
                renamed_row(
                    row,
                    &columns,
                    &["日期"],
                    &["指数", "市净率", "等权市净率", "市净率中位数"],
                )
            })
            .collect(),
    ))
}

async fn stock_a_all_pb() -> Result<Value, String> {
    let data = legu_json_csrf(
        "https://legulegu.com/stockdata/all-pb",
        "https://legulegu.com/api/stock-data/market-index-pb",
        vec![("marketId".into(), "ALL".into())],
    )
    .await?;
    let rows = lg_data_rows(&data, &["data"], "乐咕全部A股市净率")?;
    Ok(Value::Array(
        rows.into_iter()
            .map(|mut row| {
                if let Some(obj) = row.as_object_mut() {
                    obj.remove("weightingAveragePB");
                    if let Some(date) = obj.get("date").cloned() {
                        obj.insert("date".into(), date_only(&date));
                    }
                }
                row
            })
            .collect(),
    ))
}

async fn stock_buffett_index_lg() -> Result<Value, String> {
    let data = legu_json_csrf(
        "https://legulegu.com/stockdata/marketcap-gdp",
        "https://legulegu.com/api/stockdata/marketcap-gdp/get-marketcap-gdp",
        vec![],
    )
    .await?;
    let cols = [
        ("date", "日期"),
        ("close", "收盘价"),
        ("marketCap", "总市值"),
        ("gdp", "GDP"),
        ("quantileInRecent10Years", "近十年分位数"),
        ("quantileInAllHistory", "总历史分位数"),
    ];
    let rows = lg_data_rows(&data, &["data"], "乐咕巴菲特指标")?;
    Ok(Value::Array(
        rows.iter()
            .map(|row| {
                let mut mapped = renamed_row(
                    row,
                    &cols,
                    &["日期"],
                    &["收盘价", "总市值", "GDP", "近十年分位数", "总历史分位数"],
                );
                if let Some(obj) = mapped.as_object_mut() {
                    for (_, target) in &cols {
                        obj.entry((*target).to_string()).or_insert(Value::Null);
                    }
                }
                mapped
            })
            .collect(),
    ))
}

async fn stock_a_congestion_lg() -> Result<Value, String> {
    let data = legu_json_csrf(
        "https://legulegu.com/stockdata/ashares-congestion",
        "https://legulegu.com/api/stockdata/ashares-congestion",
        vec![],
    )
    .await?;
    let cols = [
        ("date", "date"),
        ("close", "close"),
        ("congestion", "congestion"),
    ];
    Ok(Value::Array(
        lg_data_rows(&data, &["items"], "乐咕大盘拥挤度")?
            .iter()
            .map(|row| renamed_row(row, &cols, &["date"], &["close", "congestion"]))
            .collect(),
    ))
}

async fn stock_ebs_lg() -> Result<Value, String> {
    let data = legu_json_csrf(
        "https://legulegu.com/stockdata/equity-bond-spread",
        "https://legulegu.com/api/stockdata/equity-bond-spread",
        vec![("code".into(), "000300.SH".into())],
    )
    .await?;
    let mut rows = lg_data_rows(&data, &["data"], "乐咕股债利差")?;
    rows.sort_by_key(|row| row["date"].as_str().unwrap_or("").to_owned());
    let mut numeric_values = Vec::<Option<f64>>::new();
    let mut dates = Vec::<Option<NaiveDate>>::new();
    for row in &rows {
        numeric_values.push(numeric(&row["peSpread"]).as_f64());
        dates.push(row["date"].as_str().and_then(|date| {
            NaiveDate::parse_from_str(date.split('T').next().unwrap_or(date), "%Y-%m-%d").ok()
        }));
    }
    let result = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let end = dates[i];
            let start = end.and_then(|d| d.checked_sub_months(chrono::Months::new(30)));
            let samples: Vec<f64> = (0..=i)
                .filter(|&j| matches!((start, dates[j]), (Some(s), Some(d)) if d >= s))
                .filter_map(|j| numeric_values[j])
                .collect();
            let mean = if samples.is_empty() {
                Value::Null
            } else {
                json!(
                    (samples.iter().sum::<f64>() / samples.len() as f64 * 1_000_000.0).round()
                        / 1_000_000.0
                )
            };
            json!({
                "日期": date_only(&row["date"]),
                "沪深300指数": numeric(&row["close"]),
                "股债利差": numeric(&row["peSpread"]),
                "股债利差均线": mean
            })
        })
        .collect();
    Ok(Value::Array(result))
}

async fn stock_a_gxl_lg(symbol: &str) -> Result<Value, String> {
    let market = match symbol {
        "上证A股" => "shangzheng",
        "深证A股" => "shenzheng",
        "创业板" => "chuangyeban",
        "科创板" => "kechuangban",
        _ => return Err(format!("不支持的 symbol: {symbol}")),
    };
    let data = legu_json_csrf(
        "https://legulegu.com/stockdata/guxilv",
        "https://legulegu.com/api/stockdata/guxilv",
        vec![],
    )
    .await?;
    let rows = json_rows(&data, &[market], "乐咕A股股息率")?;
    let cols = [("date", "日期"), ("addDvTtm", "股息率")];
    Ok(Value::Array(
        rows.iter()
            .map(|row| renamed_row(row, &cols, &["日期"], &["股息率"]))
            .collect(),
    ))
}

async fn stock_hk_gxl_lg() -> Result<Value, String> {
    let data = legu_json_csrf(
        "https://legulegu.com/stockdata/market/hk/dv/hsi",
        "https://legulegu.com/api/stockdata/hs",
        vec![("indexCode".into(), "HSI".into())],
    )
    .await?;
    let cols = [("date", "日期"), ("dvRatio", "股息率")];
    Ok(Value::Array(
        json_rows(&data, &[], "乐咕港股股息率")?
            .iter()
            .map(|row| renamed_row(row, &cols, &["日期"], &["股息率"]))
            .collect(),
    ))
}

async fn baidu_valuation(
    market: &str,
    symbol: &str,
    indicator: &str,
    period: &str,
    use_curl_get: bool,
) -> Result<Value, String> {
    let endpoint = if use_curl_get || market == "ab" {
        "https://gushitong.baidu.com/opendata"
    } else {
        "https://finance.baidu.com/opendata"
    };
    let client = client()?;
    let query = [
        ("openapi", "1"),
        ("dspName", "iphone"),
        ("tn", "tangram"),
        ("client", "app"),
        ("query", indicator),
        ("code", symbol),
        ("word", ""),
        ("resource_id", "51171"),
        ("market", market),
        ("tag", indicator),
        ("chart_select", period),
        ("industry_select", ""),
        ("skip_industry", "1"),
        ("finClientType", "pc"),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .collect::<Vec<_>>();
    let data = get_json(&client, endpoint, &query, None).await?;
    let body = data["Result"][0]["DisplayData"]["resultData"]["tplData"]["result"]["chartInfo"][0]
        ["body"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    Ok(Value::Array(
        body.iter()
            .map(|row| {
                let date = row
                    .get(0)
                    .or_else(|| row.get("date"))
                    .unwrap_or(&Value::Null);
                let value = row
                    .get(1)
                    .or_else(|| row.get("value"))
                    .unwrap_or(&Value::Null);
                json!({"date": date_only(date), "value": numeric(value)})
            })
            .collect(),
    ))
}

async fn stock_market_activity_legu() -> Result<Value, String> {
    let client = client()?;
    let html = get_text(&client, "https://legulegu.com/stockdata/market-activity").await?;
    let document = Html::parse_document(&html);
    let label = Selector::parse(".ma-metric-label").map_err(|e| e.to_string())?;
    let metric_value = Selector::parse(".ma-metric-value").map_err(|e| e.to_string())?;
    let kpi_label = Selector::parse(".ma-kpi-label").map_err(|e| e.to_string())?;
    let kpi_value = Selector::parse(".ma-kpi-value").map_err(|e| e.to_string())?;
    let mut metrics = std::collections::HashMap::new();
    for card in document.select(&Selector::parse(".ma-metric-card").map_err(|e| e.to_string())?) {
        if let (Some(k), Some(v)) = (
            card.select(&label).next(),
            card.select(&metric_value).next(),
        ) {
            metrics.insert(
                k.text().collect::<String>().trim().to_owned(),
                v.text()
                    .collect::<String>()
                    .replace(',', "")
                    .trim()
                    .parse::<f64>()
                    .map_err(|e| format!("解析乐咕行情指标失败: {e}"))?,
            );
        }
    }
    let mut kpis = std::collections::HashMap::new();
    for card in document.select(&Selector::parse(".ma-kpi-card").map_err(|e| e.to_string())?) {
        if let (Some(k), Some(v)) = (
            card.select(&kpi_label).next(),
            card.select(&kpi_value).next(),
        ) {
            kpis.insert(
                k.text().collect::<String>().trim().to_owned(),
                v.text().collect::<String>().trim().to_owned(),
            );
        }
    }
    let meta_selector = Selector::parse(".ma-meta-line").map_err(|e| e.to_string())?;
    let update = document
        .select(&meta_selector)
        .next()
        .map(|node| node.text().collect::<String>())
        .ok_or("乐咕行情页面缺少统计日期")?;
    let date = update
        .split_once("更新时间：")
        .map(|(_, date)| date.trim())
        .ok_or("乐咕行情页面统计日期格式无法识别")?;
    let pairs = [
        ("上涨", "上涨"),
        ("涨停", "涨停"),
        ("真实涨停", "真实涨停"),
        ("st st*涨停", "ST涨停"),
        ("下跌", "下跌"),
        ("跌停", "跌停"),
        ("真实跌停", "真实跌停"),
        ("st st*跌停", "ST跌停"),
        ("平盘", "平盘"),
        ("停牌", "停牌"),
    ];
    let mut rows = Vec::new();
    for (output, key) in pairs {
        rows.push(json!({"item": output, "value": metrics.get(key).ok_or_else(|| format!("乐咕行情页面缺少指标 {key}"))?}));
    }
    rows.push(
        json!({"item": "活跃度", "value": kpis.get("上涨占比").ok_or("乐咕行情页面缺少上涨占比")?}),
    );
    rows.push(json!({"item": "统计日期", "value": date}));
    Ok(Value::Array(rows))
}

async fn stock_a_ttm_lyr() -> Result<Value, String> {
    let data = legu_json_csrf(
        "https://www.legulegu.com/stockdata/a-ttm-lyr",
        "https://legulegu.com/api/stock-data/market-ttm-lyr",
        vec![("marketId".into(), "5".into())],
    )
    .await?;
    let mut rows = lg_data_rows(&data, &["data"], "乐咕A股市盈率")?;
    for row in &mut rows {
        if let Some(obj) = row.as_object_mut() {
            if let Some(date) = obj.get("date").cloned() {
                obj.insert("date".into(), date_only(&date));
            }
        }
    }
    Ok(Value::Array(rows))
}

async fn stock_value_em(symbol: &str) -> Result<Value, String> {
    let client = client()?;
    let filter = format!(r#"(SECURITY_CODE="{symbol}")"#);
    let query = [
        ("sortColumns", "TRADE_DATE"),
        ("sortTypes", "-1"),
        ("pageSize", "5000"),
        ("pageNumber", "1"),
        ("reportName", "RPT_VALUEANALYSIS_DET"),
        ("columns", "ALL"),
        ("quoteColumns", ""),
        ("source", "WEB"),
        ("client", "WEB"),
        ("filter", &filter),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect::<Vec<_>>();
    let data = get_json(
        &client,
        "https://datacenter-web.eastmoney.com/api/data/v1/get",
        &query,
        Some("https://data.eastmoney.com/"),
    )
    .await?;
    let rows = data["result"]["data"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let columns = [
        ("TRADE_DATE", "数据日期"),
        ("CLOSE_PRICE", "当日收盘价"),
        ("CHANGE_RATE", "当日涨跌幅"),
        ("TOTAL_MARKET_CAP", "总市值"),
        ("NOTLIMITED_MARKETCAP_A", "流通市值"),
        ("TOTAL_SHARES", "总股本"),
        ("FREE_SHARES_A", "流通股本"),
        ("PE_TTM", "PE(TTM)"),
        ("PE_LAR", "PE(静)"),
        ("PB_MRQ", "市净率"),
        ("PEG_CAR", "PEG值"),
        ("PCF_OCF_TTM", "市现率"),
        ("PS_TTM", "市销率"),
    ];
    let mut result: Vec<Value> = rows
        .iter()
        .map(|row| {
            renamed_row(
                row,
                &columns,
                &["数据日期"],
                &[
                    "当日收盘价",
                    "当日涨跌幅",
                    "总市值",
                    "流通市值",
                    "总股本",
                    "流通股本",
                    "PE(TTM)",
                    "PE(静)",
                    "市净率",
                    "PEG值",
                    "市现率",
                    "市销率",
                ],
            )
        })
        .collect();
    result.sort_by_key(|row| row["数据日期"].as_str().unwrap_or("").to_owned());
    Ok(Value::Array(result))
}

async fn stock_zh_vote_baidu(symbol: &str, indicator: &str) -> Result<Value, String> {
    let finance_type = match indicator {
        "股票" => "stock",
        "指数" => "index",
        _ => return Err(format!("不支持的 indicator: {indicator}")),
    };
    let client = client()?;
    let mut rows = Vec::new();
    for (period, label) in [
        ("day", "日"),
        ("week", "周"),
        ("month", "月"),
        ("year", "年"),
    ] {
        let query = [
            ("code", symbol),
            ("market", "ab"),
            ("finance_type", finance_type),
            ("select_type", period),
            ("from_smart_app", "0"),
            ("method", "query"),
            ("finClientType", "pc"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect::<Vec<_>>();
        let data = get_json(
            &client,
            "https://finance.pae.baidu.com/vapi/v1/stockvoterecords",
            &query,
            None,
        )
        .await?;
        let votes = json_rows(&data, &["Result", "voteRecords", "voteRes"], "百度投票")?;
        let row = votes
            .iter()
            .find(|row| row["type"].as_str() == Some(period))
            .ok_or_else(|| format!("百度投票响应缺少 {period} 周期"))?;
        let value = |keys: &[&str]| {
            keys.iter()
                .find_map(|key| row.get(*key).cloned())
                .ok_or_else(|| format!("百度投票响应缺少字段: {}", keys.join("/")))
        };
        rows.push(json!({
            "周期": label,
            "看涨": value(&["voteUp", "up", "bullish", "看涨"])?,
            "看跌": value(&["voteDown", "down", "bearish", "看跌"])?,
            "看涨比例": value(&[
                "voteUpRate",
                "voteUpRatio",
                "upRatio",
                "bullishRatio",
                "看涨比例",
            ])?,
            "看跌比例": value(&[
                "voteDownRate",
                "voteDownRatio",
                "downRatio",
                "bearishRatio",
                "看跌比例",
            ])?
        }));
    }
    Ok(Value::Array(rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_token_matches_standard_digest() {
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
    }

    #[test]
    fn tabular_helpers_normalize_values_and_dates() {
        assert_eq!(numeric(&json!("1,234.50")), json!(1234.5));
        assert_eq!(numeric(&json!("not numeric")), Value::Null);
        assert_eq!(
            date_only(&json!("2025-01-02T03:04:05Z")),
            json!("2025-01-02")
        );
        assert_eq!(
            date_only(&json!("2025-01-02T20:04:05Z")),
            json!("2025-01-03")
        );
        assert_eq!(
            date_only(&json!("2025-01-02T20:04:05+08:00")),
            json!("2025-01-02")
        );
    }
}
