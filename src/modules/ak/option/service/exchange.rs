use super::{
    get_bytes, get_json, get_text, get_text_with_referer, json_rows, named_row, post_form,
    post_json, query_value, OptionQuery,
};
use calamine::{Data, Reader, Xlsx};
use scraper::{Html, Selector};
use serde_json::{json, Map, Value};
use std::io::Cursor;

pub(super) async fn dispatch(function: &str, query: OptionQuery) -> Result<Vec<Value>, String> {
    match function {
        "option_contract_info_ctp" => ctp_instruments().await,
        "option_current_day_sse" => sse_contracts().await,
        "option_current_day_szse" => szse_contracts().await,
        "option_finance_underlying_sse" => sse_underlying(&query).await,
        "option_finance_board" => finance_board(&query).await,
        "option_hist_dce" => dce_daily(&query).await,
        "option_hist_czce" => czce_daily(&query).await,
        "option_hist_yearly_czce" => czce_yearly(&query).await,
        "option_hist_shfe" | "option_vol_shfe" => shfe_daily(function, &query).await,
        "option_hist_gfex" | "option_vol_gfex" => gfex_daily(function, &query).await,
        "option_daily_stats_sse" => sse_stats(&query).await,
        "option_daily_stats_szse" => szse_stats(&query).await,
        "option_risk_indicator_sse" => sse_risk(&query).await,
        "option_fee_symbol_9qihuo" => qihuo_symbols().await,
        "option_fee_9qihuo" => qihuo_fee(&query).await,
        "option_margin_symbol" => margin_symbols().await,
        "option_margin" => margin(&query).await,
        _ => Err(format!("未实现的交易所期权接口: {function}")),
    }
}

async fn ctp_instruments() -> Result<Vec<Value>, String> {
    let response = get_json("http://dict.openctp.cn/instruments?types=option", &[]).await?;
    let rows = response.get("data").cloned().unwrap_or(Value::Null);
    let mapping = [
        ("ExchangeID", "交易所ID"),
        ("InstrumentID", "合约ID"),
        ("InstrumentName", "合约名称"),
        ("ProductClass", "商品类别"),
        ("ProductID", "品种ID"),
        ("VolumeMultiple", "合约乘数"),
        ("PriceTick", "最小变动价位"),
        ("LongMarginRatioByMoney", "做多保证金率"),
        ("ShortMarginRatioByMoney", "做空保证金率"),
        ("LongMarginRatioByVolume", "做多保证金/手"),
        ("ShortMarginRatioByVolume", "做空保证金/手"),
        ("OpenRatioByMoney", "开仓手续费率"),
        ("OpenRatioByVolume", "开仓手续费/手"),
        ("CloseRatioByMoney", "平仓手续费率"),
        ("CloseRatioByVolume", "平仓手续费/手"),
        ("CloseTodayRatioByMoney", "平今手续费率"),
        ("CloseTodayRatioByVolume", "平今手续费/手"),
        ("DeliveryYear", "交割年份"),
        ("DeliveryMonth", "交割月份"),
        ("OpenDate", "上市日期"),
        ("ExpireDate", "最后交易日"),
        ("DeliveryDate", "交割日"),
        ("UnderlyingInstrID", "标的合约ID"),
        ("UnderlyingMultiple", "标的合约乘数"),
        ("OptionsType", "期权类型"),
        ("StrikePrice", "行权价"),
        ("InstLifePhase", "合约状态"),
    ];
    Ok(json_rows(&rows)
        .iter()
        .map(|row| named_row(row, &mapping))
        .collect())
}

async fn sse_contracts() -> Result<Vec<Value>, String> {
    let params = [
        ("isPagination", "false".to_string()),
        ("expireDate", String::new()),
        ("securityId", String::new()),
        (
            "sqlId",
            "SSE_ZQPZ_YSP_GGQQZSXT_XXPL_DRHY_SEARCH_L".to_string(),
        ),
    ];
    let json = get_json("https://query.sse.com.cn/commonQuery.do", &params).await?;
    let rows = json.get("result").cloned().unwrap_or(Value::Null);
    let mapping = [
        ("SECURITY_ID", "合约编码"),
        ("CONTRACT_ID", "合约交易代码"),
        ("CONTRACT_SYMBOL", "合约简称"),
        ("SECURITYNAMEBYID", "标的券名称及代码"),
        ("CALL_OR_PUT", "类型"),
        ("EXERCISE_PRICE", "行权价"),
        ("CONTRACT_UNIT", "合约单位"),
        ("END_DATE", "期权行权日"),
        ("DELIVERY_DATE", "行权交收日"),
        ("EXPIRE_DATE", "到期日"),
        ("START_DATE", "开始日期"),
    ];
    Ok(json_rows(&rows)
        .iter()
        .map(|row| named_row(row, &mapping))
        .collect())
}

