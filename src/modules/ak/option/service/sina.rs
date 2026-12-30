use super::{get_json, get_text, json_rows, jsonp_value, query_value, string_value, OptionQuery};
use scraper::{Html, Selector};
use serde_json::{json, Map, Value};

const OPTION_DATA_URL: &str =
    "https://stock.finance.sina.com.cn/futures/api/openapi.php/OptionService.getOptionData";
const STOCK_OPTION_URL: &str =
    "https://stock.finance.sina.com.cn/futures/api/openapi.php/StockOptionService";
const KLINE_URL: &str =
    "https://stock.finance.sina.com.cn/futures/api/openapi.php/StockOptionDaylineService";

pub(super) async fn dispatch(function: &str, query: OptionQuery) -> Result<Vec<Value>, String> {
    match function {
        "option_commodity_contract_sina" => commodity_contracts(&query).await,
        "option_commodity_contract_table_sina" => commodity_contract_table(&query).await,
        "option_commodity_hist_sina" => commodity_history(&query).await,
        "option_cffex_sz50_list_sina" => cffex_list("ho", 0).await,
        "option_cffex_hs300_list_sina" => cffex_list("io", 1).await,
        "option_cffex_zz1000_list_sina" => cffex_list("mo", 2).await,
        "option_cffex_sz50_realtime_sina" => cffex_realtime("ho", &query).await,
        "option_cffex_hs300_realtime_sina" => cffex_realtime("io", &query).await,
        "option_cffex_zz1000_realtime_sina" => cffex_realtime("mo", &query).await,
        "option_cffex_sz50_daily_sina"
        | "option_cffex_hs300_daily_sina"
        | "option_cffex_zz1000_daily_sina" => cffex_daily(function, &query).await,
        "option_sse_list_sina" => sse_list(&query).await,
        "option_sse_expire_day_sina" => sse_expire(&query).await,
        "option_sse_codes_sina" => sse_codes(&query).await,
        "option_sse_realtime_sina" => sse_quote(&query, "CON_OP_", &SSE_OPTION_FIELDS).await,
        "option_sse_underlying_realtime_sina" => {
            sse_quote(&query, "", &SSE_UNDERLYING_FIELDS).await
        }
        "option_sse_greeks_sina" => sse_greeks(&query).await,
        "option_sse_min_sina" => sse_minute(&query, false).await,
        "option_sse_daily_sina" => sse_daily(&query).await,
        "option_finance_min_sina" => sse_minute(&query, true).await,
        _ => Err(format!("未实现的新浪期权接口: {function}")),
    }
}

async fn cffex_list(product: &str, index: usize) -> Result<Vec<Value>, String> {
    let path = match product {
        "ho" => "/futures/view/optionsCffexDP.php/ho/cffex",
        "mo" => "/futures/view/optionsCffexDP.php/mo/cffex",
        _ => "/futures/view/optionsCffexDP.php",
    };
    let html = get_text(&format!("https://stock.finance.sina.com.cn{path}"), &[]).await?;
    let document = Html::parse_document(&html);
    let symbol_selector =
        Selector::parse("#option_symbol li").map_err(|error| error.to_string())?;
    let contract_selector =
        Selector::parse("#option_suffix li").map_err(|error| error.to_string())?;
    let symbols: Vec<String> = document
        .select(&symbol_selector)
        .map(|node| node.text().collect::<String>().trim().to_string())
        .collect();
    let symbol = symbols
        .get(index)
        .cloned()
        .ok_or_else(|| "新浪期权页面未返回合约品种".to_string())?;
    Ok(document
        .select(&contract_selector)
        .map(|node| json!({"品种": symbol, "合约": node.text().collect::<String>().trim()}))
        .collect())
}

async fn cffex_realtime(product: &str, query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(
        query.symbol.as_ref(),
        match product {
            "ho" => "ho2303",
            "io" => "io2204",
            _ => "mo2208",
        },
    );
    let params = [
        ("type", "futures".to_string()),
        ("product", product.to_string()),
        ("exchange", "cffex".to_string()),
        ("pinzhong", symbol),
    ];
    let text = get_text(OPTION_DATA_URL, &params).await?;
    let json = jsonp_value(&text)?;
    let data = json.pointer("/result/data").cloned().unwrap_or(Value::Null);
    Ok(combine_call_put(
        data.get("up").unwrap_or(&Value::Null),
        data.get("down").unwrap_or(&Value::Null),
    ))
}

