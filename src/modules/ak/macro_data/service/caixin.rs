use crate::modules::ak::macro_data::dto::MacroItem;
use serde_json::Value;
use std::collections::HashMap;

struct CaixinMacroSource {
    function: &'static str,
    endpoint: &'static str,
    request_key: &'static str,
    request_value: &'static str,
    value_name: &'static str,
    change_key: Option<&'static str>,
}

const SOURCES: &[CaixinMacroSource] = &[
    CaixinMacroSource {
        function: "macro_china_pmi_composite_cx",
        endpoint: "pmi",
        request_key: "type",
        request_value: "COM",
        value_name: "综合PMI",
        change_key: Some("change"),
    },
    CaixinMacroSource {
        function: "macro_china_pmi_manufacturing_cx",
        endpoint: "pmi",
        request_key: "type",
        request_value: "MAN",
        value_name: "制造业PMI",
        change_key: Some("change"),
    },
    CaixinMacroSource {
        function: "macro_china_pmi_services_cx",
        endpoint: "pmi",
        request_key: "type",
        request_value: "SER",
        value_name: "服务业PMI",
        change_key: Some("change"),
    },
    CaixinMacroSource {
        function: "macro_china_nei_cx",
        endpoint: "nei",
        request_key: "type",
        request_value: "NEI",
        value_name: "中国新经济指数",
        change_key: Some("changeData"),
    },
    CaixinMacroSource {
        function: "macro_china_li_cx",
        endpoint: "nei",
        request_key: "type",
        request_value: "LI",
        value_name: "劳动力投入指数",
        change_key: Some("changeData"),
    },
    CaixinMacroSource {
        function: "macro_china_ci_cx",
        endpoint: "nei",
        request_key: "type",
        request_value: "CI",
        value_name: "资本投入指数",
        change_key: Some("changeData"),
    },
    CaixinMacroSource {
        function: "macro_china_ti_cx",
        endpoint: "nei",
        request_key: "type",
        request_value: "TI",
        value_name: "科技投入指数",
        change_key: Some("changeData"),
    },
    CaixinMacroSource {
        function: "macro_china_neaw_cx",
        endpoint: "nei",
        request_key: "type",
        request_value: "NEAW",
        value_name: "新经济行业入职平均工资水平",
        change_key: Some("changeData"),
    },
    CaixinMacroSource {
        function: "macro_china_awpr_cx",
        endpoint: "nei",
        request_key: "type",
        request_value: "AWPR",
        value_name: "新经济入职工资溢价水平",
        change_key: Some("changeData"),
    },
    CaixinMacroSource {
        function: "macro_china_cci_cx",
        endpoint: "cci",
        request_key: "month",
        request_value: "",
        value_name: "大宗商品指数",
        change_key: None,
    },
    CaixinMacroSource {
        function: "macro_china_qli_cx",
        endpoint: "qli",
        request_key: "month",
        request_value: "",
        value_name: "高质量因子指数",
        change_key: None,
    },
    CaixinMacroSource {
        function: "macro_china_ai_cx",
        endpoint: "ai",
        request_key: "month",
        request_value: "",
        value_name: "AI策略指数",
        change_key: None,
    },
    CaixinMacroSource {
        function: "macro_china_bei_cx",
        endpoint: "ind",
        request_key: "month",
        request_value: "",
        value_name: "基石经济指数",
        change_key: None,
    },
    CaixinMacroSource {
        function: "macro_china_neei_cx",
        endpoint: "indTwo",
        request_key: "month",
        request_value: "",
        value_name: "新动能指数",
        change_key: None,
    },
];

pub fn is_supported_caixin_macro(function: &str) -> bool {
    SOURCES.iter().any(|source| source.function == function)
}

pub async fn fetch_caixin_macro(function: &str) -> Result<Vec<MacroItem>, String> {
    let source = SOURCES
        .iter()
        .find(|source| source.function == function)
        .ok_or_else(|| format!("不支持的财新宏观接口: {function}"))?;

    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|error| format!("构建财新 HTTP 客户端失败: {error}"))?
        .post(format!(
            "https://yun.ccxe.com.cn/dataindices/{}",
            source.endpoint
        ))
        .header("Referer", "https://yun.ccxe.com.cn/dataindices/indices")
        .form(&[(source.request_key, source.request_value)])
        .send()
        .await
        .map_err(|error| format!("请求财新指数接口失败: {error}"))?;

    if !response.status().is_success() {
        return Err(format!("财新指数接口状态码: {}", response.status()));
    }

    let value: Value = response
        .json()
        .await
        .map_err(|error| format!("解析财新指数接口 JSON 失败: {error}"))?;
    if value.get("code").and_then(Value::as_i64) != Some(0) {
        return Err(format!(
            "财新指数接口返回错误: {}",
            value
                .get("msg")
                .and_then(Value::as_str)
                .unwrap_or("缺失错误信息")
        ));
    }

    let data = value
        .get("data")
        .ok_or_else(|| "财新指数接口缺失 data 字段".to_string())?;
    let dates = data
        .get("month")
        .and_then(Value::as_array)
        .ok_or_else(|| "财新指数接口缺失 data.month 数组".to_string())?;
    let values = data
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| "财新指数接口缺失 data.data 数组".to_string())?;
    if dates.len() != values.len() {
        return Err("财新指数接口的日期和值数量不一致".to_string());
    }

    let changes = match source.change_key {
        Some(key) => {
            let changes = data
                .get(key)
                .and_then(Value::as_array)
                .ok_or_else(|| format!("财新指数接口缺失 data.{key} 数组"))?;
            if changes.len() != values.len() {
                return Err("财新指数接口的变化值数量不一致".to_string());
            }
            changes.clone()
        }
        None => calculate_percentage_changes(values),
    };

    dates
        .iter()
        .zip(values)
        .zip(changes)
        .map(|((date, value), change)| {
            let mut row = HashMap::new();
            row.insert("日期".to_string(), date.clone());
            row.insert(source.value_name.to_string(), value.clone());
            row.insert("变化值".to_string(), change);
            Ok(MacroItem { data: row })
        })
        .collect()
}

fn calculate_percentage_changes(values: &[Value]) -> Vec<Value> {
    let mut previous = None;
    values
        .iter()
        .map(|value| {
            let current = value
                .as_f64()
                .or_else(|| value.as_str().and_then(|value| value.parse::<f64>().ok()));
            let change = match (previous, current) {
                (Some(previous), Some(current)) if previous != 0.0 => {
                    serde_json::Number::from_f64((current - previous) / previous * 100.0)
                        .map(Value::Number)
                        .unwrap_or(Value::Null)
                }
                _ => Value::Null,
            };
            previous = current;
            change
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentage_change_uses_previous_value_and_keeps_first_null() {
        let changes =
            calculate_percentage_changes(&[Value::from(100), Value::from(110), Value::from(0)]);
        assert_eq!(changes[0], Value::Null);
        assert_eq!(changes[1], Value::from(10.0));
        assert_eq!(changes[2], Value::from(-100.0));
    }

    #[test]
    fn zero_previous_value_has_no_percentage_change() {
        let changes = calculate_percentage_changes(&[Value::from(0), Value::from(5)]);
        assert_eq!(changes, vec![Value::Null, Value::Null]);
    }
}