async fn szse_contracts() -> Result<Vec<Value>, String> {
    let params = [
        ("SHOWTYPE", "xlsx".to_string()),
        ("CATALOGID", "option_drhy".to_string()),
        ("TABKEY", "tab1".to_string()),
    ];
    let bytes = get_bytes("https://www.szse.cn/api/report/ShowReport", &params).await?;
    xlsx_rows(bytes)
}

async fn sse_underlying(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "华夏科创50ETF期权");
    let code = match symbol.as_str() {
        "华夏上证50ETF期权" => "510050",
        "华泰柏瑞沪深300ETF期权" => "510300",
        "南方中证500ETF期权" => "510500",
        "华夏科创50ETF期权" => "588000",
        "易方达科创50ETF期权" => "588080",
        _ => return Err(format!("不支持的 SSE 期权标的: {symbol}")),
    };
    let params = [(
        "select",
        "select: code,name,last,change,chg_rate,amp_rate,volume,amount,prev_close".to_string(),
    )];
    let json = get_json(
        &format!("https://yunhq.sse.com.cn:32041/v1/sh1/list/self/{code}"),
        &params,
    )
    .await?;
    let columns = [
        "代码",
        "名称",
        "当前价",
        "涨跌",
        "涨跌幅",
        "振幅",
        "成交量(份)",
        "成交额(元)",
        "昨收",
    ];
    let rows = json_rows(json.get("list").unwrap_or(&Value::Null));
    let stamp = format!(
        "{}{}",
        json.get("date")
            .map(super::string_value)
            .unwrap_or_default(),
        json.get("time")
            .map(super::string_value)
            .unwrap_or_default()
    );
    Ok(rows
        .iter()
        .map(|row| {
            let mut item = Map::new();
            if let Some(values) = row.as_array() {
                for (column, value) in columns.iter().zip(values) {
                    item.insert((*column).to_string(), value.clone());
                }
            }
            item.insert("代码".to_string(), json!(code));
            item.insert("更新日期".to_string(), json!(stamp));
            Value::Object(item)
        })
        .collect())
}

async fn finance_board(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "嘉实沪深300ETF期权");
    let end_month = query_value(query.end_month.as_ref(), "2306");
    if !matches!(end_month.len(), 4 | 6) || !end_month.chars().all(|ch| ch.is_ascii_digit()) {
        return Err("end_month 必须为 YYMM 或 YYYYMM 格式".to_string());
    }
    let month = end_month
        .chars()
        .rev()
        .take(2)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();
    let sse_code = match symbol.as_str() {
        "华夏上证50ETF期权" => Some("510050"),
        "华泰柏瑞沪深300ETF期权" => Some("510300"),
        "南方中证500ETF期权" => Some("510500"),
        "华夏科创50ETF期权" => Some("588000"),
        "易方达科创50ETF期权" => Some("588080"),
        _ => None,
    };
    if let Some(code) = sse_code {
        let params = [(
            "select",
            "contractid,last,chg_rate,presetpx,exepx".to_string(),
        )];
        let json = get_json(
            &format!("https://yunhq.sse.com.cn:32041/v1/sho/list/tstyle/{code}_{month}"),
            &params,
        )
        .await?;
        let rows = json_rows(json.get("list").unwrap_or(&Value::Null));
        let total = json
            .get("total")
            .and_then(Value::as_u64)
            .unwrap_or(rows.len() as u64);
        let stamp = format!(
            "{}{}",
            json.get("date")
                .map(super::string_value)
                .unwrap_or_default(),
            json.get("time")
                .map(super::string_value)
                .unwrap_or_default()
        );
        return Ok(rows
            .iter()
            .map(|row| {
                let values = row.as_array().cloned().unwrap_or_default();
                json!({
                    "日期": stamp,
                    "合约交易代码": values.first().cloned().unwrap_or(Value::Null),
                    "当前价": values.get(1).cloned().unwrap_or(Value::Null),
                    "涨跌幅": values.get(2).cloned().unwrap_or(Value::Null),
                    "前结价": values.get(3).cloned().unwrap_or(Value::Null),
                    "行权价": values.get(4).cloned().unwrap_or(Value::Null),
                    "数量": total,
                })
            })
            .collect());
    }
    if symbol == "嘉实沪深300ETF期权" {
        return szse_finance_board(&month).await;
    }
    let (symbol_code, url) = match symbol.as_str() {
        "沪深300股指期权" => ("IO", "https://www.cffex.com.cn/quote_IO.txt"),
        "中证1000股指期权" => ("MO", "https://www.cffex.com.cn/quote_MO.txt"),
        "上证50股指期权" => ("HO", "https://www.cffex.com.cn/quote_HO.txt"),
        _ => return Err(format!("不支持的期权标的: {symbol}")),
    };
    let text = get_text(url, &[]).await?;
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers = reader
        .headers()
        .map_err(|error| format!("解析中金所期权行情表头失败: {error}"))?
        .clone();
    let mut result = Vec::new();
    for row in reader.records() {
        let row = row.map_err(|error| format!("解析中金所期权行情记录失败: {error}"))?;
        let instrument = row.get(0).unwrap_or_default();
        if !instrument.starts_with(symbol_code) || !instrument.contains(&month) {
            continue;
        }
        let object = headers
            .iter()
            .zip(row.iter())
            .map(|(key, value)| (key.to_string(), Value::String(value.to_string())))
            .collect::<Map<_, _>>();
        result.push(Value::Object(object));
    }
    Ok(result)
}

