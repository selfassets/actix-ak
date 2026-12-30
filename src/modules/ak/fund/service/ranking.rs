//! 基金ranking相关数据服务

use crate::modules::ak::macro_data::dto::MacroItem;
use serde_json::Value;
use std::collections::HashMap;

/// 东方财富 - 开放式基金排行
pub async fn fund_open_fund_rank_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = "https://api.fund.eastmoney.com/FundTradeRank/GetRankList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "https://fund.eastmoney.com/")
        .query(&[
            ("ft", symbol),
            ("sc", "1z"),
            ("st", "desc"),
            ("pi", "1"),
            ("pn", "10000"),
            ("isab", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求开放式基金排行失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("排行接口错误: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let data_str = json_val["Data"].as_str().ok_or("缺失 Data 字符串")?;
    let inner_json: Value = serde_json::from_str(data_str).map_err(|e| e.to_string())?;

    let arr = inner_json["datas"]
        .as_array()
        .ok_or("未检测到 datas 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(s) = row.as_str() {
            let parts: Vec<&str> = s.split('|').collect();
            if parts.len() >= 7 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), Value::String(parts[0].to_string()));
                data.insert("基金简称".to_string(), Value::String(parts[1].to_string()));
                data.insert("单位净值".to_string(), Value::String(parts[3].to_string()));
                data.insert("累计净值".to_string(), Value::String(parts[4].to_string()));
                data.insert("日增长率".to_string(), Value::String(parts[5].to_string()));
                data.insert("近1周".to_string(), Value::String(parts[6].to_string()));
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 天天基金 - 基金评级全量总汇
pub async fn fund_rating_all() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/data/fundrating.html";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求基金评级总汇失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("div#fundinfo table tr").unwrap();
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
            data.insert("代码".to_string(), Value::String(cells[0].clone()));
            data.insert("简称".to_string(), Value::String(cells[1].clone()));
            data.insert("基金经理".to_string(), Value::String(cells[2].clone()));
            data.insert("基金公司".to_string(), Value::String(cells[3].clone()));
            data.insert("5星评级家数".to_string(), Value::String(cells[4].clone()));
            data.insert("晨星评级".to_string(), Value::String(cells[5].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 天天基金 - 分红排行
pub async fn fund_fh_rank_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/Data/funddataIndex_Interface.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("dt", "8"),
            ("page", "1"),
            ("rank", "FHFCZ"),
            ("sort", "desc"),
            ("gs", ""),
        ])
        .send()
        .await
        .map_err(|e| format!("请求分红排行失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find("[[").ok_or("找不到分红排行数组边界")?;
    let end = text.find(";var jjfh_jjgs").unwrap_or(text.len());

    let json_text = &text[start..end];
    let json_val: Value =
        serde_json::from_str(json_text).map_err(|e| format!("解析失败: {}", e))?;

    let arr = json_val.as_array().ok_or("数据不是数组格式")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() >= 6 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), r[1].clone());
                data.insert("基金简称".to_string(), r[2].clone());
                data.insert("累计分红次数".to_string(), r[3].clone());
                data.insert("累计分红金额".to_string(), r[5].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 东方财富 - 场内交易型基金(ETF/LOF)业绩排行
pub async fn fund_exchange_rank_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://api.fund.eastmoney.com/FundTradeRank/GetRankList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "https://fund.eastmoney.com/")
        .query(&[
            ("ft", "cn"),
            ("sc", "1z"),
            ("st", "desc"),
            ("pi", "1"),
            ("pn", "10000"),
            ("isab", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求场内基金排行失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口状态码错误: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let data_str = json_val["Data"].as_str().ok_or("缺失 Data 字符串")?;
    let inner_json: Value = serde_json::from_str(data_str).map_err(|e| e.to_string())?;

    let arr = inner_json["datas"]
        .as_array()
        .ok_or("未检测到 datas 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(s) = row.as_str() {
            let parts: Vec<&str> = s.split('|').collect();
            if parts.len() >= 7 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), Value::String(parts[0].to_string()));
                data.insert("基金简称".to_string(), Value::String(parts[1].to_string()));
                data.insert("单位净值".to_string(), Value::String(parts[3].to_string()));
                data.insert("累计净值".to_string(), Value::String(parts[4].to_string()));
                data.insert("日增长率".to_string(), Value::String(parts[5].to_string()));
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 雪球(蛋卷)基金 - 历史历史业绩表现
pub async fn fund_individual_achievement_xq(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!("https://danjuanfunds.com/djapi/fund/achievement/{}", symbol);
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求雪球基金业绩失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("雪球接口报错: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["data"]["achievement_list"]
        .as_array()
        .ok_or("缺失 achievement_list 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "period" => "周期",
                    "achievement" => "业绩率",
                    "rank" => "同类排名",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 雪球(蛋卷)基金 - 盈利概率预测分析
pub async fn fund_individual_profit_probability_xq(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!(
        "https://danjuanfunds.com/djapi/fund/profit_ratio/{}",
        symbol
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求雪球盈利概率失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("雪球接口返回错误: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["data"]["profit_ratio_list"]
        .as_array()
        .ok_or("缺失 profit_ratio_list 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "holding_days" => "持有天数",
                    "profit_ratio" => "盈利概率",
                    "avg_yield" => "平均收益率",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 天天基金 - 上海证券基金评级
pub async fn fund_rating_sh() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/data/fundrating_3.html";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求上海证券评级失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("div#fundinfo table tr").unwrap();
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
            data.insert("代码".to_string(), Value::String(cells[0].clone()));
            data.insert("简称".to_string(), Value::String(cells[1].clone()));
            data.insert(
                "上海证券3年评级".to_string(),
                Value::String(cells[3].clone()),
            );
            data.insert(
                "上海证券5年评级".to_string(),
                Value::String(cells[4].clone()),
            );
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 天天基金 - 招商证券基金评级
pub async fn fund_rating_zs() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/data/fundrating_2.html";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求招商证券评级失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("div#fundinfo table tr").unwrap();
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
            data.insert("代码".to_string(), Value::String(cells[0].clone()));
            data.insert("简称".to_string(), Value::String(cells[1].clone()));
            data.insert(
                "招商证券3年评级".to_string(),
                Value::String(cells[3].clone()),
            );
            data.insert(
                "招商证券5年评级".to_string(),
                Value::String(cells[4].clone()),
            );
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 天天基金 - 济安金信基金评级
pub async fn fund_rating_ja() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/data/fundrating_4.html";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求济安金信评级失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("div#fundinfo table tr").unwrap();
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
            data.insert("代码".to_string(), Value::String(cells[0].clone()));
            data.insert("简称".to_string(), Value::String(cells[1].clone()));
            data.insert(
                "济安金信3年评级".to_string(),
                Value::String(cells[3].clone()),
            );
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 东方财富 - 货币型基金业绩排行
pub async fn fund_money_rank_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://api.fund.eastmoney.com/FundTradeRank/GetRankList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "https://fund.eastmoney.com/")
        .query(&[
            ("ft", "hb"),
            ("sc", "1z"),
            ("st", "desc"),
            ("pi", "1"),
            ("pn", "10000"),
            ("isab", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求货币型基金排行失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口状态码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let data_str = json_val["Data"].as_str().ok_or("缺失 Data 字符串")?;
    let inner_json: Value = serde_json::from_str(data_str).map_err(|e| e.to_string())?;

    let arr = inner_json["datas"]
        .as_array()
        .ok_or("未检测到 datas 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(s) = row.as_str() {
            let parts: Vec<&str> = s.split('|').collect();
            if parts.len() >= 6 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), Value::String(parts[0].to_string()));
                data.insert("基金简称".to_string(), Value::String(parts[1].to_string()));
                data.insert("万份收益".to_string(), Value::String(parts[3].to_string()));
                data.insert(
                    "7日年化收益率".to_string(),
                    Value::String(parts[4].to_string()),
                );
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 东方财富 - 理财型基金业绩排行
pub async fn fund_lcx_rank_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://api.fund.eastmoney.com/FundTradeRank/GetRankList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "https://fund.eastmoney.com/")
        .query(&[
            ("ft", "lc"),
            ("sc", "1z"),
            ("st", "desc"),
            ("pi", "1"),
            ("pn", "10000"),
            ("isab", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求理财型基金排行失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口状态码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let data_str = json_val["Data"].as_str().ok_or("缺失 Data 字符串")?;
    let inner_json: Value = serde_json::from_str(data_str).map_err(|e| e.to_string())?;

    let arr = inner_json["datas"]
        .as_array()
        .ok_or("未检测到 datas 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(s) = row.as_str() {
            let parts: Vec<&str> = s.split('|').collect();
            if parts.len() >= 6 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), Value::String(parts[0].to_string()));
                data.insert("基金简称".to_string(), Value::String(parts[1].to_string()));
                data.insert("万份收益".to_string(), Value::String(parts[3].to_string()));
                data.insert(
                    "7日年化收益率".to_string(),
                    Value::String(parts[4].to_string()),
                );
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 东方财富 - 香港基金业绩排行
pub async fn fund_hk_rank_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://api.fund.eastmoney.com/FundTradeRank/GetRankList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "https://fund.eastmoney.com/")
        .query(&[
            ("ft", "hk"),
            ("sc", "1z"),
            ("st", "desc"),
            ("pi", "1"),
            ("pn", "10000"),
            ("isab", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求香港基金排行失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口状态码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let data_str = json_val["Data"].as_str().ok_or("缺失 Data 字符串")?;
    let inner_json: Value = serde_json::from_str(data_str).map_err(|e| e.to_string())?;

    let arr = inner_json["datas"]
        .as_array()
        .ok_or("未检测到 datas 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(s) = row.as_str() {
            let parts: Vec<&str> = s.split('|').collect();
            if parts.len() >= 7 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), Value::String(parts[0].to_string()));
                data.insert("基金简称".to_string(), Value::String(parts[1].to_string()));
                data.insert("单位净值".to_string(), Value::String(parts[3].to_string()));
                data.insert("日增长率".to_string(), Value::String(parts[5].to_string()));
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 雪球(蛋卷)基金 - 基金诊断分析与风格评估
pub async fn fund_individual_analysis_xq(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!("https://danjuanfunds.com/djapi/fund/derived/{}", symbol);
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求雪球基金分析失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("雪球接口返回错误: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let data_obj = &json_val["data"];

    let mut result = Vec::new();
    if let Some(obj) = data_obj.as_object() {
        for (k, v) in obj {
            let mut data = HashMap::new();
            data.insert("项目".to_string(), Value::String(k.clone()));
            data.insert("分析值".to_string(), v.clone());
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}