fn combine_call_put(calls: &Value, puts: &Value) -> Vec<Value> {
    let call_fields = [
        "看涨合约-买量",
        "看涨合约-买价",
        "看涨合约-最新价",
        "看涨合约-卖价",
        "看涨合约-卖量",
        "看涨合约-持仓量",
        "看涨合约-涨跌",
        "行权价",
        "看涨合约-标识",
    ];
    let put_fields = [
        "看跌合约-买量",
        "看跌合约-买价",
        "看跌合约-最新价",
        "看跌合约-卖价",
        "看跌合约-卖量",
        "看跌合约-持仓量",
        "看跌合约-涨跌",
        "看跌合约-标识",
    ];
    let calls = json_rows(calls);
    let puts = json_rows(puts);
    (0..calls.len().max(puts.len()))
        .map(|index| {
            let mut item = Map::new();
            if let Some(values) = calls.get(index).and_then(Value::as_array) {
                for (field, value) in call_fields.iter().zip(values) {
                    item.insert((*field).to_string(), value.clone());
                }
            }
            if let Some(values) = puts.get(index).and_then(Value::as_array) {
                for (field, value) in put_fields.iter().zip(values) {
                    item.insert((*field).to_string(), value.clone());
                }
            }
            Value::Object(item)
        })
        .collect()
}

async fn cffex_daily(function: &str, query: &OptionQuery) -> Result<Vec<Value>, String> {
    let default_symbol = match function {
        "option_cffex_hs300_daily_sina" => "io2202P4350",
        "option_cffex_zz1000_daily_sina" => "mo2208P6200",
        _ => "ho2303P2350",
    };
    let symbol = query_value(query.symbol.as_ref(), default_symbol);
    let params = [("symbol", symbol.clone())];
    let text = get_text(
        "https://stock.finance.sina.com.cn/futures/api/jsonp.php/var%20_option=/FutureOptionAllService.getOptionDayline",
        &params,
    )
    .await?;
    let json = jsonp_value(&text)?;
    Ok(ohlcv_rows(&json))
}

async fn sse_list(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "50ETF");
    let exchange = query_value(query.exchange.as_ref(), "null");
    let params = [("exchange", exchange), ("cate", symbol)];
    let json = get_json(&format!("{STOCK_OPTION_URL}.getStockName"), &params).await?;
    let months = json
        .pointer("/result/data/contractMonth")
        .map(json_rows)
        .unwrap_or_default();
    Ok(months
        .iter()
        .skip(1)
        .map(|month| json!({"到期月份": string_value(month).replace('-', "")}))
        .collect())
}

async fn sse_expire(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let trade_date = query_value(query.trade_date.as_ref(), "202610");
    if trade_date.len() < 6 {
        return Err("trade_date 至少需要 YYYYMM 格式".to_string());
    }
    let symbol = query_value(query.symbol.as_ref(), "50ETF");
    let exchange = query_value(query.exchange.as_ref(), "null");
    let date = format!("{}-{}", &trade_date[..4], &trade_date[4..]);
    let mut json = sse_remainder(&exchange, &symbol, &date).await?;
    if json
        .pointer("/result/data/remainderDays")
        .and_then(Value::as_i64)
        .is_some_and(|days| days < 0)
    {
        json = sse_remainder(&exchange, &format!("XD{symbol}"), &date).await?;
    }
    let data = json.pointer("/result/data").unwrap_or(&Value::Null);
    if data.is_null() || data.as_object().is_some_and(Map::is_empty) {
        return Ok(Vec::new());
    }
    Ok(vec![json!({
        "到期日": data.get("expireDay").cloned().unwrap_or(Value::Null),
        "剩余天数": data.get("remainderDays").cloned().unwrap_or(Value::Null),
    })])
}

async fn sse_remainder(exchange: &str, symbol: &str, date: &str) -> Result<Value, String> {
    let params = [
        ("exchange", exchange.to_string()),
        ("cate", symbol.to_string()),
        ("date", date.to_string()),
    ];
    get_json(&format!("{STOCK_OPTION_URL}.getRemainderDay"), &params).await
}

async fn sse_codes(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "看涨期权");
    let date = query_value(query.trade_date.as_ref(), "202610");
    let underlying = query_value(query.underlying.as_ref(), "510050");
    let direction = if symbol == "看跌期权" {
        "DOWN"
    } else {
        "UP"
    };
    let suffix = date
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();
    let url = format!("https://hq.sinajs.cn/list=OP_{direction}_{underlying}_{suffix}");
    let text = get_text(&url, &[]).await?;
    let codes = text
        .split('=')
        .nth(1)
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .split(',')
        .filter_map(|field| field.strip_prefix("CON_OP_"))
        .enumerate()
        .map(|(index, code)| json!({"序号": index + 1, "期权代码": code}))
        .collect();
    Ok(codes)
}

