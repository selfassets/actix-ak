//! 其他国家与全球宏观经济数据服务

use super::*;

/// 14. 欧洲央行基准利率决议
pub async fn get_macro_bank_euro_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("14").await
}

/// 15. 日本央行基准利率决议
pub async fn get_macro_bank_japan_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("15").await
}

/// 16. 新西兰联储决议报告
pub async fn get_macro_bank_newzealand_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("23", "新西兰利率决议报告").await
}

/// 17. 瑞士央行决议报告
pub async fn get_macro_bank_switzerland_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("25", "瑞士央行决议报告").await
}

/// 18. 英国央行决议报告
pub async fn get_macro_bank_english_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("26", "英国央行决议报告").await
}

/// 19. 澳洲联储决议报告
pub async fn get_macro_bank_australia_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("27", "澳洲联储决议报告").await
}

/// 20. 俄罗斯央行决议报告
pub async fn get_macro_bank_russia_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("64", "俄罗斯央行决议报告").await
}

/// 21. 印度央行决议报告
pub async fn get_macro_bank_india_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("41", "印度央行决议报告").await
}

/// 22. 巴西央行决议报告
pub async fn get_macro_bank_brazil_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("37", "巴西央行决议报告").await
}

/// 37. 欧元区 GDP 季率报告
pub async fn get_macro_euro_gdp_yoy() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("46", "欧元区GDP季率报告").await
}

/// 38. 欧元区 CPI 年率报告
pub async fn get_macro_euro_cpi_yoy() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("43", "欧元区CPI年率报告").await
}

/// 39. 德国 IFO 商业景气指数报告
pub async fn get_macro_germany_ifo() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("50", "德国IFO商业景气指数报告").await
}

/// 40. 英国 GDP 季率报告
pub async fn get_macro_uk_gdp_quarterly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("52", "英国GDP季率报告").await
}

/// 41. 澳大利亚失业率报告
pub async fn get_macro_australia_unemployment_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("55", "澳大利亚失业率报告").await
}

/// 42. 黄金 ETF 持仓报告
pub async fn get_macro_cons_gold() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("80", "黄金ETF持仓报告").await
}

/// 43. 白银 ETF 持仓报告
pub async fn get_macro_cons_silver() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("81", "白银ETF持仓报告").await
}

/// 44. OPEC 月度原油产量报告
pub async fn get_macro_cons_opec_month() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("82", "OPEC月度原油产量报告").await
}

/// 57. 欧元区工业产出月率报告
pub async fn get_macro_euro_industrial_production_mom() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("19", "欧元区工业产出月率报告").await
}

/// 58. 欧元区制造业 PMI 初值报告
pub async fn get_macro_euro_manufacturing_pmi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("30", "欧元区制造业PMI初值报告").await
}

/// 59. 欧元区服务业 PMI 终值报告
pub async fn get_macro_euro_services_pmi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("41", "欧元区服务业PMI终值报告").await
}

/// 60. 欧元区 ZEW 经济景气指数报告
pub async fn get_macro_euro_zew_economic_sentiment() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("44", "欧元区ZEW经济景气指数报告").await
}

/// 61. 德国 CPI 月率报告
pub async fn get_macro_germany_cpi_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("48", "德国CPI月率报告").await
}

/// 62. 德国 GDP 季率报告
pub async fn get_macro_germany_gdp() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("49", "德国GDP季率报告").await
}

/// 63. 英国 CPI 月率报告
pub async fn get_macro_uk_cpi_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("51", "英国CPI月率报告").await
}

/// 64. 英国失业率报告
pub async fn get_macro_uk_unemployment_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("53", "英国失业率报告").await
}

/// 65. 澳大利亚零售销售月率报告
pub async fn get_macro_australia_retail_rate_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("56", "澳大利亚零售销售月率报告").await
}

/// 66. 澳大利亚 PPI 季率报告
pub async fn get_macro_australia_ppi_quarterly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("57", "澳大利亚PPI季率报告").await
}

/// 67. 加拿大失业率报告
pub async fn get_macro_canada_unemployment_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("58", "加拿大失业率报告").await
}

/// 68. 日本 CPI 年率报告
pub async fn get_macro_japan_cpi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("59", "日本CPI年率报告").await
}

/// 69. 瑞士 CPI 年率报告
pub async fn get_macro_swiss_cpi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("60", "瑞士CPI年率报告").await
}

/// 70. 瑞士 SVME 采购经理人指数报告
pub async fn get_macro_swiss_svme() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("61", "瑞士SVME采购经理人指数报告").await
}

/// 81. 加拿大 CPI 年率报告
pub async fn get_macro_canada_cpi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("62", "加拿大CPI年率报告").await
}

/// 82. 澳大利亚 CPI 季率报告
pub async fn get_macro_australia_cpi_quarterly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("63", "澳大利亚CPI季率报告").await
}

/// 83. 英国贸易帐报告
pub async fn get_macro_uk_trade() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("64", "英国贸易帐报告").await
}

/// 84. 日本央行核心 CPI 年率报告
pub async fn get_macro_japan_core_cpi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("66", "日本央行核心CPI年率报告").await
}

