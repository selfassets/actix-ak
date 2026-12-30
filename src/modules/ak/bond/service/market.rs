//! 债券market数据服务

use super::*;

/// 5. 东方财富网-上证质押式国债逆回购行情
pub async fn get_bond_sh_buy_back() -> Result<Vec<BondBuyBackItem>, String> {
    fetch_eastmoney_buy_back("m:1+b:MK0356").await
}

/// 6. 东方财富网-深证质押式国债逆回购行情
pub async fn get_bond_sz_buy_back() -> Result<Vec<BondBuyBackItem>, String> {
    fetch_eastmoney_buy_back("m:0+b:MK0356").await
}

/// 11. 新浪财经-沪深债券实时行情数据
pub async fn get_bond_zh_hs_spot() -> Result<Vec<BondZhHsSpotItem>, String> {
    let url = "http://vip.stock.finance.sina.com.cn/quotes_service/api/json_srv.php/Market_Center.getHQNodeData?page=1&num=200&sort=symbol&asc=1&node=hs_z&symbol=";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求新浪沪深债券失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("新浪接口响应状态码: {}", res.status()));
    }

    let text = res
        .text()
        .await
        .map_err(|e| format!("读取响应数据失败: {}", e))?;
    let list: Vec<HashMap<String, serde_json::Value>> =
        serde_json::from_str(&text).map_err(|e| format!("解析沪深债券 JSON 失败: {}", e))?;

    let mut result = Vec::new();
    for item in list {
        let symbol = item
            .get("symbol")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let trade = item
            .get("trade")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let change_price = item
            .get("pricechange")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let change_percent = item
            .get("changepercent")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let buy = item
            .get("buy")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let sell = item
            .get("sell")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let settlement = item
            .get("settlement")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let open = item
            .get("open")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let high = item
            .get("high")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let low = item
            .get("low")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let volume = item
            .get("volume")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let amount = item
            .get("amount")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());

        result.push(BondZhHsSpotItem {
            symbol,
            name,
            trade,
            change_price,
            change_percent,
            buy,
            sell,
            settlement,
            open,
            high,
            low,
            volume,
            amount,
        });
    }

    Ok(result)
}

