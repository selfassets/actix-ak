//! 债券数据服务
//!
//! 提供可转债、中国/美国国债收益率等数据获取与解析

pub(super) use crate::modules::ak::bond::dto::{
    BondAvailableIndexItem, BondBuyBackItem, BondCbAdjLogJslItem, BondCbProfileItem,
    BondCbondIndexItem, BondCbondQuery, BondChinaCloseReturnItem, BondChinaMoneyItem,
    BondChinaYieldItem, BondCovComparisonItem, BondCovInfoThsItem, BondDebtNafmiiItem,
    BondGbKlineItem, BondInfoCmItem, BondInfoCmQuery, BondInfoCmQueryItem, BondInfoDetailCmItem,
    BondIssueCninfoItem, BondJslItem, BondQuery, BondSpotDealItem, BondSpotQuoteItem,
    BondSseSummaryItem, BondZhCovSpotItem, BondZhCovValueAnalysisItem, BondZhHsSpotItem,
    BondZhUsRateItem,
};
pub(super) use std::collections::HashMap;

pub mod market;
pub use market::*;
pub mod rates;
pub use rates::*;
pub mod convertibles;
pub mod extra_convertibles;
pub mod extra_indices;
pub mod extra_issue;
pub use convertibles::*;
pub mod information;
pub use information::*;

/// 解析新浪可转债中心返回的 JSON 列表
fn parse_sina_cov_spot_json(json_str: &str) -> Result<Vec<BondZhCovSpotItem>, String> {
    let list: Vec<HashMap<String, serde_json::Value>> =
        serde_json::from_str(json_str).map_err(|e| format!("解析可转债 JSON 数据失败: {}", e))?;

    let mut result = Vec::new();
    for item in list {
        let code = item
            .get("code")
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

        result.push(BondZhCovSpotItem {
            code,
            name,
            trade,
            change_price,
            change_percent,
            extra: item,
        });
    }

    Ok(result)
}

