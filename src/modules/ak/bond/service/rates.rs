//! 债券rates数据服务

use super::*;

/// 2. 新浪财经-中国国债收益率历史行情数据
pub async fn get_bond_gb_zh_sina(query: BondQuery) -> Result<Vec<BondGbKlineItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "中国10年期国债".to_string());
    let symbol_code = match symbol.as_str() {
        "中国1年期国债" => "CN1YT",
        "中国2年期国债" => "CN2YT",
        "中国3年期国债" => "CN3YT",
        "中国5年期国债" => "CN5YT",
        "中国7年期国债" => "CN7YT",
        "中国10年期国债" => "CN10YT",
        "中国15年期国债" => "CN15YT",
        "中国20年期国债" => "CN20YT",
        "中国30年期国债" => "CN30YT",
        _ => "CN10YT",
    };

    fetch_sina_gb_daily(symbol_code).await
}

/// 3. 新浪财经-美国国债收益率历史行情数据
pub async fn get_bond_gb_us_sina(query: BondQuery) -> Result<Vec<BondGbKlineItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "美国10年期国债".to_string());
    let symbol_code = match symbol.as_str() {
        "美国1月期国债" => "US1MT",
        "美国2月期国债" => "US2MT",
        "美国3月期国债" => "US3MT",
        "美国4月期国债" => "US4MT",
        "美国6月期国债" => "US6MT",
        "美国1年期国债" => "US1YT",
        "美国2年期国债" => "US2YT",
        "美国3年期国债" => "US3YT",
        "美国5年期国债" => "US5YT",
        "美国7年期国债" => "US7YT",
        "美国10年期国债" => "US10YT",
        "美国20年期国债" => "US20YT",
        "美国30年期国债" => "US30YT",
        _ => "US10YT",
    };

    fetch_sina_gb_daily(symbol_code).await
}

/// 4. 东方财富网-中美国债收益率
pub async fn get_bond_zh_us_rate() -> Result<Vec<BondZhUsRateItem>, String> {
    let url = "https://datacenter.eastmoney.com/api/data/get?type=RPTA_WEB_TREASURYYIELD&sty=ALL&st=SOLAR_DATE&sr=-1&token=894050c76af8597a853f5b408b759f5d&p=1&ps=500&pageNo=1&pageNum=1";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求东方财富国债收益率失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("请求东方财富接口失败，状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 响应失败: {}", e))?;
    let data_arr = json_val["result"]["data"]
        .as_array()
        .ok_or_else(|| "响应中缺失 result.data 字段".to_string())?;

    let mut result = Vec::new();
    for row in data_arr {
        let date = row["SOLAR_DATE"]
            .as_str()
            .map(|s| s.chars().take(10).collect());
        let cn_1y = row["CHINA_1YEAR"].as_f64();
        let cn_10y = row["CHINA_10YEAR"].as_f64();
        let us_1y = row["USA_1YEAR"].as_f64();
        let us_10y = row["USA_10YEAR"].as_f64();
        let spread_10y = row["SPREAD_10YEAR"].as_f64();

        let mut extra = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                extra.insert(k.clone(), v.clone());
            }
        }

        result.push(BondZhUsRateItem {
            date,
            cn_1y,
            cn_10y,
            us_1y,
            us_10y,
            spread_10y,
            extra,
        });
    }

    Ok(result)
}

/// 13. 中国外汇交易中心(ChinaMoney) - 收益率曲线品种映射表
pub async fn get_bond_china_close_return_map() -> Result<Vec<BondChinaMoneyItem>, String> {
    let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-bk-currency/ClsYldCurvCurvGO";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header(
            "Referer",
            "https://www.chinamoney.com.cn/chinese/bkcurvclosedyhis/?bondType=CYCC000&reference=1",
        )
        .header("X-Requested-With", "XMLHttpRequest")
        .send()
        .await
        .map_err(|e| format!("请求 ChinaMoney 收益率映射失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("ChinaMoney 接口响应状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 响应失败: {}", e))?;
    let data_arr = json_val["data"]["clsYldCurvList"]
        .as_array()
        .or_else(|| json_val["records"].as_array())
        .or_else(|| json_val["data"].as_array())
        .ok_or_else(|| "缺失收益率曲线列表字段".to_string())?;

    let mut result = Vec::new();
    for row in data_arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondChinaMoneyItem { data });
    }

    Ok(result)
}

