//! 基金portfolio相关数据服务

use crate::modules::ak::macro_data::dto::MacroItem;
use serde_json::Value;
use std::collections::HashMap;

/// 天天基金 - 基金持仓股票明细
pub async fn fund_portfolio_hold_em(symbol: &str, year: &str) -> Result<Vec<MacroItem>, String> {
    let url = "https://fundf10.eastmoney.com/FundArchivesDatas.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header(
            "Referer",
            format!("https://fundf10.eastmoney.com/ccmx_{}.html", symbol),
        )
        .query(&[("type", "ccmx"), ("code", symbol), ("year", year)])
        .send()
        .await
        .map_err(|e| format!("请求持仓明细失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到包含 HTML 的 JSON")?;
    let end = text.rfind('}').ok_or("找不到 JSON 结束位置")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("JSON 解析失败: {}", e))?;

    let html_content = json_val["content"].as_str().unwrap_or_default();
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(html_content);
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

        if cells.len() >= 7 {
            let mut data = HashMap::new();
            data.insert("股票代码".to_string(), Value::String(cells[1].clone()));
            data.insert("股票名称".to_string(), Value::String(cells[2].clone()));
            data.insert("占净值比例".to_string(), Value::String(cells[6].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 天天基金 - 基金持有人结构
pub async fn fund_hold_structure_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/data/FundDataPortfolio_Interface.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("dt", "11"),
            ("mc", "cyrjgDetail"),
            ("st", "desc"),
            ("sc", "reportdate"),
            ("pi", "1"),
            ("pn", "500"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求持有人结构失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到结构数据边界")?;
    let end = text.rfind('}').ok_or("找不到结构数据结尾")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("解析失败: {}", e))?;

    let arr = json_val["data"].as_array().ok_or("缺失 data 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() >= 6 {
                let mut data = HashMap::new();
                data.insert("截止日期".to_string(), r[0].clone());
                data.insert("基金家数".to_string(), r[1].clone());
                data.insert("机构持有比例".to_string(), r[2].clone());
                data.insert("个人持有比例".to_string(), r[3].clone());
                data.insert("内部持有比例".to_string(), r[4].clone());
                data.insert("总份额".to_string(), r[5].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 巨潮资讯 - 基金定期报告股票持仓明细
pub async fn fund_report_stock_cninfo() -> Result<Vec<MacroItem>, String> {
    let url = "http://webapi.cninfo.com.cn/api/sysapi/p_sysapi1081";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .header("mktcode", "000001")
        .send()
        .await
        .map_err(|e| format!("请求巨潮股票持仓失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("巨潮接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["records"].as_array().ok_or("缺失 records 数组")?;

    let mut result = Vec::new();
    for row in arr {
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

/// 零壹智库 - 股票型基金仓位测算
pub async fn fund_stock_position_lg() -> Result<Vec<MacroItem>, String> {
    let url = "https://www.100ppi.com/sf/day-577.html";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求基金仓位测算失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("table.list-table tr").unwrap();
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

        if cells.len() >= 3 {
            let mut data = HashMap::new();
            data.insert("日期".to_string(), Value::String(cells[0].clone()));
            data.insert("仓位测算".to_string(), Value::String(cells[1].clone()));
            data.insert("变动".to_string(), Value::String(cells[2].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 零壹智库 - 混合型基金仓位测算
pub async fn fund_balance_position_lg() -> Result<Vec<MacroItem>, String> {
    let url = "https://www.100ppi.com/sf/day-578.html";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求混合型基金仓位测算失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("table.list-table tr").unwrap();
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

        if cells.len() >= 3 {
            let mut data = HashMap::new();
            data.insert("日期".to_string(), Value::String(cells[0].clone()));
            data.insert("仓位测算".to_string(), Value::String(cells[1].clone()));
            data.insert("变动".to_string(), Value::String(cells[2].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 零壹智库 - 灵活配置型基金仓位测算
pub async fn fund_linghuo_position_lg() -> Result<Vec<MacroItem>, String> {
    let url = "https://www.100ppi.com/sf/day-579.html";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求灵活配置型基金仓位测算失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("table.list-table tr").unwrap();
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

        if cells.len() >= 3 {
            let mut data = HashMap::new();
            data.insert("日期".to_string(), Value::String(cells[0].clone()));
            data.insert("仓位测算".to_string(), Value::String(cells[1].clone()));
            data.insert("变动".to_string(), Value::String(cells[2].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 巨潮资讯 - 基金定期报告行业配置明细
pub async fn fund_report_industry_allocation_cninfo() -> Result<Vec<MacroItem>, String> {
    let url = "http://webapi.cninfo.com.cn/api/sysapi/p_sysapi1082";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .header("mktcode", "000001")
        .send()
        .await
        .map_err(|e| format!("请求巨潮行业配置失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("巨潮接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["records"].as_array().ok_or("缺失 records 数组")?;

    let mut result = Vec::new();
    for row in arr {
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

/// 天天基金 - 基金持仓重大变动明细
pub async fn fund_portfolio_change_em(symbol: &str, year: &str) -> Result<Vec<MacroItem>, String> {
    let url = "https://fundf10.eastmoney.com/FundArchivesDatas.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header(
            "Referer",
            format!("https://fundf10.eastmoney.com/zgbd_{}.html", symbol),
        )
        .query(&[("type", "zgbd"), ("code", symbol), ("year", year)])
        .send()
        .await
        .map_err(|e| format!("请求持仓重大变动失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到包含 HTML 的 JSON")?;
    let end = text.rfind('}').ok_or("找不到 JSON 结束位置")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("JSON 解析失败: {}", e))?;

    let html_content = json_val["content"].as_str().unwrap_or_default();
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(html_content);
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
            data.insert("股票代码".to_string(), Value::String(cells[1].clone()));
            data.insert("股票名称".to_string(), Value::String(cells[2].clone()));
            data.insert(
                "本期累计买入金额".to_string(),
                Value::String(cells[3].clone()),
            );
            data.insert(
                "占期初基金资产净值比例".to_string(),
                Value::String(cells[4].clone()),
            );
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 巨潮资讯 - 基金报告资产配置明细
pub async fn fund_report_asset_allocation_cninfo() -> Result<Vec<MacroItem>, String> {
    let url = "http://webapi.cninfo.com.cn/api/sysapi/p_sysapi1080";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .header("mktcode", "000001")
        .send()
        .await
        .map_err(|e| format!("请求巨潮资产配置失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("巨潮接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["records"].as_array().ok_or("缺失 records 数组")?;

    let mut result = Vec::new();
    for row in arr {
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

/// 天天基金 - 基金持仓债券明细
pub async fn fund_portfolio_bond_hold_em(
    symbol: &str,
    year: &str,
) -> Result<Vec<MacroItem>, String> {
    let url = "https://fundf10.eastmoney.com/FundArchivesDatas.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header(
            "Referer",
            format!("https://fundf10.eastmoney.com/zqcc_{}.html", symbol),
        )
        .query(&[("type", "zqcc"), ("code", symbol), ("year", year)])
        .send()
        .await
        .map_err(|e| format!("请求持仓债券失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到包含 HTML 的 JSON")?;
    let end = text.rfind('}').ok_or("找不到 JSON 结束位置")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("JSON 解析失败: {}", e))?;

    let html_content = json_val["content"].as_str().unwrap_or_default();
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(html_content);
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
            data.insert("债券代码".to_string(), Value::String(cells[1].clone()));
            data.insert("债券名称".to_string(), Value::String(cells[2].clone()));
            data.insert("占净值比例".to_string(), Value::String(cells[3].clone()));
            data.insert("持仓市值".to_string(), Value::String(cells[4].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 天天基金 - 基金行业配置明细
pub async fn fund_portfolio_industry_allocation_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = "https://fundf10.eastmoney.com/FundArchivesDatas.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header(
            "Referer",
            format!("https://fundf10.eastmoney.com/hypz_{}.html", symbol),
        )
        .query(&[("type", "hypz"), ("code", symbol)])
        .send()
        .await
        .map_err(|e| format!("请求行业配置失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到包含 HTML 的 JSON")?;
    let end = text.rfind('}').ok_or("找不到 JSON 结束位置")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("JSON 解析失败: {}", e))?;

    let html_content = json_val["content"].as_str().unwrap_or_default();
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(html_content);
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
            data.insert("行业类别".to_string(), Value::String(cells[1].clone()));
            data.insert("占净值比例".to_string(), Value::String(cells[2].clone()));
            data.insert("市值".to_string(), Value::String(cells[3].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}