async fn dce_daily(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "聚丙烯期权");
    let date = query_value(query.date.as_ref(), "20251016");
    validate_date(&date)?;
    let variety = match symbol.as_str() {
        "玉米期权" => "c",
        "豆粕期权" => "m",
        "铁矿石期权" => "i",
        "液化石油气期权" => "pg",
        "聚乙烯期权" => "l",
        "聚氯乙烯期权" => "v",
        "聚丙烯期权" => "pp",
        "棕榈油期权" => "p",
        "黄大豆1号期权" => "a",
        "黄大豆2号期权" => "b",
        "豆油期权" => "y",
        "乙二醇期权" => "eg",
        "苯乙烯期权" => "eb",
        "鸡蛋期权" => "jd",
        "玉米淀粉期权" => "cs",
        "生猪期权" => "lh",
        "原木期权" => "lg",
        "纯苯期权" => "bz",
        _ => return Err(format!("不支持的大商所期权品种: {symbol}")),
    };
    let response = post_json(
        "https://www.dce.com.cn/dcereport/publicweb/dailystat/dayQuotes",
        &json!({
            "contractId": "",
            "lang": "zh",
            "optionSeries": "",
            "statisticsType": 0,
            "tradeDate": date,
            "tradeType": "2",
            "varietyId": variety,
        }),
    )
    .await?;
    let mapping = [
        ("variety", "品种名称"),
        ("contractId", "合约"),
        ("open", "开盘价"),
        ("high", "最高价"),
        ("low", "最低价"),
        ("close", "收盘价"),
        ("lastClear", "前结算价"),
        ("clearPrice", "结算价"),
        ("diff", "涨跌"),
        ("diff1", "涨跌1"),
        ("delta", "Delta"),
        ("impliedVolatility", "隐含波动率(%)"),
        ("volumn", "成交量"),
        ("openInterest", "持仓量"),
        ("diffI", "持仓量变化"),
        ("turnover", "成交额"),
        ("matchQtySum", "行权量"),
    ];
    let rows = response.get("data").cloned().unwrap_or(Value::Null);
    Ok(json_rows(&rows)
        .iter()
        .map(|row| named_row(row, &mapping))
        .collect())
}