/// 33. 中国外汇交易中心 - 收盘收益率曲线历史数据
pub async fn get_bond_china_close_return(
    query: BondQuery,
) -> Result<Vec<BondChinaCloseReturnItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "CYCC000".to_string());
    let start_date = query.start_date.unwrap_or_else(|| "20231101".to_string());
    let end_date = query.end_date.unwrap_or_else(|| "20231101".to_string());

    let start_fmt = if start_date.len() >= 8 {
        format!(
            "{}-{}-{}",
            &start_date[0..4],
            &start_date[4..6],
            &start_date[6..8]
        )
    } else {
        "2023-11-01".to_string()
    };
    let end_fmt = if end_date.len() >= 8 {
        format!(
            "{}-{}-{}",
            &end_date[0..4],
            &end_date[4..6],
            &end_date[6..8]
        )
    } else {
        "2023-11-01".to_string()
    };

    let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-bk-currency/ClsYldCurvHis";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header(
            "Referer",
            "https://www.chinamoney.com.cn/chinese/bkcurvclosedyhis/?bondType=CYCC000&reference=1",
        )
        .query(&[
            ("lang", "CN"),
            ("reference", "1,2,3"),
            ("bondType", symbol.as_str()),
            ("startDate", start_fmt.as_str()),
            ("endDate", end_fmt.as_str()),
            ("termId", "1"),
            ("pageNum", "1"),
            ("pageSize", "50"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求 ChinaMoney 收盘收益率曲线失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("ChinaMoney 接口响应状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let records = json_val["records"]
        .as_array()
        .ok_or_else(|| "缺失 records 字段".to_string())?;

    let mut result = Vec::new();
    for row in records {
        let date = row["date"]
            .as_str()
            .or_else(|| row["dateTime"].as_str())
            .map(|s| s.to_string());
        let term = row["termId"]
            .as_f64()
            .or_else(|| row["termId"].as_str().and_then(|s| s.parse().ok()));
        let ytm = row["ytm"]
            .as_f64()
            .or_else(|| row["ytm"].as_str().and_then(|s| s.parse().ok()));
        let spot_rate = row["spotRate"]
            .as_f64()
            .or_else(|| row["spotRate"].as_str().and_then(|s| s.parse().ok()));
        let forward_rate = row["forwardRate"]
            .as_f64()
            .or_else(|| row["forwardRate"].as_str().and_then(|s| s.parse().ok()));

        result.push(BondChinaCloseReturnItem {
            date,
            term,
            ytm,
            spot_rate,
            forward_rate,
        });
    }

    Ok(result)
}

/// 20. 中国债券信息网 (ChinaBond) - 国债及其他债券收益率曲线
pub async fn get_bond_china_yield(query: BondQuery) -> Result<Vec<BondChinaYieldItem>, String> {
    let start_date = query.start_date.unwrap_or_else(|| "20200204".to_string());
    let end_date = query.end_date.unwrap_or_else(|| "20210124".to_string());

    let start_fmt = if start_date.len() >= 8 {
        format!(
            "{}-{}-{}",
            &start_date[0..4],
            &start_date[4..6],
            &start_date[6..8]
        )
    } else {
        "2020-02-04".to_string()
    };
    let end_fmt = if end_date.len() >= 8 {
        format!(
            "{}-{}-{}",
            &end_date[0..4],
            &end_date[4..6],
            &end_date[6..8]
        )
    } else {
        "2021-01-24".to_string()
    };

    let url = format!(
        "https://yield.chinabond.com.cn/cbweb-pbc-web/pbc/historyQuery?startDate={}&endDate={}&gjqx=0&qxId=ycqx&locale=cn_ZH",
        start_fmt, end_fmt
    );

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求 ChinaBond 接口失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("ChinaBond 接口响应状态码: {}", res.status()));
    }

    let text = res
        .text()
        .await
        .map_err(|e| format!("读取响应 HTML 文本失败: {}", e))?;
    parse_chinabond_yield_html(&text)
}

/// 27. 中国债券信息网-中债指数-中债国债指数
pub async fn get_bond_treasury_index_cbond(
    query: BondQuery,
) -> Result<Vec<BondCbondIndexItem>, String> {
    let period = query.symbol.unwrap_or_else(|| "5Y".to_string());
    let index_id = match period.as_str() {
        "0-1Y" => "8a8b2cef70bc61380170be069828032b",
        "0-3Y" => "61f69682dc3ec18fe9664ff59308314a",
        "0-5Y" => "0beafb51867009998c2f4932bf22ede3",
        "0-10Y" => "8a8b2cef7832f8920178350801470014",
        "1-3Y" => "cc1cfe89b0cbd0800420a0e037026407",
        "1-5Y" => "7c3110e5305f9301482517066427a554",
        "1-10Y" => "a5d90802e3259978a027267de651106d",
        "3-5Y" => "8a8b2ca04bf69582014c10b60f376c77",
        "5Y" => "8a8b2ca03a3feea1013a44b98fc533f5",
        "7Y" => "2c9081e50e8767dc010e87b6e26c0080",
        "7-10Y" => "8a8b2c8f5a492a01015a4ac986480043",
        "10Y" => "8a8b2ca04b666362014b723482bc4f49",
        "30Y" => "8a8b2cef77b239980177b485d20a6379",
        _ => "8a8b2ca03a3feea1013a44b98fc533f5",
    };

    let url = "https://yield.chinabond.com.cn/cbweb-mn/indices/singleIndexQueryResult";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .query(&[
            ("indexid", index_id),
            ("qxlxt", "0"),
            ("ltcslx", ""),
            ("zslxt", "2"),
            ("zslxt1", "2"),
            ("lx", "1"),
            ("locale", "zh_CN"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求中债国债指数失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("中债接口响应状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let mut result = Vec::new();

    if let Some(obj) = json_val.as_object() {
        for (k, v) in obj {
            if k.starts_with("2_") {
                if let Some(timestamp_ms) = k[2..].parse::<i64>().ok() {
                    let val = v
                        .as_f64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()));
                    let date_str = chrono::DateTime::from_timestamp(timestamp_ms / 1000, 0)
                        .map(|dt| dt.format("%Y-%m-%d").to_string())
                        .unwrap_or_else(|| timestamp_ms.to_string());

                    result.push(BondCbondIndexItem {
                        date: Some(date_str),
                        value: val,
                    });
                }
            }
        }
    }

    result.sort_by(|a, b| a.date.cmp(&b.date));
    Ok(result)
}

/// 32. 中国债券信息网-中债指数-通用中债指数查询
pub async fn get_bond_index_general_cbond(
    query: BondCbondQuery,
) -> Result<Vec<BondCbondIndexItem>, String> {
    let index_category = query
        .index_category
        .unwrap_or_else(|| "新综合指数".to_string());
    let indicator = query.indicator.unwrap_or_else(|| "全价".to_string());
    let period = query.period.unwrap_or_else(|| "总值".to_string());

    let index_id = match index_category.as_str() {
        "新综合指数" => "8a8b2c253818e31a013824efc8c102be",
        "中债-国债指数" => "8a8b2ca03a3feea1013a44b98fc533f5",
        "金融债指数" => "8a8b2ca03a3feea1013a44baea5d33ff",
        "企业债指数" => "8a8b2c253818e31a013824ca0cc401eb",
        "央行票据指数" => "8a8b2ca03a3feea1013a44b0f0a533da",
        "短融指数" => "8a8b2c253818e31a013824beba370183",
        "中期票据指数" => "8a8b2ca03a3feea1013a44b61ec033eb",
        "高信用等级债券指数" => "8a8b2c253818e31a013824da5be80213",
        _ => "8a8b2c253818e31a013824efc8c102be",
    };

    let qxlxt = match period.as_str() {
        "总值" => "0",
        "1年以下" => "1",
        "1-3年" => "2",
        "3-5年" => "3",
        "5-7年" => "4",
        "7-10年" => "5",
        "10年以上" => "6",
        _ => "0",
    };

    let zslxt = match indicator.as_str() {
        "全价" => "1",
        "净价" => "0",
        "财富" => "2",
        _ => "1",
    };

    let url = "https://yield.chinabond.com.cn/cbweb-mn/indices/singleIndexQueryResult";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .query(&[
            ("indexid", index_id),
            ("qxlxt", qxlxt),
            ("ltcslx", ""),
            ("zslxt", zslxt),
            ("zslxt1", zslxt),
            ("lx", "1"),
            ("locale", "zh_CN"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求中债指数失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("中债接口响应状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let mut result = Vec::new();
    let prefix = format!("{}_", zslxt);

    if let Some(obj) = json_val.as_object() {
        for (k, v) in obj {
            if k.starts_with(&prefix) {
                if let Some(timestamp_ms) = k[prefix.len()..].parse::<i64>().ok() {
                    let val = v
                        .as_f64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()));
                    let date_str = chrono::DateTime::from_timestamp(timestamp_ms / 1000, 0)
                        .map(|dt| dt.format("%Y-%m-%d").to_string())
                        .unwrap_or_else(|| timestamp_ms.to_string());

                    result.push(BondCbondIndexItem {
                        date: Some(date_str),
                        value: val,
                    });
                }
            }
        }
    }

    result.sort_by(|a, b| a.date.cmp(&b.date));
    Ok(result)
}

/// 28. 新浪财经-债券-沪深可转债历史日 K 线数据
pub async fn get_bond_zh_hs_cov_daily(query: BondQuery) -> Result<Vec<BondGbKlineItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "sh010107".to_string());
    let url = format!("https://vip.stock.finance.sina.com.cn/quotes_service/api/json_srv.php/Market_Center.getKLineData?symbol={}&scale=240&ma=no&datalen=1024", symbol);

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求新浪可转债 K 线失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("新浪接口响应状态码: {}", res.status()));
    }

    let text = res
        .text()
        .await
        .map_err(|e| format!("读取响应文本失败: {}", e))?;
    let list: Vec<HashMap<String, serde_json::Value>> =
        serde_json::from_str(&text).map_err(|e| format!("解析可转债日 K 线 JSON 失败: {}", e))?;

    let mut result = Vec::new();
    for item in list {
        let date = item
            .get("day")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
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
        let close = item
            .get("close")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let volume = item
            .get("volume")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());

        result.push(BondGbKlineItem {
            date,
            open,
            high,
            low,
            close,
            volume,
        });
    }

    Ok(result)
}

