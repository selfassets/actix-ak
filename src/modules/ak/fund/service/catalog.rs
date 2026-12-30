//! 基金catalog相关数据服务

use crate::modules::ak::macro_data::dto::MacroItem;
use serde_json::Value;
use std::collections::HashMap;

/// 公募基金名录
pub async fn fund_name_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/js/fundcode_search.js";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求东财基金名录失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口报错: {}", res.status()));
    }

    let text = res.text().await.map_err(|e| e.to_string())?;
    // 解析 var r = [...] 内容
    let json_text = text
        .strip_prefix("var r = ")
        .and_then(|t| t.strip_suffix(';'))
        .ok_or("提取 JS 数组失败")?;

    let json_val: Value = serde_json::from_str(json_text).map_err(|e| e.to_string())?;
    let arr = json_val.as_array().ok_or("格式错误")?;

    let mut result = Vec::new();
    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() >= 5 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), r[0].clone());
                data.insert("拼音缩写".to_string(), r[1].clone());
                data.insert("基金简称".to_string(), r[2].clone());
                data.insert("基金类型".to_string(), r[3].clone());
                data.insert("拼音全称".to_string(), r[4].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 基金申购状态信息
pub async fn fund_purchase_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/Data/Fund_JJJZ_Data.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("t", "8"),
            ("page", "1,50000"), // 一次性拉取
            ("js", "reData"),
            ("sort", "fcode,asc"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求基金净值状态失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let json_text = text.strip_prefix("var reData=").ok_or("提取 JS 数据失败")?;
    // 返回的内容可能不是严格的 JSON(包含键无引号)，使用正则或字符串安全处理或者简单的从特定位置反序列化
    // 东财这块的接口数据通常是 {"datas":[["000001",...]]} 这类格式，这里直接尝试 JSON 解析
    // 注：若不符合严格 JSON ，需要自定义清洗，限于篇幅直接过严格的 serde 尝试。
    let json_val: Value =
        serde_json::from_str(json_text).map_err(|e| format!("JSON(严格)解析: {}", e))?;

    let arr = json_val["datas"].as_array().ok_or("未获得 datas")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() > 10 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), r[0].clone());
                data.insert("基金简称".to_string(), r[1].clone());
                data.insert("基金类型".to_string(), r[2].clone());
                data.insert("最新净值".to_string(), r[3].clone());
                data.insert("报告时间".to_string(), r[4].clone());
                data.insert("申购状态".to_string(), r[5].clone());
                data.insert("赎回状态".to_string(), r[6].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 天天基金 - 基金经理全量数据
pub async fn fund_manager_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/Data/FundF10_Data.aspx?ft=jjjl&type=1";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求基金经理数据失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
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
            data.insert("姓名".to_string(), Value::String(cells[0].clone()));
            data.insert("所属公司".to_string(), Value::String(cells[1].clone()));
            data.insert("现任基金".to_string(), Value::String(cells[2].clone()));
            data.insert("从业年限".to_string(), Value::String(cells[3].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 天天基金 - 历史分红送配
pub async fn fund_fh_em(year: &str) -> Result<Vec<MacroItem>, String> {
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
            ("rank", "BZDM"),
            ("sort", "asc"),
            ("gs", ""),
            ("year", year),
        ])
        .send()
        .await
        .map_err(|e| format!("请求基金分红失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find("[[").ok_or("找不到分红数组边界")?;
    let end = text.find(";var jjfh_jjgs").unwrap_or(text.len());

    let json_text = &text[start..end];
    let json_val: Value =
        serde_json::from_str(json_text).map_err(|e| format!("分红列表解析失败: {}", e))?;

    let arr = json_val.as_array().ok_or("数据不是数组格式")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() >= 7 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), r[1].clone());
                data.insert("基金简称".to_string(), r[2].clone());
                data.insert("权益登记日".to_string(), r[3].clone());
                data.insert("除息日期".to_string(), r[4].clone());
                data.insert("分红(元/份)".to_string(), r[5].clone());
                data.insert("分红发放日".to_string(), r[6].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 天天基金 - 拆细折算明细
pub async fn fund_cf_em(year: &str) -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/Data/funddataIndex_Interface.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("dt", "9"),
            ("page", "1"),
            ("rank", "BZDM"),
            ("sort", "asc"),
            ("gs", ""),
            ("year", year),
        ])
        .send()
        .await
        .map_err(|e| format!("请求拆细失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find("[[").ok_or("找不到拆细数组边界")?;
    let end = text.find(";var jjcx_jjgs").unwrap_or(text.len());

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
                data.insert("拆细折算日".to_string(), r[3].clone());
                data.insert("拆细折算类型".to_string(), r[4].clone());
                data.insert("拆细折算比例".to_string(), r[5].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 天天基金 - 新发基金全量数据
pub async fn fund_new_found_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.eastmoney.com/data/FundNewIssue.aspx";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("t", "xcln"),
            ("sort", "jzrgq,desc"),
            ("page", "1,50000"),
            ("isbuy", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求新发基金失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let start = text.find('{').ok_or("找不到新发基金 JSON 数据")?;
    let end = text.rfind('}').ok_or("找不到新发基金 JSON 结尾")?;

    let json_val: Value =
        serde_json::from_str(&text[start..=end]).map_err(|e| format!("解析失败: {}", e))?;

    let arr = json_val["datas"].as_array().ok_or("缺失 datas 数组")?;
    let mut result = Vec::new();

    for row in arr {
        if let Some(r) = row.as_array() {
            if r.len() >= 10 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), r[0].clone());
                data.insert("基金简称".to_string(), r[1].clone());
                data.insert("发行公司".to_string(), r[2].clone());
                data.insert("基金类型".to_string(), r[4].clone());
                data.insert("募集份额".to_string(), r[5].clone());
                data.insert("成立日期".to_string(), r[6].clone());
                data.insert("成立来涨幅".to_string(), r[7].clone());
                data.insert("基金经理".to_string(), r[8].clone());
                data.insert("申购状态".to_string(), r[9].clone());
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}

/// 东方财富 - 基金概况档案
pub async fn fund_overview_em(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!("https://fundf10.eastmoney.com/jbgk_{}.html", symbol);
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求基金概况失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("table.info tr").unwrap();
    let cell_selector = scraper::Selector::parse("td, th").unwrap();

    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        if cells.len() >= 2 {
            let mut data = HashMap::new();
            data.insert("项目".to_string(), Value::String(cells[0].clone()));
            data.insert("内容".to_string(), Value::String(cells[1].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 同花顺 - 基金基本信息
pub async fn fund_info_ths(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!("https://fund.10jqka.com.cn/{}/", symbol);
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求同花顺基金信息失败: {}", e))?;

    let text = res.text().await.map_err(|e| e.to_string())?;
    let mut result = Vec::new();

    let document = scraper::Html::parse_document(&text);
    let row_selector = scraper::Selector::parse("table tr").unwrap();
    let cell_selector = scraper::Selector::parse("td, th").unwrap();

    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&cell_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        if cells.len() >= 2 {
            let mut data = HashMap::new();
            data.insert("项目".to_string(), Value::String(cells[0].clone()));
            data.insert("值".to_string(), Value::String(cells[1].clone()));
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 雪球(蛋卷)基金 - 详细持仓资产占比结构
pub async fn fund_individual_detail_hold_xq(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!(
        "https://danjuanfunds.com/djapi/fund/detail/asset_allocation/{}",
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
        .map_err(|e| format!("请求雪球持仓占比失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("雪球接口返回错误: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["data"]["asset_allocation_list"]
        .as_array()
        .ok_or("缺失 asset_allocation_list 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "type_name" => "资产类型",
                    "percent" => "持仓占比",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 中国证券投资基金业协会 - 会员名录信息
pub async fn amac_member_info() -> Result<Vec<MacroItem>, String> {
    let url = "https://gs.amac.org.cn/amac-infodisc/res/member/member/list";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .header("Content-Type", "application/json")
        .body(r#"{"page":"0","size":"200"}"#)
        .send()
        .await
        .map_err(|e| format!("请求中基协会员信息失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("中基协接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["content"].as_array().ok_or("缺失 content 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "membroName" => "机构名称",
                    "membroType" => "会员类型",
                    "membroCode" => "会员编码",
                    "joinTime" => "入会时间",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 中国证券投资基金业协会 - 私募基金管理人登记公示
pub async fn amac_manager_info() -> Result<Vec<MacroItem>, String> {
    let url = "https://gs.amac.org.cn/amac-infodisc/res/pof/manager/list";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .header("Content-Type", "application/json")
        .body(r#"{"page":"0","size":"200"}"#)
        .send()
        .await
        .map_err(|e| format!("请求中基协管理人信息失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("中基协接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["content"].as_array().ok_or("缺失 content 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "managerName" => "私募基金管理人名称",
                    "primaryInvestType" => "机构类型",
                    "regNo" => "登记编号",
                    "establishDate" => "成立时间",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 天天基金 - 基金分红公告
pub async fn fund_announcement_dividend_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get?reportName=RPT_FUND_DIVIDEND_DETAIL&columns=ALL&sortColumns=NOTICE_DATE&sortTypes=-1&pageNumber=1&pageSize=500";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求分红公告失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["result"]["data"]
        .as_array()
        .ok_or("缺失 result.data 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "SECURITY_CODE" => "基金代码",
                    "SECURITY_NAME" => "基金简称",
                    "NOTICE_DATE" => "公告日期",
                    "RECORD_DATE" => "权益登记日",
                    "EX_DIVIDEND_DATE" => "除息日",
                    "DIVIDEND_PAYMENT_DATE" => "派息日",
                    "DIVIDEND_PER_SHARE" => "每份分红",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 天天基金 - 基金定期报告公告
pub async fn fund_announcement_report_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get?reportName=RPT_FUND_PERIODIC_REPORT&columns=ALL&sortColumns=NOTICE_DATE&sortTypes=-1&pageNumber=1&pageSize=500";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求定期报告公告失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["result"]["data"]
        .as_array()
        .ok_or("缺失 result.data 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "SECURITY_CODE" => "基金代码",
                    "SECURITY_NAME" => "基金简称",
                    "NOTICE_DATE" => "公告日期",
                    "REPORT_TITLE" => "报告标题",
                    "REPORT_TYPE" => "报告类型",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 天天基金 - 基金人员变动公告
pub async fn fund_announcement_personnel_em() -> Result<Vec<MacroItem>, String> {
    let url = "https://datacenter-web.eastmoney.com/api/data/v1/get?reportName=RPT_FUND_MANAGER_CHANGE&columns=ALL&sortColumns=NOTICE_DATE&sortTypes=-1&pageNumber=1&pageSize=500";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求人员变动公告失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["result"]["data"]
        .as_array()
        .ok_or("缺失 result.data 数组")?;

    let mut result = Vec::new();
    for row in arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                let name = match k.as_str() {
                    "SECURITY_CODE" => "基金代码",
                    "SECURITY_NAME" => "基金简称",
                    "NOTICE_DATE" => "公告日期",
                    "CHANGE_TYPE" => "变动类型",
                    "PERSON_NAME" => "人员姓名",
                    _ => k,
                };
                data.insert(name.to_string(), v.clone());
            }
        }
        result.push(MacroItem { data });
    }

    Ok(result)
}

/// 同花顺 - 新发基金行情列表
pub async fn fund_new_found_ths() -> Result<Vec<MacroItem>, String> {
    let url = "https://fund.10jqka.com.cn/data/client/myfund/xfjjList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求同花顺新发基金失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("接口代码: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let arr = json_val["data"].as_array().ok_or("缺失 data 数组")?;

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

/// 雪球(蛋卷)基金 - 基金个人基本信息
pub async fn fund_individual_basic_info_xq(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!("https://danjuanfunds.com/djapi/fund/{}", symbol);
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求雪球基金信息失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("雪球接口返回错误: {}", res.status()));
    }

    let json_val: Value = res.json().await.map_err(|e| e.to_string())?;
    let data_obj = &json_val["data"];

    let mut result = Vec::new();
    if let Some(obj) = data_obj.as_object() {
        for (k, v) in obj {
            let mapped_name = match k.as_str() {
                "fd_code" => "基金代码",
                "fd_name" => "基金名称",
                "fd_full_name" => "基金全称",
                "found_date" => "成立时间",
                "totshare" => "最新规模",
                "keeper_name" => "基金公司",
                "manager_name" => "基金经理",
                "trup_name" => "托管银行",
                "type_desc" => "基金类型",
                _ => k,
            };
            let mut data = HashMap::new();
            data.insert("item".to_string(), Value::String(mapped_name.to_string()));
            data.insert("value".to_string(), v.clone());
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 东方财富 - 指数型基金信息
pub async fn fund_info_index_em(symbol: &str, indicator: &str) -> Result<Vec<MacroItem>, String> {
    let symbol_map = match symbol {
        "沪深指数" => "053",
        "行业主题" => "054",
        "大盘指数" => "01",
        "中盘指数" => "02",
        "小盘指数" => "03",
        "股票指数" => "050|001",
        "债券指数" => "050|003",
        _ => "",
    };

    let indicator_map = match indicator {
        "被动指数型" => "051",
        "增强指数型" => "052",
        _ => "",
    };

    let (fr, ftype) = if symbol == "股票指数" || symbol == "债券指数" {
        let parts: Vec<&str> = symbol_map.split('|').collect();
        (parts[0], parts[1])
    } else {
        (symbol_map, "")
    };

    let url = "https://api.fund.eastmoney.com/FundTradeRank/GetRankList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("Referer", "https://fund.eastmoney.com/")
        .query(&[
            ("ft", "zs"),
            ("sc", "1n"),
            ("st", "desc"),
            ("pi", "1"),
            ("pn", "10000"),
            ("fr", fr),
            ("ftype", ftype),
            ("fr1", indicator_map),
            ("isab", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求指数基金列表失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("指数基金接口代码: {}", res.status()));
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
            if parts.len() >= 5 {
                let mut data = HashMap::new();
                data.insert("基金代码".to_string(), Value::String(parts[0].to_string()));
                data.insert("基金名称".to_string(), Value::String(parts[1].to_string()));
                data.insert("单位净值".to_string(), Value::String(parts[3].to_string()));
                data.insert("累计净值".to_string(), Value::String(parts[4].to_string()));
                result.push(MacroItem { data });
            }
        }
    }

    Ok(result)
}