async fn szse_finance_board(month: &str) -> Result<Vec<Value>, String> {
    let url = "https://www.szse.cn/api/report/ShowReport/data";
    let first_page = [
        ("SHOWTYPE", "JSON".to_string()),
        ("CATALOGID", "ysplbrb".to_string()),
        ("TABKEY", "tab1".to_string()),
        ("PAGENO", "1".to_string()),
        ("random", "0.10642298535346595".to_string()),
    ];
    let response = get_json(url, &first_page).await?;
    let page_count = response
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item.pointer("/metadata/pagecount"))
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .min(1000);
    let mut result = Vec::new();
    for page in 1..=page_count {
        let params = [
            ("SHOWTYPE", "JSON".to_string()),
            ("CATALOGID", "ysplbrb".to_string()),
            ("TABKEY", "tab1".to_string()),
            ("PAGENO", page.to_string()),
            ("random", "0.10642298535346595".to_string()),
        ];
        let response = if page == 1 {
            response.clone()
        } else {
            get_json(url, &params).await?
        };
        let rows = response
            .as_array()
            .and_then(|items| items.first())
            .and_then(|item| item.get("data"))
            .cloned()
            .unwrap_or(Value::Null);
        for row in json_rows(&rows) {
            if row.get("bdmc").and_then(Value::as_str) != Some("沪深300ETF") {
                continue;
            }
            let expiry = row.get("xqrq").map(super::string_value).unwrap_or_default();
            if !expiry.ends_with(month) {
                continue;
            }
            result.push(named_row(
                &row,
                &[
                    ("hydm", "合约编码"),
                    ("hymc", "合约简称"),
                    ("bdmc", "标的名称"),
                    ("hylx", "类型"),
                    ("xqj", "行权价"),
                    ("hydw", "合约单位"),
                    ("xqrq", "期权行权日"),
                    ("jsrq", "行权交收日"),
                ],
            ));
        }
    }
    Ok(result)
}

async fn czce_daily(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "白糖期权");
    let date = query_value(query.date.as_ref(), "20261113");
    validate_date(&date)?;
    let product =
        czce_product(&symbol).ok_or_else(|| format!("不支持的郑商所期权品种: {symbol}"))?;
    let year = &date[..4];
    let url = format!(
        "https://www.czce.com.cn/cn/DFSStaticFiles/Option/{year}/{date}/OptionDataDaily.txt"
    );
    let text = get_text(&url, &[]).await?;
    Ok(parse_pipe_table(&text, Some(product)))
}

async fn czce_yearly(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "SR");
    let year = query_value(query.year.as_ref(), "2025");
    let product = czce_product(&symbol)
        .or_else(|| {
            [
                "SR", "CF", "TA", "MA", "RM", "ZC", "OI", "PK", "PX", "SH", "SA", "PF", "SM", "SF",
                "UR", "AP", "CJ", "FG", "PR",
            ]
            .contains(&symbol.as_str())
            .then_some(symbol.as_str())
        })
        .ok_or_else(|| format!("不支持的郑商所期权品种代码: {symbol}"))?;
    if year.len() != 4 || !year.chars().all(|ch| ch.is_ascii_digit()) {
        return Err("year 必须是 YYYY 格式".to_string());
    }
    let url = format!(
        "http://www.czce.com.cn/cn/DFSStaticFiles/Option/{year}/OptionDataAllHistory/{product}OPTIONS{year}.txt"
    );
    let text = get_text(&url, &[]).await?;
    Ok(parse_pipe_table(&text, None))
}

async fn shfe_daily(function: &str, query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "铝期权");
    let date = query_value(query.date.as_ref(), "20250418");
    validate_date(&date)?;
    let json = get_json(
        &format!("https://www.shfe.com.cn/data/tradedata/option/dailydata/kx{date}.dat"),
        &[],
    )
    .await?;
    let (field, mapping): (&str, &[(&str, &str)]) = if function == "option_vol_shfe" {
        (
            "o_cursigma",
            &[
                ("INSTRUMENTID", "合约系列"),
                ("VOLUME", "成交量"),
                ("OPENINTEREST", "持仓量"),
                ("OPENINTERESTCHG", "持仓量变化"),
                ("TURNOVER", "成交额"),
                ("EXECVOLUME", "行权量"),
                ("SIGMA", "隐含波动率"),
            ],
        )
    } else {
        (
            "o_curinstrument",
            &[
                ("INSTRUMENTID", "合约代码"),
                ("OPENPRICE", "开盘价"),
                ("HIGHESTPRICE", "最高价"),
                ("LOWESTPRICE", "最低价"),
                ("CLOSEPRICE", "收盘价"),
                ("PRESETTLEMENTPRICE", "前结算价"),
                ("SETTLEMENTPRICE", "结算价"),
                ("ZD1_CHG", "涨跌1"),
                ("ZD2_CHG", "涨跌2"),
                ("VOLUME", "成交量"),
                ("OPENINTEREST", "持仓量"),
                ("OPENINTERESTCHG", "持仓量变化"),
                ("TURNOVER", "成交额"),
                ("DELTA", "德尔塔"),
                ("EXECVOLUME", "行权量"),
            ],
        )
    };
    let rows = json
        .get(field)
        .map(json_rows)
        .unwrap_or_default()
        .into_iter()
        .filter(|row| {
            row.get("PRODUCTNAME")
                .and_then(Value::as_str)
                .is_some_and(|name| name.trim() == symbol)
                && !row
                    .get("INSTRUMENTID")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .trim()
                    .is_empty()
        })
        .map(|row| named_row(&row, mapping))
        .collect();
    Ok(rows)
}

