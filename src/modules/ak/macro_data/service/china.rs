//! 中国宏观经济数据服务

use super::*;

/// 1. 中国 GDP 年率/季率
pub async fn get_macro_china_gdp() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("61").await
}

/// 2. 中国 CPI 年率
pub async fn get_macro_china_cpi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("62").await
}

/// 3. 中国 PPI 年率
pub async fn get_macro_china_ppi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("63").await
}

/// 4. 中国官方 PMI 数据
pub async fn get_macro_china_pmi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("64").await
}

/// 5. 中国社会融资规模
pub async fn get_macro_china_shrzgm() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("67").await
}

/// 6. 中国 M2 货币供应量
pub async fn get_macro_china_m2() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("68").await
}

/// 7. 中国 LPR 贷款市场报价利率 (东方财富/新浪)
pub async fn get_macro_china_lpr() -> Result<Vec<MacroItem>, String> {
    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get?reportName=RPT_LPR_IPC&columns=TRADE_DATE,LPR_1Y,LPR_5Y&sortColumns=TRADE_DATE&sortTypes=-1&pageNumber=1&pageSize=500";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求 LPR 失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("东方财富 LPR 接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let data_arr = json_val["result"]["data"]
        .as_array()
        .ok_or_else(|| "缺失 result.data 字段".to_string())?;

    let mut result = Vec::new();
    for row in data_arr {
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

/// 12. 中国央行基准利率决议
pub async fn get_macro_bank_china_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("65").await
}

/// 23. 中国以美元计算出口年率报告
pub async fn get_macro_china_exports_yoy() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("66", "中国以美元计算出口年率报告").await
}

/// 24. 中国以美元计算进口年率报告
pub async fn get_macro_china_imports_yoy() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("77", "中国以美元计算进口年率报告").await
}

/// 25. 中国以美元计算贸易帐报告
pub async fn get_macro_china_trade_balance() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("61", "中国以美元计算贸易帐报告").await
}

/// 26. 中国规模以上工业增加值年率报告
pub async fn get_macro_china_industrial_production_yoy() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("58", "中国规模以上工业增加值年率报告").await
}

/// 27. 中国财新制造业 PMI 终值报告
pub async fn get_macro_china_cx_pmi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("73", "中国财新制造业PMI终值报告").await
}

/// 28. 中国财新服务业 PMI 报告
pub async fn get_macro_china_cx_services_pmi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("67", "中国财新服务业PMI报告").await
}

/// 29. 中国官方非制造业 PMI 报告
pub async fn get_macro_china_non_man_pmi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("75", "中国官方非制造业PMI报告").await
}

/// 30. 中国外汇储备报告
pub async fn get_macro_china_fx_reserves_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("76", "中国外汇储备报告").await
}

/// 71. 中国城镇调查失业率报告
pub async fn get_macro_china_urban_unemployment() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("78", "中国城镇调查失业率报告").await
}

/// 72. 中国社会消费品零售总额年率报告
pub async fn get_macro_china_consumer_goods_retail() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("79", "中国社会消费品零售总额年率报告").await
}

/// 73. 中国 CPI 月率报告
pub async fn get_macro_china_cpi_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("83", "中国CPI月率报告").await
}

/// 74. 中国 PPI 年率报告
pub async fn get_macro_china_ppi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("60", "中国PPI年率报告").await
}

/// 75. 中国官方制造业 PMI 报告
pub async fn get_macro_china_pmi_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("65", "中国官方制造业PMI报告").await
}

/// 76. 中国 M2 货币供应年率报告
pub async fn get_macro_china_m2_yearly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("59", "中国M2货币供应年率报告").await
}

/// 86. 香港 CPI 年率报告
pub async fn get_macro_china_hk_cpi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("68", "香港CPI年率报告").await
}

/// 87. 香港失业率报告
pub async fn get_macro_china_hk_rate_of_unemployment() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("69", "香港失业率报告").await
}

/// 88. 香港 GDP 年率报告
pub async fn get_macro_china_hk_gbp() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("70", "香港GDP年率报告").await
}

/// 89. 香港贸易帐报告
pub async fn get_macro_china_hk_trade_diff_ratio() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("75", "香港贸易帐报告").await
}