const SSE_OPTION_FIELDS: [&str; 43] = [
    "买量",
    "买价",
    "最新价",
    "卖价",
    "卖量",
    "持仓量",
    "涨幅",
    "行权价",
    "昨收价",
    "开盘价",
    "涨停价",
    "跌停价",
    "申卖价五",
    "申卖量五",
    "申卖价四",
    "申卖量四",
    "申卖价三",
    "申卖量三",
    "申卖价二",
    "申卖量二",
    "申卖价一",
    "申卖量一",
    "申买价一",
    "申买量一",
    "申买价二",
    "申买量二",
    "申买价三",
    "申买量三",
    "申买价四",
    "申买量四",
    "申买价五",
    "申买量五",
    "行情时间",
    "主力合约标识",
    "状态码",
    "标的证券类型",
    "标的股票",
    "期权合约简称",
    "振幅",
    "最高价",
    "最低价",
    "成交量",
    "成交额",
];
const SSE_UNDERLYING_FIELDS: [&str; 33] = [
    "证券简称",
    "今日开盘价",
    "昨日收盘价",
    "最近成交价",
    "最高成交价",
    "最低成交价",
    "买入价",
    "卖出价",
    "成交数量",
    "成交金额",
    "买数量一",
    "买价位一",
    "买数量二",
    "买价位二",
    "买数量三",
    "买价位三",
    "买数量四",
    "买价位四",
    "买数量五",
    "买价位五",
    "卖数量一",
    "卖价位一",
    "卖数量二",
    "卖价位二",
    "卖数量三",
    "卖价位三",
    "卖数量四",
    "卖价位四",
    "卖数量五",
    "卖价位五",
    "行情日期",
    "行情时间",
    "停牌状态",
];

async fn sse_quote(
    query: &OptionQuery,
    prefix: &str,
    fields: &[&str],
) -> Result<Vec<Value>, String> {
    let symbol = query_value(
        query.symbol.as_ref(),
        if prefix == "CON_OP_" {
            "10003720"
        } else {
            "sh510300"
        },
    );
    let url = format!("https://hq.sinajs.cn/list={prefix}{symbol}");
    let text = get_text(&url, &[]).await?;
    let values = quote_values(&text);
    Ok(fields
        .iter()
        .zip(values.iter())
        .map(|(field, value)| json!({"字段": field, "值": value}))
        .collect())
}

async fn sse_greeks(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "10003045");
    let text = get_text(&format!("https://hq.sinajs.cn/list=CON_SO_{symbol}"), &[]).await?;
    let mut values = quote_values(&text);
    if values.len() > 4 {
        values = std::iter::once(values[0].clone())
            .chain(values.drain(4..))
            .collect();
    }
    let fields = [
        "期权合约简称",
        "成交量",
        "Delta",
        "Gamma",
        "Theta",
        "Vega",
        "隐含波动率",
        "最高价",
        "最低价",
        "交易代码",
        "行权价",
        "最新价",
        "理论价值",
    ];
    Ok(fields
        .iter()
        .zip(values.iter())
        .map(|(field, value)| json!({"字段": field, "值": value}))
        .collect())
}

fn quote_values(text: &str) -> Vec<String> {
    text.split_once('"')
        .and_then(|(_, data)| data.rsplit_once('"').map(|(data, _)| data))
        .unwrap_or_default()
        .split(',')
        .map(str::to_string)
        .collect()
}

async fn sse_minute(query: &OptionQuery, five_days: bool) -> Result<Vec<Value>, String> {
    let symbol = query_value(
        query.symbol.as_ref(),
        if five_days { "10002530" } else { "10003720" },
    );
    let method = if five_days {
        "getFiveDayLine"
    } else {
        "getOptionMinline"
    };
    let params = [("symbol", format!("CON_OP_{symbol}"))];
    let json = get_json(&format!("{KLINE_URL}.{method}"), &params).await?;
    let rows = json
        .pointer("/result/data")
        .map(json_rows)
        .unwrap_or_default();
    if five_days {
        return Ok(rows
            .iter()
            .flat_map(json_rows)
            .map(|row| {
                array_as_object(
                    &row,
                    &["time", "price", "volume", "unused", "average_price", "date"],
                )
            })
            .map(|mut row| {
                if let Some(object) = row.as_object_mut() {
                    object.remove("unused");
                }
                row
            })
            .collect());
    }
    Ok(rows
        .iter()
        .map(|row| array_as_object(row, &["时间", "价格", "成交", "持仓", "均价", "日期"]))
        .collect())
}

async fn sse_daily(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "10003889");
    let params = [("symbol", format!("CON_OP_{symbol}"))];
    let text = get_text(
        "https://stock.finance.sina.com.cn/futures/api/jsonp_v2.php//StockOptionDaylineService.getSymbolInfo",
        &params,
    )
    .await?;
    let json = jsonp_value(&text)?;
    Ok(ohlcv_rows(&json))
}