async fn gfex_daily(function: &str, query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(
        query.symbol.as_ref(),
        if function == "option_vol_gfex" {
            "碳酸锂"
        } else {
            "工业硅"
        },
    );
    let date = query_value(query.date.as_ref(), "20230724");
    validate_date(&date)?;
    let code = match symbol.as_str() {
        "工业硅" => "si",
        "碳酸锂" => "lc",
        "多晶硅" => "ps",
        "铂" => "pt",
        "钯" => "pd",
        "氢氧化锂" => "li",
        _ => return Err(format!("不支持的广期所期权品种: {symbol}")),
    };
    if function == "option_vol_gfex" {
        let json = post_form(
            "http://www.gfex.com.cn/u/interfacesWebTiDayQuotes/loadListOptVolatility",
            &[("trade_date", date)],
        )
        .await?;
        let rows = json.get("data").cloned().unwrap_or(Value::Null);
        return Ok(json_rows(&rows)
            .iter()
            .filter(|row| {
                row.get("seriesId")
                    .and_then(Value::as_str)
                    .is_some_and(|series| series.contains(code))
            })
            .map(|row| {
                named_row(
                    row,
                    &[("seriesId", "合约系列"), ("hisVolatility", "隐含波动率")],
                )
            })
            .collect());
    }
    let json = post_form(
        "http://www.gfex.com.cn/u/interfacesWebTiDayQuotes/loadList",
        &[("trade_date", date), ("trade_type", "1".to_string())],
    )
    .await?;
    let rows = json.get("data").cloned().unwrap_or(Value::Null);
    let mapping = [
        ("variety", "商品名称"),
        ("delivMonth", "合约名称"),
        ("open", "开盘价"),
        ("high", "最高价"),
        ("low", "最低价"),
        ("close", "收盘价"),
        ("lastClear", "前结算价"),
        ("clearPrice", "结算价"),
        ("diff", "涨跌"),
        ("diff1", "涨跌1"),
        ("delta", "Delta"),
        ("volumn", "成交量"),
        ("openInterest", "持仓量"),
        ("diffI", "持仓量变化"),
        ("turnover", "成交额"),
        ("matchQtySum", "行权量"),
        ("impliedVolatility", "隐含波动率"),
    ];
    Ok(json_rows(&rows)
        .iter()
        .filter(|row| {
            row.get("variety")
                .and_then(Value::as_str)
                .is_some_and(|name| name.contains(&symbol))
        })
        .map(|row| named_row(row, &mapping))
        .collect())
}

async fn sse_stats(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let date = query_value(query.date.as_ref(), "20240626");
    validate_date(&date)?;
    let params = [
        ("isPagination", "false".to_string()),
        ("sqlId", "COMMON_SSE_ZQPZ_YSP_QQ_SJTJ_MRTJ_CX".to_string()),
        ("tradeDate", date),
    ];
    let json = get_json("https://query.sse.com.cn/commonQuery.do", &params).await?;
    let mapping = [
        ("SECURITY_CODE", "合约标的代码"),
        ("SECURITY_ABBR", "合约标的名称"),
        ("CONTRACT_VOLUME", "合约数量"),
        ("TOTAL_MONEY", "总成交额"),
        ("TOTAL_VOLUME", "总成交量"),
        ("CALL_VOLUME", "认购成交量"),
        ("PUT_VOLUME", "认沽成交量"),
        ("CP_RATE", "认沽/认购"),
        ("LEAVES_QTY", "未平仓合约总数"),
        ("LEAVES_CALL_QTY", "未平仓认购合约数"),
        ("LEAVES_PUT_QTY", "未平仓认沽合约数"),
        ("TRADE_DATE", "交易日"),
    ];
    let rows = json.get("result").cloned().unwrap_or(Value::Null);
    Ok(json_rows(&rows)
        .iter()
        .map(|row| named_row(row, &mapping))
        .collect())
}