/// 29. 新浪财经-债券-沪深现券/债券历史日 K 线数据
pub async fn get_bond_zh_hs_daily(query: BondQuery) -> Result<Vec<BondGbKlineItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "sh010107".to_string());
    let url = format!("https://vip.stock.finance.sina.com.cn/quotes_service/api/json_srv.php/Market_Center.getKLineData?symbol={}&scale=240&ma=no&datalen=1024", symbol);

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求新浪现券 K 线失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("新浪接口响应状态码: {}", res.status()));
    }

    let text = res
        .text()
        .await
        .map_err(|e| format!("读取响应文本失败: {}", e))?;
    let list: Vec<HashMap<String, serde_json::Value>> =
        serde_json::from_str(&text).map_err(|e| format!("解析现券日 K 线 JSON 失败: {}", e))?;

    let mut result = Vec::new();
    for item in list {
        let date = item
            .get("day")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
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
        let close = item
            .get("close")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());
        let volume = item
            .get("volume")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<f64>().ok());

        result.push(BondGbKlineItem {
            date,
            open,
            high,
            low,
            close,
            volume,
        });
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_parse_sina_cov_spot() {
        let sample_json = r#"[{"code":"sh113527","name":"维格转债","trade":"112.5","pricechange":"0.5","changepercent":"0.44"}]"#;
        let res = parse_sina_cov_spot_json(sample_json);
        assert!(res.is_ok());
        let items = res.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].code.as_deref(), Some("sh113527"));
        assert_eq!(items[0].trade, Some(112.5));
    }
}