/// 12. 东方财富网-质押式国债逆回购历史 K 线行情
pub async fn get_bond_buy_back_hist_em(query: BondQuery) -> Result<Vec<BondGbKlineItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "204001".to_string());
    let market_id = if symbol.starts_with('1') { "0" } else { "1" };

    let url = "https://push2his.eastmoney.com/api/qt/stock/kline/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let secid = format!("{}.{}", market_id, symbol);

    let res = client
        .get(url)
        .query(&[
            ("secid", secid.as_str()),
            ("klt", "101"),
            ("fqt", "1"),
            ("lmt", "10000"),
            ("end", "20500000"),
            ("iscca", "1"),
            ("fields1", "f1,f2,f3,f4,f5,f6,f7,f8"),
            (
                "fields2",
                "f51,f52,f53,f54,f55,f56,f57,f58,f59,f60,f61,f62,f63,f64",
            ),
            ("forcect", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求质押式回购历史 K 线失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("东方财富接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 响应失败: {}", e))?;
    let klines_arr = json_val["data"]["klines"]
        .as_array()
        .ok_or_else(|| "响应结果中缺失 data.klines 列表".to_string())?;

    let mut result = Vec::new();
    for row in klines_arr {
        if let Some(s) = row.as_str() {
            let parts: Vec<&str> = s.split(',').collect();
            if parts.len() >= 7 {
                let date = Some(parts[0].to_string());
                let open = parts[1].parse::<f64>().ok();
                let close = parts[2].parse::<f64>().ok();
                let high = parts[3].parse::<f64>().ok();
                let low = parts[4].parse::<f64>().ok();
                let volume = parts[5].parse::<f64>().ok();

                result.push(BondGbKlineItem {
                    date,
                    open,
                    high,
                    low,
                    close,
                    volume,
                });
            }
        }
    }

    Ok(result)
}

/// 14. 上登债券信息网-债券现货市场概览 (SSE Cash Summary)
pub async fn get_bond_cash_summary_sse(
    query: BondQuery,
) -> Result<Vec<BondSseSummaryItem>, String> {
    let date_str = query.start_date.unwrap_or_else(|| "20210111".to_string());
    let trade_date = if date_str.len() >= 8 {
        format!(
            "{}-{}-{}",
            &date_str[0..4],
            &date_str[4..6],
            &date_str[6..8]
        )
    } else {
        "2021-01-11".to_string()
    };

    let url = "http://query.sse.com.cn/commonExcelDd.do";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "http://bond.sse.com.cn/")
        .query(&[
            ("sqlId", "COMMON_SSEBOND_SCSJ_SCTJ_SCGL_ZQXQSCGL_CX_L"),
            ("TRADE_DATE", trade_date.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("请求上交所现货概览失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("上交所接口响应状态码: {}", res.status()));
    }

    let bytes = res
        .bytes()
        .await
        .map_err(|e| format!("读取响应 Excel 字节失败: {}", e))?;
    parse_sse_excel_summary(&bytes, &trade_date)
}

/// 15. 上登债券信息网-债券成交概览 (SSE Deal Summary)
pub async fn get_bond_deal_summary_sse(
    query: BondQuery,
) -> Result<Vec<BondSseSummaryItem>, String> {
    let date_str = query.start_date.unwrap_or_else(|| "20210104".to_string());
    let trade_date = if date_str.len() >= 8 {
        format!(
            "{}-{}-{}",
            &date_str[0..4],
            &date_str[4..6],
            &date_str[6..8]
        )
    } else {
        "2021-01-04".to_string()
    };

    let url = "http://query.sse.com.cn/commonExcelDd.do";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "http://bond.sse.com.cn/")
        .query(&[
            ("sqlId", "COMMON_SSEBOND_SCSJ_SCTJ_SCGL_ZQCJGL_CX_L"),
            ("TRADE_DATE", trade_date.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("请求上交所成交概览失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("上交所接口响应状态码: {}", res.status()));
    }

    let bytes = res
        .bytes()
        .await
        .map_err(|e| format!("读取响应 Excel 字节失败: {}", e))?;
    parse_sse_excel_summary(&bytes, &trade_date)
}

/// 18. 中国外汇交易中心 - 现券市场做市报价
pub async fn get_bond_spot_quote() -> Result<Vec<BondSpotQuoteItem>, String> {
    let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-md-bond/CbMktMakQuot";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .form(&[("flag", "1"), ("lang", "cn")])
        .send()
        .await
        .map_err(|e| format!("请求 ChinaMoney 做市报价失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("ChinaMoney 接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析做市报价 JSON 失败: {}", e))?;
    let records = json_val["records"]
        .as_array()
        .ok_or_else(|| "缺失 records 列表".to_string())?;

    let mut result = Vec::new();
    for row in records {
        let institution = row["mrkMakName"]
            .as_str()
            .or_else(|| row["mrkMakSubName"].as_str())
            .map(|s| s.to_string());
        let bond_name = row["bondDefinedCode"]
            .as_str()
            .or_else(|| row["bondName"].as_str())
            .map(|s| s.to_string());

        let buy_clean_price = row["buyCleanPrice"]
            .as_f64()
            .or_else(|| row["buyCleanPrice"].as_str().and_then(|s| s.parse().ok()));
        let sell_clean_price = row["sellCleanPrice"]
            .as_f64()
            .or_else(|| row["sellCleanPrice"].as_str().and_then(|s| s.parse().ok()));
        let buy_yield = row["buyYtm"]
            .as_f64()
            .or_else(|| row["buyYtm"].as_str().and_then(|s| s.parse().ok()));
        let sell_yield = row["sellYtm"]
            .as_f64()
            .or_else(|| row["sellYtm"].as_str().and_then(|s| s.parse().ok()));

        result.push(BondSpotQuoteItem {
            institution,
            bond_name,
            buy_clean_price,
            sell_clean_price,
            buy_yield,
            sell_yield,
        });
    }

    Ok(result)
}

/// 19. 中国外汇交易中心 - 现券市场成交行情
pub async fn get_bond_spot_deal() -> Result<Vec<BondSpotDealItem>, String> {
    let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-md-bond/CbtPri";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .form(&[("flag", "1"), ("lang", "cn"), ("bondName", "")])
        .send()
        .await
        .map_err(|e| format!("请求 ChinaMoney 现券成交行情失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("ChinaMoney 接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析现券成交 JSON 失败: {}", e))?;
    let records = json_val["records"]
        .as_array()
        .ok_or_else(|| "缺失 records 列表".to_string())?;

    let mut result = Vec::new();
    for row in records {
        let bond_name = row["bondDefinedCode"]
            .as_str()
            .or_else(|| row["bondName"].as_str())
            .map(|s| s.to_string());
        let change = row["netPriceUpAmount"].as_f64().or_else(|| {
            row["netPriceUpAmount"]
                .as_str()
                .and_then(|s| s.parse().ok())
        });
        let weighted_yield = row["weightedYtm"]
            .as_f64()
            .or_else(|| row["weightedYtm"].as_str().and_then(|s| s.parse().ok()));
        let clean_price = row["netPrice"]
            .as_f64()
            .or_else(|| row["netPrice"].as_str().and_then(|s| s.parse().ok()));
        let latest_yield = row["latestYtm"]
            .as_f64()
            .or_else(|| row["latestYtm"].as_str().and_then(|s| s.parse().ok()));
        let volume = row["volume"]
            .as_f64()
            .or_else(|| row["volume"].as_str().and_then(|s| s.parse().ok()));

        result.push(BondSpotDealItem {
            bond_name,
            change,
            weighted_yield,
            clean_price,
            latest_yield,
            volume,
        });
    }

    Ok(result)
}