async fn szse_stats(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let date = query_value(query.date.as_ref(), "20240626");
    validate_date(&date)?;
    let formatted = format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..]);
    let params = [
        ("SHOWTYPE", "JSON".to_string()),
        ("CATALOGID", "ysprdzb".to_string()),
        ("TABKEY", "tab1".to_string()),
        ("txtQueryDate", formatted.clone()),
        ("random", "0.0652692406565949".to_string()),
    ];
    let json = get_json(
        "https://investor.szse.cn/api/report/ShowReport/data",
        &params,
    )
    .await?;
    let rows = json
        .as_array()
        .and_then(|response| response.first())
        .and_then(|entry| entry.get("data"))
        .cloned()
        .unwrap_or(Value::Null);
    let mapping = [
        ("bddm", "合约标的代码"),
        ("bdmc", "合约标的名称"),
        ("cjl", "成交量"),
        ("rccjl", "认购成交量"),
        ("rpcjl", "认沽成交量"),
        ("rcrpccb", "认沽/认购持仓比"),
        ("wpchyzs", "未平仓合约总数"),
        ("wpcrchys", "未平仓认购合约数"),
        ("wpcrphys", "未平仓认沽合约数"),
    ];
    Ok(json_rows(&rows)
        .iter()
        .map(|row| {
            let mut item = named_row(row, &mapping);
            item.as_object_mut()
                .expect("mapped row is always an object")
                .insert("交易日".to_string(), json!(formatted));
            item
        })
        .collect())
}

async fn sse_risk(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let date = query_value(query.date.as_ref(), "20240626");
    validate_date(&date)?;
    let params = [
        ("isPagination", "false".to_string()),
        ("trade_date", date),
        (
            "sqlId",
            "SSE_ZQPZ_YSP_GGQQZSXT_YSHQ_QQFXZB_DATE_L".to_string(),
        ),
        ("contractSymbol", String::new()),
    ];
    let json = get_json("https://query.sse.com.cn/commonQuery.do", &params).await?;
    let mapping = [
        ("TRADE_DATE", "交易日期"),
        ("SECURITY_ID", "合约编码"),
        ("CONTRACT_ID", "合约交易代码"),
        ("CONTRACT_SYMBOL", "合约简称"),
        ("DELTA_VALUE", "Delta"),
        ("THETA_VALUE", "Theta"),
        ("GAMMA_VALUE", "Gamma"),
        ("VEGA_VALUE", "Vega"),
        ("RHO_VALUE", "Rho"),
        ("IMPLC_VOLATLTY", "隐含波动率"),
    ];
    let rows = json.get("result").cloned().unwrap_or(Value::Null);
    Ok(json_rows(&rows)
        .iter()
        .map(|row| named_row(row, &mapping))
        .collect())
}

async fn qihuo_symbols() -> Result<Vec<Value>, String> {
    let html = qihuo_page(&[]).await?;
    let document = Html::parse_document(&html);
    let selector = Selector::parse("#inst_list a").map_err(|error| error.to_string())?;
    Ok(document
        .select(&selector)
        .filter_map(|anchor| {
            let name = anchor.text().collect::<String>().trim().to_string();
            let href = anchor.value().attr("href")?;
            let code = href.split("=").nth(1)?.to_string();
            Some(json!({"品种名称": name, "品种代码": code}))
        })
        .collect())
}

async fn qihuo_fee(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "工业硅期权");
    let symbols = qihuo_symbols().await?;
    let item = symbols
        .iter()
        .find(|row| {
            row.get("品种名称")
                .and_then(Value::as_str)
                .is_some_and(|name| name.contains(&symbol))
        })
        .ok_or_else(|| format!("九期网没有匹配品种 {symbol}"))?;
    let code = item
        .get("品种代码")
        .and_then(Value::as_str)
        .ok_or_else(|| "九期网品种代码缺失".to_string())?;
    let html = qihuo_page(&[("heyue", code.to_string())]).await?;
    let document = Html::parse_document(&html);
    let first_cell =
        Selector::parse("table tr:first-child td").map_err(|error| error.to_string())?;
    let market = document
        .select(&first_cell)
        .next()
        .map(|cell| cell.text().collect::<String>().trim().to_string())
        .unwrap_or_default();
    let update_times = regex::Regex::new(r"更新时间：([\d\-: .]+)")
        .map_err(|error| error.to_string())?
        .captures_iter(&document.root_element().text().collect::<String>())
        .filter_map(|capture| {
            capture
                .get(1)
                .map(|value| value.as_str().trim().to_string())
        })
        .collect::<Vec<_>>();
    let mut rows = html_table_rows(&html, 2, 3);
    for row in &mut rows {
        if let Some(object) = row.as_object_mut() {
            object.insert("交易所".to_string(), json!(market));
            if let Some(update_time) = update_times.first() {
                object.insert("手续费更新时间".to_string(), json!(update_time));
            }
            if let Some(update_time) = update_times.get(1) {
                object.insert("价格更新时间".to_string(), json!(update_time));
            }
        }
    }
    Ok(rows)
}