/// 85. 同花顺-数据中心-宏观数据-股票筹资
pub async fn get_macro_stock_finance() -> Result<Vec<MacroItem>, String> {
    let url = "https://data.10jqka.com.cn/macro/finance/";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求同花顺股票筹资失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("同花顺股票筹资接口状态码: {}", res.status()));
    }

    let html_text = res
        .text()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;
    let mut result = Vec::new();

    // 粗略解析 HTML 表格行
    let document = scraper::Html::parse_document(&html_text);
    let row_selector = scraper::Selector::parse("table tr").unwrap();
    let cell_selector = scraper::Selector::parse("td, th").unwrap();

    let mut is_header = true;
    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        if is_header || cells.is_empty() {
            is_header = false;
            continue;
        }

        if cells.len() >= 5 {
            let mut data = HashMap::new();
            data.insert(
                "月份".to_string(),
                serde_json::Value::String(cells[0].clone()),
            );
            data.insert(
                "募集资金".to_string(),
                serde_json::Value::String(cells[1].clone()),
            );
            data.insert(
                "首发募集资金".to_string(),
                serde_json::Value::String(cells[2].clone()),
            );
            data.insert(
                "增发募集资金".to_string(),
                serde_json::Value::String(cells[3].clone()),
            );
            data.insert(
                "配股募集资金".to_string(),
                serde_json::Value::String(cells[4].clone()),
            );
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 90. 欧洲央行存款机制利率
pub async fn get_macro_euro_deposit_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("14", "欧洲央行存款机制利率").await
}

/// 91. 欧洲央行边际贷款利率
pub async fn get_macro_euro_marginal_lending_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("47", "欧洲央行边际贷款利率").await
}

/// 92. 加拿大央行利率决议报告
pub async fn get_macro_bank_canada_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("24", "加拿大央行利率决议报告").await
}

/// 101. 加拿大零售销售月率报告
pub async fn get_macro_canada_retail_rate_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("55", "加拿大零售销售月率报告").await
}

/// 102. 德国零售销售月率报告
pub async fn get_macro_germany_retail_sale_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("47", "德国零售销售月率报告").await
}

/// 103. 英国零售销售月率报告
pub async fn get_macro_uk_retail_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("54", "英国零售销售月率报告").await
}

/// 104. 瑞士贸易帐报告
pub async fn get_macro_swiss_trade() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("58", "瑞士贸易帐报告").await
}

/// 105. 德国经调贸易帐报告
pub async fn get_macro_germany_trade_adjusted() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("44", "德国经调贸易帐报告").await
}

/// 106. 加拿大贸易帐报告
pub async fn get_macro_canada_trade() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("54", "加拿大贸易帐报告").await
}

/// 107. 瑞士 GBD 年率报告
pub async fn get_macro_swiss_gbd_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("60", "瑞士GBD年率报告").await
}

/// 108. 英国 Halifax 房价指数月率报告
pub async fn get_macro_uk_halifax_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_uk_macro_data("EMG00342256").await
}

/// 109. 英国 Halifax 房价指数年率报告
pub async fn get_macro_uk_halifax_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_uk_macro_data("EMG00010370").await
}

/// 110. 英国 Rightmove 房价指数年率报告
pub async fn get_macro_uk_rightmove_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_uk_macro_data("EMG00341608").await
}

/// 111. 英国 Rightmove 房价指数月率报告
pub async fn get_macro_uk_rightmove_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_uk_macro_data("EMG00341607").await
}

/// 112. 德国零售销售年率报告
pub async fn get_macro_germany_retail_sale_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("46", "德国零售销售年率报告").await
}

/// 113. 加拿大新屋指数报告
pub async fn get_macro_canada_new_house_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("53", "加拿大新屋指数报告").await
}

/// 114. 加拿大央行其他小类利率报告
pub async fn get_macro_canada_bank_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("24", "加拿大央行其他小类利率报告").await
}

/// 117. 加拿大核心 CPI 年率报告
pub async fn get_macro_canada_core_cpi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("61", "加拿大核心CPI年率报告").await
}

/// 118. 加拿大核心 CPI 月率报告
pub async fn get_macro_canada_core_cpi_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("60", "加拿大核心CPI月率报告").await
}

/// 119. 加拿大 CPI 月率报告
pub async fn get_macro_canada_cpi_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("59", "加拿大CPI月率报告").await
}

/// 120. 英国核心 CPI 年率报告
pub async fn get_macro_uk_core_cpi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("50", "英国核心CPI年率报告").await
}

/// 121. 英国核心 CPI 月率报告
pub async fn get_macro_uk_core_cpi_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("49", "英国核心CPI月率报告").await
}

/// 122. 英国 CPI 年率报告
pub async fn get_macro_uk_cpi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("48", "英国CPI年率报告").await
}

/// 123. 德国 GDP 年率报告
pub async fn get_macro_germany_gdp_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("43", "德国GDP年率报告").await
}

/// 128. 华尔街见闻-经济日历/新闻网关
pub async fn get_macro_info_ws(date: &str) -> Result<Vec<MacroItem>, String> {
    // 转换 YYYYMMDD 至时间戳
    let year = &date[0..4];
    let month = &date[4..6];
    let day = &date[6..8];
    let start_time_str = format!("{}-{}-{} 00:00:00", year, month, day);
    let end_time_str = format!("{}-{}-{} 23:59:59", year, month, day);

    let start_timestamp =
        chrono::NaiveDateTime::parse_from_str(&start_time_str, "%Y-%m-%d %H:%M:%S")
            .map(|dt| dt.and_utc().timestamp())
            .map_err(|e| format!("日期解析失败: {}", e))?;
    let end_timestamp = chrono::NaiveDateTime::parse_from_str(&end_time_str, "%Y-%m-%d %H:%M:%S")
        .map(|dt| dt.and_utc().timestamp())
        .map_err(|e| format!("日期解析失败: {}", e))?;

    let url = "https://api-one-wscn.awtmt.com/apiv1/finance/macrodatas";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[("start", start_timestamp), ("end", end_timestamp)])
        .send()
        .await
        .map_err(|e| format!("请求日历网关失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("华尔街见闻日历接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let items_arr = json_val["data"]["items"]
        .as_array()
        .ok_or_else(|| "缺失 data.items 字段".to_string())?;

    let mut result = Vec::new();
    for row in items_arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}