/// 通用请求新浪国债历史行情接口
async fn fetch_sina_gb_daily(symbol_code: &str) -> Result<Vec<BondGbKlineItem>, String> {
    let url = format!(
        "https://bond.finance.sina.com.cn/hq/gb/daily?symbol={}",
        symbol_code
    );
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求新浪国债接口失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("新浪国债接口响应状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 响应失败: {}", e))?;
    let data_arr = json_val["result"]["data"]
        .as_array()
        .ok_or_else(|| "响应结果中缺失 result.data 列表".to_string())?;

    let mut result = Vec::new();
    for row in data_arr {
        if let Some(arr) = row.as_array() {
            if arr.len() >= 6 {
                let date = arr[0].as_str().map(|s| s.to_string());
                let open = arr[1].as_str().and_then(|s| s.parse::<f64>().ok());
                let high = arr[2].as_str().and_then(|s| s.parse::<f64>().ok());
                let low = arr[3].as_str().and_then(|s| s.parse::<f64>().ok());
                let close = arr[4].as_str().and_then(|s| s.parse::<f64>().ok());
                let volume = arr[5].as_str().and_then(|s| s.parse::<f64>().ok());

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

/// 通用请求东方财富质押式国债逆回购行情
async fn fetch_eastmoney_buy_back(fs_param: &str) -> Result<Vec<BondBuyBackItem>, String> {
    let url = "https://push2.eastmoney.com/api/qt/clist/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("np", "1"),
            ("fltt", "1"),
            ("invt", "2"),
            ("fs", fs_param),
            (
                "fields",
                "f12,f13,f14,f1,f2,f4,f3,f152,f17,f18,f15,f16,f5,f6",
            ),
            ("fid", "f6"),
            ("pn", "1"),
            ("pz", "50"),
            ("po", "1"),
            ("dect", "1"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求质押式回购行情失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("东方财富接口响应状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 响应失败: {}", e))?;
    let diff_arr = json_val["data"]["diff"]
        .as_array()
        .ok_or_else(|| "响应结果中缺失 data.diff 列表".to_string())?;

    let mut result = Vec::new();
    for row in diff_arr {
        let code = row["f12"].as_str().map(|s| s.to_string());
        let name = row["f14"].as_str().map(|s| s.to_string());
        let price = row["f2"].as_f64().map(|v| v / 1000.0);
        let change_price = row["f4"].as_f64().map(|v| v / 1000.0);
        let change_percent = row["f3"].as_f64().map(|v| v / 100.0);
        let open = row["f17"].as_f64().map(|v| v / 1000.0);
        let high = row["f15"].as_f64().map(|v| v / 1000.0);
        let low = row["f16"].as_f64().map(|v| v / 1000.0);
        let close = row["f18"].as_f64().map(|v| v / 1000.0);
        let volume = row["f5"].as_f64();
        let amount = row["f6"].as_f64();

        result.push(BondBuyBackItem {
            code,
            name,
            price,
            change_price,
            change_percent,
            open,
            high,
            low,
            close,
            volume,
            amount,
        });
    }

    Ok(result)
}

/// 解析新浪可转债详情网页 HTML 表格
fn parse_sina_cb_profile_html(html_str: &str) -> Result<Vec<BondCbProfileItem>, String> {
    let document = scraper::Html::parse_document(html_str);
    let tr_selector =
        scraper::Selector::parse("tr").map_err(|_| "构建 CSS 选择器失败".to_string())?;
    let td_selector =
        scraper::Selector::parse("td, th").map_err(|_| "构建 CSS 选择器失败".to_string())?;

    let mut result = Vec::new();

    for tr in document.select(&tr_selector) {
        let cells: Vec<String> = tr
            .select(&td_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        if cells.len() >= 2 {
            let item = cells[0].clone();
            let value = cells[1].clone();
            if !item.is_empty() {
                result.push(BondCbProfileItem { item, value });
            }
        }
    }

    Ok(result)
}

/// 通用解析上交所 Excel 概要表格 (.xls)
fn parse_sse_excel_summary(
    bytes: &[u8],
    trade_date: &str,
) -> Result<Vec<BondSseSummaryItem>, String> {
    use calamine::{DataType, Reader, Xls};
    use std::io::Cursor;

    let cursor = Cursor::new(bytes);
    let mut excel: Xls<_> =
        Xls::new(cursor).map_err(|e| format!("解析上交所 Excel(.xls) 失败: {}", e))?;

    let sheet_names = excel.sheet_names().to_vec();
    if sheet_names.is_empty() {
        return Ok(Vec::new());
    }

    let range = excel
        .worksheet_range(&sheet_names[0])
        .map_err(|e| format!("读取工作表失败: {}", e))?;

    let mut rows = range.rows();
    // 跳过表头
    let _ = rows.next();

    let mut result = Vec::new();

    for row in rows {
        if row.len() >= 3 {
            let name = row[0].as_string().map(|s| s.trim().to_string());
            let day_val = row[1]
                .as_f64()
                .or_else(|| row[1].as_i64().map(|i| i as f64));
            let year_val = row[2]
                .as_f64()
                .or_else(|| row[2].as_i64().map(|i| i as f64));
            let par_val = if row.len() >= 4 {
                row[3]
                    .as_f64()
                    .or_else(|| row[3].as_i64().map(|i| i as f64))
            } else {
                None
            };

            if name.is_some() {
                result.push(BondSseSummaryItem {
                    name,
                    day_val,
                    year_val,
                    par_val,
                    date: Some(trade_date.to_string()),
                });
            }
        }
    }

    Ok(result)
}

/// 解析集思录转股价调整记录 HTML 表格
fn parse_jsl_adj_logs_html(html_str: &str) -> Result<Vec<BondCbAdjLogJslItem>, String> {
    let document = scraper::Html::parse_document(html_str);
    let tr_selector =
        scraper::Selector::parse("tr").map_err(|_| "构建 CSS 选择器失败".to_string())?;
    let td_selector =
        scraper::Selector::parse("td, th").map_err(|_| "构建 CSS 选择器失败".to_string())?;

    let mut result = Vec::new();

    for tr in document.select(&tr_selector) {
        let cells: Vec<String> = tr
            .select(&td_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .collect();

        if cells.len() >= 3 {
            let date = Some(cells[0].clone());
            let before_price = cells[1].parse::<f64>().ok();
            let after_price = cells[2].parse::<f64>().ok();
            let effective_date = if cells.len() >= 4 {
                Some(cells[3].clone())
            } else {
                None
            };
            let remark = if cells.len() >= 5 {
                Some(cells[4].clone())
            } else {
                None
            };

            if before_price.is_some() || after_price.is_some() {
                result.push(BondCbAdjLogJslItem {
                    date,
                    before_price,
                    after_price,
                    effective_date,
                    remark,
                });
            }
        }
    }

    Ok(result)
}

/// 解析 ChinaBond HTML 表格
fn parse_chinabond_yield_html(html_str: &str) -> Result<Vec<BondChinaYieldItem>, String> {
    let text_clean = html_str.replace("&nbsp;", "").replace("&nbsp", "");
    let document = scraper::Html::parse_document(&text_clean);
    let tr_selector =
        scraper::Selector::parse("tr").map_err(|_| "构建 CSS 选择器失败".to_string())?;
    let td_selector =
        scraper::Selector::parse("td, th").map_err(|_| "构建 CSS 选择器失败".to_string())?;

    let mut rows_data = Vec::new();

    for tr in document.select(&tr_selector) {
        let cells: Vec<String> = tr
            .select(&td_selector)
            .map(|c| c.text().collect::<Vec<_>>().join("").trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        if !cells.is_empty() {
            rows_data.push(cells);
        }
    }

    if rows_data.len() < 2 {
        return Ok(Vec::new());
    }

    let headers = rows_data[0].clone();
    let mut result = Vec::new();

    for row in rows_data.into_iter().skip(1) {
        let mut data = HashMap::new();
        for (idx, field) in row.iter().enumerate() {
            let col_name = headers.get(idx).map(|s| s.as_str()).unwrap_or("");
            if col_name.is_empty() {
                continue;
            }

            if let Ok(val) = field.parse::<f64>() {
                data.insert(col_name.to_string(), serde_json::Value::from(val));
            } else {
                data.insert(
                    col_name.to_string(),
                    serde_json::Value::from(field.as_str()),
                );
            }
        }
        if !data.is_empty() {
            result.push(BondChinaYieldItem { data });
        }
    }

    Ok(result)
}