/// 95. 中国城镇固定资产投资 (东方财富)
pub async fn get_macro_china_gdzctz() -> Result<Vec<MacroItem>, String> {
    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get?reportName=RPT_ECONOMY_ASSET_INVEST&columns=REPORT_DATE,TIME,BASE,BASE_SAME,BASE_SEQUENTIAL,BASE_ACCUMULATE&sortColumns=REPORT_DATE&sortTypes=-1&pageNumber=1&pageSize=2000";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求中国固定资产投资失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("东方财富固投接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let data_arr = json_val["result"]["data"]
        .as_array()
        .ok_or_else(|| "缺失 result.data 字段".to_string())?;

    let mut result = Vec::new();
    for row in data_arr {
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

/// 96. 中国海关进出口状况 (东方财富)
pub async fn get_macro_china_hgjck() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_macro_data("RPT_ECONOMY_CUSTOMS", "REPORT_DATE,TIME,EXIT_INPUT_AMOUNT_SAME,EXIT_INPUT_AMOUNT_ACCUMULATE,EXIT_AMOUNT_SAME,EXIT_AMOUNT_ACCUMULATE,INPUT_AMOUNT_SAME,INPUT_AMOUNT_ACCUMULATE").await
}

/// 97. 中国财政收入 (东方财富)
pub async fn get_macro_china_czsr() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_macro_data(
        "RPT_ECONOMY_REVENUE",
        "REPORT_DATE,TIME,BASE,BASE_SAME,BASE_SEQUENTIAL,BASE_ACCUMULATE",
    )
    .await
}

/// 98. 中国外汇信贷及外商投资 (东方财富)
pub async fn get_macro_china_whxd() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_macro_data("RPT_ECONOMY_FOREIGN_LOAN", "REPORT_DATE,TIME,LOAN_AMOUNT,LOAN_AMOUNT_SAME,LOAN_AMOUNT_SEQUENTIAL,LOAN_AMOUNT_ACCUMULATE").await
}

/// 99. 中国消费者信心指数 (东方财富)
pub async fn get_macro_china_xfzxx() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_macro_data("RPT_ECONOMY_CONSUME_TKI", "REPORT_DATE,TIME,CONSUMER_INDEX,CONSUMER_INDEX_SAME,CONSUMER_INDEX_SEQUENTIAL,SATISFY_INDEX").await
}

/// 100. 中国存款准备金率 (东方财富)
pub async fn get_macro_china_reserve_requirement_ratio() -> Result<Vec<MacroItem>, String> {
    fetch_eastmoney_macro_data("RPT_ECONOMY_RMB_DEPOSIT", "REPORT_DATE,TIME,LARGE_DEPOSIT,SMALL_DEPOSIT,CHANGED_REASON,BEFORE_LARGE_DEPOSIT,BEFORE_SMALL_DEPOSIT").await
}

/// 115. 香港楼宇买卖合约（件数）报告
pub async fn get_macro_china_hk_building_volume() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("68", "香港楼宇买卖合约件数报告").await
}

/// 116. 香港楼宇买卖合约（金额）报告
pub async fn get_macro_china_hk_building_amount() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("69", "香港楼宇买卖合约金额报告").await
}

/// 126. 同花顺-数据中心-宏观数据-新增人民币贷款
pub async fn get_macro_rmb_loan() -> Result<Vec<MacroItem>, String> {
    let url = "https://data.10jqka.com.cn/macro/loan/";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求同花顺贷款失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("同花顺贷款接口状态码: {}", res.status()));
    }

    let html_text = res
        .text()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;
    let mut result = Vec::new();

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

        if cells.len() >= 6 {
            let mut data = HashMap::new();
            data.insert(
                "月份".to_string(),
                serde_json::Value::String(cells[0].clone()),
            );
            data.insert(
                "新增人民币贷款-总额".to_string(),
                serde_json::Value::String(cells[1].clone()),
            );
            data.insert(
                "新增人民币贷款-同比".to_string(),
                serde_json::Value::String(cells[2].clone()),
            );
            data.insert(
                "新增人民币贷款-环比".to_string(),
                serde_json::Value::String(cells[3].clone()),
            );
            data.insert(
                "累计人民币贷款-总额".to_string(),
                serde_json::Value::String(cells[4].clone()),
            );
            data.insert(
                "累计人民币贷款-同比".to_string(),
                serde_json::Value::String(cells[5].clone()),
            );
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 127. 同花顺-数据中心-宏观数据-人民币存款余额
pub async fn get_macro_rmb_deposit() -> Result<Vec<MacroItem>, String> {
    let url = "https://data.10jqka.com.cn/macro/rmb/";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求同花顺存款失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("同花顺存款接口状态码: {}", res.status()));
    }

    let html_text = res
        .text()
        .await
        .map_err(|e| format!("读取响应失败: {}", e))?;
    let mut result = Vec::new();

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

        if cells.len() >= 4 {
            let mut data = HashMap::new();
            data.insert(
                "月份".to_string(),
                serde_json::Value::String(cells[0].clone()),
            );
            data.insert(
                "新增存款-数量".to_string(),
                serde_json::Value::String(cells[1].clone()),
            );
            data.insert(
                "新增存款-同比".to_string(),
                serde_json::Value::String(cells[2].clone()),
            );
            data.insert(
                "新增存款-环比".to_string(),
                serde_json::Value::String(cells[3].clone()),
            );
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}
