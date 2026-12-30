use crate::modules::ak::macro_data::dto::MacroItem;
use std::collections::HashMap;

struct ThsMacroSource {
    function: &'static str,
    url: &'static str,
    columns: &'static [&'static str],
}

const SOURCES: &[ThsMacroSource] = &[
    ThsMacroSource {
        function: "macro_china_stock_financing_ths",
        url: "https://data.10jqka.com.cn/macro/finance/",
        columns: &[
            "月份",
            "募集资金",
            "首发募集资金",
            "增发募集资金",
            "配股募集资金",
        ],
    },
    ThsMacroSource {
        function: "macro_china_rmb_loan_ths",
        url: "https://data.10jqka.com.cn/macro/loan/",
        columns: &[
            "月份",
            "新增人民币贷款-总额",
            "新增人民币贷款-同比",
            "新增人民币贷款-环比",
            "累计人民币贷款-总额",
            "累计人民币贷款-同比",
        ],
    },
    ThsMacroSource {
        function: "macro_china_rmb_deposit_ths",
        url: "https://data.10jqka.com.cn/macro/rmb/",
        columns: &[
            "月份",
            "新增存款-数量",
            "新增存款-同比",
            "新增存款-环比",
            "新增企业存款-数量",
            "新增企业存款-同比",
            "新增企业存款-环比",
            "新增储蓄存款-数量",
            "新增储蓄存款-同比",
            "新增储蓄存款-环比",
            "新增其他存款-数量",
            "新增其他存款-同比",
            "新增其他存款-环比",
        ],
    },
];

pub fn is_supported_ths_macro(function: &str) -> bool {
    SOURCES.iter().any(|source| source.function == function)
}

pub async fn fetch_ths_macro(function: &str) -> Result<Vec<MacroItem>, String> {
    let source = SOURCES
        .iter()
        .find(|source| source.function == function)
        .ok_or_else(|| format!("不支持的同花顺宏观接口: {function}"))?;
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|error| format!("构建同花顺 HTTP 客户端失败: {error}"))?
        .get(source.url)
        .send()
        .await
        .map_err(|error| format!("请求同花顺宏观接口失败: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("同花顺宏观接口状态码: {}", response.status()));
    }
    let html = response
        .text()
        .await
        .map_err(|error| format!("读取同花顺宏观响应失败: {error}"))?;

    let document = scraper::Html::parse_document(&html);
    let table_selector = scraper::Selector::parse("table")
        .map_err(|error| format!("解析表格选择器失败: {error}"))?;
    let row_selector = scraper::Selector::parse("table tr")
        .map_err(|error| format!("解析表格选择器失败: {error}"))?;
    let cell_selector = scraper::Selector::parse("th, td")
        .map_err(|error| format!("解析单元格选择器失败: {error}"))?;
    let table = document
        .select(&table_selector)
        .next()
        .ok_or_else(|| "同花顺宏观页面中未找到数据表格".to_string())?;
    let mut result = Vec::new();
    for row in table.select(&row_selector) {
        let values = row
            .select(&cell_selector)
            .map(|cell| cell.text().collect::<String>().trim().to_string())
            .collect::<Vec<_>>();
        if values.is_empty() || values.iter().all(String::is_empty) {
            continue;
        }
        if values.len() != source.columns.len() {
            continue;
        }
        if values
            .first()
            .is_some_and(|value| value == source.columns[0])
        {
            continue;
        }
        let mut data = HashMap::new();
        for (index, (column, value)) in source.columns.iter().zip(values).enumerate() {
            let value = if index == 0 {
                serde_json::Value::String(value)
            } else {
                parse_number(&value)
                    .map(serde_json::Value::from)
                    .unwrap_or(serde_json::Value::Null)
            };
            data.insert((*column).to_string(), value);
        }
        result.push(MacroItem { data });
    }
    if result.is_empty() {
        return Err("同花顺宏观页面中未找到符合预期字段数的数据行".to_string());
    }
    result.sort_by(|left, right| {
        left.data
            .get("月份")
            .and_then(serde_json::Value::as_str)
            .cmp(&right.data.get("月份").and_then(serde_json::Value::as_str))
    });
    Ok(result)
}

fn parse_number(value: &str) -> Option<f64> {
    let value = value.replace(',', "");
    let value = value.trim();
    if value.is_empty() || matches!(value, "--" | "-" | "—" | "N/A") {
        None
    } else {
        value.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numeric_cells_with_separators_and_missing_markers() {
        assert_eq!(parse_number("1,234.5"), Some(1234.5));
        assert_eq!(parse_number("--"), None);
        assert_eq!(parse_number(""), None);
    }
}