async fn qihuo_page(params: &[(&str, String)]) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/125.0.0.0 Safari/537.36")
        .cookie_store(true)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| format!("创建九期网 HTTP 客户端失败: {error}"))?;
    client
        .get("https://www.9qihuo.com/")
        .header("Referer", "https://www.9qihuo.com/")
        .header(
            "Accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        )
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .send()
        .await
        .map_err(|error| format!("请求九期网首页失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("九期网首页返回错误状态: {error}"))?;
    let response = client
        .get("https://www.9qihuo.com/qiquanshouxufei")
        .query(params)
        .header("Referer", "https://www.9qihuo.com/")
        .header(
            "Accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        )
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .send()
        .await
        .map_err(|error| format!("请求九期期权手续费页面失败: {error}"))?
        .error_for_status()
        .map_err(|error| format!("九期期权手续费页面返回错误状态: {error}"))?;
    response
        .text()
        .await
        .map_err(|error| format!("读取九期期权手续费页面失败: {error}"))
}

async fn margin_symbols() -> Result<Vec<Value>, String> {
    let html = get_text_with_referer(
        "https://www.iweiai.com/qiquan/yuanyou",
        &[],
        "https://www.iweiai.com/",
    )
    .await?;
    let document = Html::parse_document(&html);
    let selector = Selector::parse("a[href*='qiquan']").map_err(|error| error.to_string())?;
    Ok(document
        .select(&selector)
        .filter_map(|anchor| {
            let symbol = anchor.text().collect::<String>().trim().to_string();
            let url = anchor.value().attr("href")?;
            Some(json!({"symbol": symbol, "url": url}))
        })
        .collect())
}

async fn margin(query: &OptionQuery) -> Result<Vec<Value>, String> {
    let symbol = query_value(query.symbol.as_ref(), "原油期权");
    let symbols = margin_symbols().await?;
    let url = symbols
        .iter()
        .find(|row| {
            row.get("symbol")
                .and_then(Value::as_str)
                .is_some_and(|name| name == symbol)
        })
        .and_then(|row| row.get("url"))
        .and_then(Value::as_str)
        .ok_or_else(|| format!("未找到期权品种 {symbol}"))?;
    let html = get_text_with_referer(url, &[], "https://www.iweiai.com/").await?;
    let document = Html::parse_document(&html);
    let update_time = Selector::parse("small")
        .ok()
        .and_then(|selector| document.select(&selector).next())
        .map(|node| node.text().collect::<String>().trim().to_string());
    let mut rows = html_table_rows(&html, 0, 1);
    for row in &mut rows {
        if let (Some(object), Some(update_time)) = (row.as_object_mut(), update_time.as_ref()) {
            object.insert("更新时间".to_string(), json!(update_time));
        }
    }
    Ok(rows)
}

fn html_table_rows(html: &str, header_index: usize, first_data_index: usize) -> Vec<Value> {
    let document = Html::parse_document(html);
    let Ok(row_selector) = Selector::parse("table tr") else {
        return Vec::new();
    };
    let Ok(cell_selector) = Selector::parse("th, td") else {
        return Vec::new();
    };
    let rows: Vec<Vec<String>> = document
        .select(&row_selector)
        .map(|row| {
            row.select(&cell_selector)
                .map(|cell| cell.text().collect::<String>().trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|row| !row.is_empty())
        .collect();
    let Some(headers) = rows.get(header_index) else {
        return Vec::new();
    };
    rows.iter()
        .skip(first_data_index)
        .filter(|row| row.iter().any(|cell| !cell.is_empty()))
        .map(|row| {
            let object = headers
                .iter()
                .zip(row)
                .filter(|(key, _)| !key.is_empty())
                .map(|(key, value)| (key.clone(), Value::String(value.clone())))
                .collect::<Map<_, _>>();
            Value::Object(object)
        })
        .collect()
}

fn xlsx_rows(bytes: Vec<u8>) -> Result<Vec<Value>, String> {
    let mut workbook: Xlsx<_> = calamine::open_workbook_from_rs(Cursor::new(bytes))
        .map_err(|error| format!("解析交易所 Excel 失败: {error}"))?;
    let range = workbook
        .worksheet_range_at(0)
        .ok_or_else(|| "交易所 Excel 文件没有工作表".to_string())?
        .map_err(|error| format!("读取交易所 Excel 工作表失败: {error}"))?;
    let mut rows = range.rows();
    let headers: Vec<String> = rows.next().unwrap_or(&[]).iter().map(cell_string).collect();
    Ok(rows
        .map(|row| {
            let values: Map<String, Value> = headers
                .iter()
                .zip(row.iter())
                .filter(|(header, _)| !header.is_empty())
                .map(|(header, value)| (header.clone(), cell_json(value)))
                .collect();
            Value::Object(values)
        })
        .filter(|row| {
            row.as_object()
                .is_some_and(|object| object.values().any(|value| !value.is_null()))
        })
        .collect())
}

fn cell_string(value: &Data) -> String {
    match value {
        Data::String(value) => value.clone(),
        Data::Empty => String::new(),
        _ => value.to_string(),
    }
}

fn cell_json(value: &Data) -> Value {
    match value {
        Data::Empty => Value::Null,
        Data::String(value) => json!(value),
        Data::Int(value) => json!(value),
        Data::Float(value) => json!(value),
        Data::Bool(value) => json!(value),
        Data::DateTime(value) => json!(format!("{value:?}")),
        Data::DateTimeIso(value) => json!(value),
        Data::DurationIso(value) => json!(value),
        Data::Error(error) => json!(format!("{error:?}")),
    }
}

fn parse_pipe_table(text: &str, product: Option<&str>) -> Vec<Value> {
    let mut lines = text.lines().skip(1);
    let headers: Vec<String> = lines
        .next()
        .unwrap_or_default()
        .split('|')
        .map(|field| field.trim().to_string())
        .collect();
    lines
        .filter_map(|line| {
            let values: Vec<&str> = line.split('|').map(str::trim).collect();
            if values.len() < 2 || values[0].is_empty() {
                return None;
            }
            if let Some(product) = product {
                if !values[0].starts_with(product) {
                    return None;
                }
            }
            let object = headers
                .iter()
                .zip(values.iter())
                .filter(|(key, _)| !key.is_empty())
                .map(|(key, value)| (key.clone(), Value::String((*value).to_string())))
                .collect::<Map<_, _>>();
            Some(Value::Object(object))
        })
        .collect()
}

fn czce_product(symbol: &str) -> Option<&'static str> {
    Some(match symbol {
        "白糖期权" | "白糖" => "SR",
        "棉花期权" | "棉花" => "CF",
        "PTA期权" | "PTA" => "TA",
        "甲醇期权" | "甲醇" => "MA",
        "菜籽粕期权" | "菜籽粕" => "RM",
        "动力煤期权" | "动力煤" => "ZC",
        "菜籽油期权" | "菜籽油" => "OI",
        "花生期权" | "花生" => "PK",
        "对二甲苯期权" | "对二甲苯" => "PX",
        "烧碱期权" | "烧碱" => "SH",
        "纯碱期权" | "纯碱" => "SA",
        "短纤期权" | "短纤" => "PF",
        "锰硅期权" | "锰硅" => "SM",
        "硅铁期权" | "硅铁" => "SF",
        "尿素期权" | "尿素" => "UR",
        "苹果期权" | "苹果" => "AP",
        "红枣期权" | "红枣" => "CJ",
        "玻璃期权" | "玻璃" => "FG",
        "瓶片期权" | "瓶片" => "PR",
        "丙烯期权" | "丙烯" => "PL",
        _ => return None,
    })
}

fn validate_date(date: &str) -> Result<(), String> {
    if date.len() != 8 || chrono::NaiveDate::parse_from_str(date, "%Y%m%d").is_err() {
        return Err("date 必须为有效的 YYYYMMDD 日期".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::parse_pipe_table;

    #[test]
    fn pipe_table_filters_to_requested_product() {
        let text = "日报\n合约代码|昨结算|今开盘\nSR701C5000|12|13\nCF901P10000|8|9\n";
        let rows = parse_pipe_table(text, Some("SR"));

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["合约代码"], "SR701C5000");
        assert_eq!(rows[0]["今开盘"], "13");
    }
}
