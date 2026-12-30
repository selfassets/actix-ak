//! 中国与全球宏观经济数据服务

use crate::modules::ak::macro_data::dto::MacroItem;
use std::collections::HashMap;

pub mod akshare;
pub use akshare::{fetch_akshare_macro_source, is_supported_akshare_macro_source};
pub mod caixin;
pub use caixin::{fetch_caixin_macro, is_supported_caixin_macro};
pub mod sina_macro;
pub use sina_macro::{fetch_sina_macro, is_supported_sina_macro};
pub mod special_sources;
pub use special_sources::{
    fetch_baidu_macro_calendar, fetch_china_freight_index, fetch_china_social_financing,
    fetch_usa_crude_production,
};
pub mod ths_macro;
pub use ths_macro::{fetch_ths_macro, is_supported_ths_macro};
pub mod china;
pub use china::*;
pub mod usa;
pub use usa::*;
pub mod international;
pub use international::*;

/// 金十 API 通用抓取函数
async fn fetch_jin10_macro_report(report_id: &str) -> Result<Vec<MacroItem>, String> {
    let url = "https://datacenter-api.jin10.com/reports/list_v2";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("x-app-id", "rU6QIu7JHe2gOUeR")
        .header("x-version", "1.0.0")
        .query(&[("report_id", report_id)])
        .send()
        .await
        .map_err(|e| format!("请求金十宏观接口失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("金十宏观接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let keys_arr = json_val["data"]["keys"]
        .as_array()
        .ok_or_else(|| "缺失 keys 字段".to_string())?;
    let values_arr = json_val["data"]["values"]
        .as_array()
        .ok_or_else(|| "缺失 values 字段".to_string())?;

    let mut col_names = Vec::new();
    for k in keys_arr {
        if let Some(name) = k["name"].as_str() {
            col_names.push(name.to_string());
        }
    }

    let mut result = Vec::new();
    for row in values_arr {
        if let Some(val_row) = row.as_array() {
            let mut data = HashMap::new();
            for (i, val) in val_row.iter().enumerate() {
                let name = col_names
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| format!("col_{}", i));
                data.insert(name, val.clone());
            }
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 央行利率（按 attr_id 抓取金十数据）
async fn fetch_jin10_interest_rate(attr_id: &str, name: &str) -> Result<Vec<MacroItem>, String> {
    let url = "https://datacenter-api.jin10.com/reports/list_v2";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .header("x-app-id", "rU6QIu7JHe2gOUeR")
        .header("x-version", "1.0.0")
        .query(&[("category", "ec"), ("attr_id", attr_id)])
        .send()
        .await
        .map_err(|e| format!("请求金十央行利率接口失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("金十央行利率接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let values_arr = json_val["data"]["values"]
        .as_array()
        .ok_or_else(|| "缺失 values 字段".to_string())?;

    let mut result = Vec::new();
    for row in values_arr {
        if let Some(val_row) = row.as_array() {
            let mut data = HashMap::new();
            data.insert(
                "商品".to_string(),
                serde_json::Value::String(name.to_string()),
            );
            if let Some(v) = val_row.first() {
                data.insert("日期".to_string(), v.clone());
            }
            if let Some(v) = val_row.get(1) {
                data.insert("今值".to_string(), v.clone());
            }
            if let Some(v) = val_row.get(2) {
                data.insert("预测值".to_string(), v.clone());
            }
            if let Some(v) = val_row.get(3) {
                data.insert("前值".to_string(), v.clone());
            }
            result.push(MacroItem { data });
        }
    }

    Ok(result)
}

/// 解析东方财富宏观数据 (通用)
async fn fetch_eastmoney_macro_data(
    report_name: &str,
    columns: &str,
) -> Result<Vec<MacroItem>, String> {
    let url = format!("https://datacenter-web.eastmoney.com/api/data/v1/get?reportName={}&columns={}&sortColumns=REPORT_DATE&sortTypes=-1&pageNumber=1&pageSize=2000", report_name, columns);
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求东方财富接口失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("东方财富接口状态码: {}", res.status()));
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

/// 东方财富英国深度宏观指标通用抓取函数
async fn fetch_eastmoney_uk_macro_data(symbol: &str) -> Result<Vec<MacroItem>, String> {
    let url = format!(
        "https://datacenter-web.eastmoney.com/api/data/v1/get?reportName=RPT_ECONOMICVALUE_BRITAIN&columns=ALL&filter=(INDICATOR_ID=%22{}%22)&pageNumber=1&pageSize=5000&sortColumns=REPORT_DATE&sortTypes=-1&source=WEB&client=WEB",
        symbol
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求英国东财接口失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("东方财富英国接口状态码: {}", res.status()));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_get_macro_china_lpr() {
        let res = get_macro_china_lpr().await;
        if let Ok(data) = res {
            println!("LPR 数据获取成功，条数: {}", data.len());
        }
    }

    #[tokio::test]
    async fn test_get_macro_bank_newzealand_interest_rate() {
        let res = get_macro_bank_newzealand_interest_rate().await;
        assert!(res.is_ok(), "获取新西兰利率失败: {:?}", res.err());
    }
}