fn ohlcv_rows(json: &Value) -> Vec<Value> {
    json_rows(json)
        .iter()
        .map(|row| array_as_object(row, &["open", "high", "low", "close", "volume", "date"]))
        .map(|mut row| {
            if let Some(object) = row.as_object_mut() {
                let date = object.remove("date").unwrap_or(Value::Null);
                object.insert("日期".to_string(), date);
                for key in ["open", "high", "low", "close", "volume"] {
                    if let Some(value) = object.remove(key) {
                        object.insert(key.to_string(), value);
                    }
                }
            }
            row
        })
        .collect()
}

fn array_as_object(row: &Value, columns: &[&str]) -> Value {
    let mut object = Map::new();
    if let Some(values) = row.as_array() {
        for (column, value) in columns.iter().zip(values) {
            if *column != "unused" {
                object.insert((*column).to_string(), value.clone());
            }
        }
    }
    Value::Object(object)
}

async fn commodity_page(symbol: &str) -> Result<(String, String, String), String> {
    let html = get_text(
        "https://stock.finance.sina.com.cn/futures/view/optionsDP.php/pg_o/dce",
        &[],
    )
    .await?;
    let document = Html::parse_document(&html);
    let selector = Selector::parse("li.active a").map_err(|error| error.to_string())?;
    for anchor in document.select(&selector) {
        let name = anchor.text().collect::<String>().trim().to_string();
        if name != symbol {
            continue;
        }
        let href = anchor
            .value()
            .attr("href")
            .ok_or_else(|| format!("{symbol} 页面没有链接"))?;
        let parts: Vec<_> = href.trim_matches('/').split('/').collect();
        if parts.len() < 2 {
            return Err(format!("无法解析新浪期权品种地址: {href}"));
        }
        let url = if href.starts_with("http") {
            href.to_string()
        } else {
            format!("https://stock.finance.sina.com.cn{href}")
        };
        return Ok((
            parts[parts.len() - 2].to_string(),
            parts[parts.len() - 1].to_string(),
            url,
        ));
    }
    Err(format!("新浪期权暂不支持品种: {symbol}"))
}

async fn commodity_contracts(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "玉米期权");
    let (_, _, page_url) = commodity_page(&symbol).await?;
    let html = get_text(&page_url, &[]).await?;
    let document = Html::parse_document(&html);
    let selector = Selector::parse("#option_suffix li").map_err(|error| error.to_string())?;
    let contracts: Vec<String> = document
        .select(&selector)
        .map(|node| node.text().collect::<String>().trim().to_string())
        .collect();
    if contracts.is_empty() {
        return Err(format!("新浪期权 {symbol} 页面未返回合约列表"));
    }
    Ok(contracts
        .iter()
        .enumerate()
        .map(|(index, contract)| json!({"序号": index + 1, "合约": contract}))
        .collect())
}

async fn commodity_contract_table(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "黄金期权");
    let contract = query_value(query.contract.as_ref(), "au2204");
    let (product, exchange, _) = commodity_page(&symbol).await?;
    let params = [
        ("type", "futures".to_string()),
        ("product", product),
        ("exchange", exchange),
        ("pinzhong", contract),
    ];
    let text = get_text(OPTION_DATA_URL, &params).await?;
    let json = jsonp_value(&text)?;
    let data = json.pointer("/result/data").cloned().unwrap_or(Value::Null);
    let calls = data.get("up").cloned().unwrap_or(Value::Null);
    let puts = data.get("down").cloned().unwrap_or(Value::Null);
    Ok(combine_call_put(&calls, &puts))
}

async fn commodity_history(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "au2012C392");
    let url = format!(
        "https://stock.finance.sina.com.cn/futures/api/jsonp.php/var%20_{symbol}_daily=/FutureOptionAllService.getOptionDayline"
    );
    let text = get_text(&url, &[("symbol", symbol)]).await?;
    Ok(ohlcv_rows(&jsonp_value(&text)?))
}

#[cfg(test)]
mod tests {
    use super::combine_call_put;
    use serde_json::json;

    #[test]
    fn option_chain_keeps_call_and_put_fields_together() {
        let rows = combine_call_put(
            &json!([["1", "2", "3", "4", "5", "6", "7", "100", "C100"]]),
            &json!([["8", "9", "10", "11", "12", "13", "14", "P100"]]),
        );

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["看涨合约-最新价"], "3");
        assert_eq!(rows[0]["看跌合约-最新价"], "10");
        assert_eq!(rows[0]["行权价"], "100");
    }
}
