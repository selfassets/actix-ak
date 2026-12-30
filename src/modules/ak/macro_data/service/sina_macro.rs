use crate::modules::ak::macro_data::dto::MacroItem;
use serde_json::Value;
use std::collections::HashMap;

struct SinaMacroSource {
    function: &'static str,
    category: &'static str,
    event: &'static str,
    page_size: usize,
    non_cumulative_only: bool,
}

const SOURCES: &[SinaMacroSource] = &[
    SinaMacroSource {
        function: "macro_china_society_electricity",
        category: "industry",
        event: "6",
        page_size: 1000,
        non_cumulative_only: false,
    },
    SinaMacroSource {
        function: "macro_china_society_traffic_volume",
        category: "industry",
        event: "10",
        page_size: 31,
        non_cumulative_only: true,
    },
    SinaMacroSource {
        function: "macro_china_postal_telecommunicational",
        category: "industry",
        event: "11",
        page_size: 31,
        non_cumulative_only: true,
    },
    SinaMacroSource {
        function: "macro_china_international_tourism_fx",
        category: "industry",
        event: "15",
        page_size: 1000,
        non_cumulative_only: false,
    },
    SinaMacroSource {
        function: "macro_china_passenger_load_factor",
        category: "industry",
        event: "20",
        page_size: 1000,
        non_cumulative_only: false,
    },
    SinaMacroSource {
        function: "macro_china_central_bank_balance",
        category: "fininfo",
        event: "8",
        page_size: 1000,
        non_cumulative_only: false,
    },
    SinaMacroSource {
        function: "macro_china_insurance",
        category: "fininfo",
        event: "19",
        page_size: 1000,
        non_cumulative_only: false,
    },
    SinaMacroSource {
        function: "macro_china_money_supply_sina",
        category: "fininfo",
        event: "1",
        page_size: 1000,
        non_cumulative_only: false,
    },
    SinaMacroSource {
        function: "macro_china_fx_gold_sina",
        category: "fininfo",
        event: "5",
        page_size: 1000,
        non_cumulative_only: false,
    },
    SinaMacroSource {
        function: "macro_china_retail_price_index",
        category: "price",
        event: "12",
        page_size: 1000,
        non_cumulative_only: false,
    },
];

pub fn is_supported_sina_macro(function: &str) -> bool {
    SOURCES.iter().any(|source| source.function == function)
}

pub async fn fetch_sina_macro(function: &str) -> Result<Vec<MacroItem>, String> {
    let source = SOURCES
        .iter()
        .find(|source| source.function == function)
        .ok_or_else(|| format!("不支持的新浪宏观接口: {function}"))?;

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|error| format!("构建新浪宏观 HTTP 客户端失败: {error}"))?;
    let url = "https://quotes.sina.cn/mac/api/jsonp_v3.php/SINAREMOTECALLCALLBACK1601651495761/MacPage_Service.get_pagedata";
    let mut result = Vec::new();
    let mut offset = 0usize;

    loop {
        let response = client
            .get(url)
            .query(&[
                ("cate", source.category),
                ("event", source.event),
                ("from", &offset.to_string()),
                ("num", &source.page_size.to_string()),
                ("condition", ""),
            ])
            .send()
            .await
            .map_err(|error| format!("请求新浪宏观接口失败: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("新浪宏观接口状态码: {}", response.status()));
        }

        let body = response
            .text()
            .await
            .map_err(|error| format!("读取新浪宏观响应失败: {error}"))?;
        let json = parse_jsonp(&body)?;
        let page_total = json
            .get("count")
            .and_then(parse_usize)
            .ok_or_else(|| "新浪宏观接口缺失有效 count".to_string())?;

        let names = if function == "macro_china_society_electricity" {
            [
                "统计时间",
                "全社会用电量",
                "全社会用电量同比",
                "各行业用电量合计",
                "各行业用电量合计同比",
                "第一产业用电量",
                "第一产业用电量同比",
                "第二产业用电量",
                "第二产业用电量同比",
                "第三产业用电量",
                "第三产业用电量同比",
                "城乡居民生活用电量合计",
                "城乡居民生活用电量合计同比",
                "城镇居民用电量",
                "城镇居民用电量同比",
                "乡村居民用电量",
                "乡村居民用电量同比",
            ]
            .iter()
            .map(|name| (*name).to_string())
            .collect()
        } else {
            let config_columns = json
                .get("config")
                .and_then(|config| config.get("all"))
                .and_then(Value::as_array)
                .ok_or_else(|| "新浪宏观接口缺失 config.all 数组".to_string())?;
            config_columns
                .iter()
                .map(|column| {
                    column
                        .as_array()
                        .and_then(|parts| parts.get(1))
                        .and_then(Value::as_str)
                        .map(str::to_string)
                        .ok_or_else(|| "新浪宏观接口字段定义格式错误".to_string())
                })
                .collect::<Result<Vec<_>, _>>()?
        };

        let rows = json
            .get("data")
            .and_then(|data| {
                if source.non_cumulative_only {
                    data.get("非累计")
                } else {
                    Some(data)
                }
            })
            .and_then(Value::as_array)
            .ok_or_else(|| "新浪宏观接口缺失 data 数组".to_string())?;
        for row in rows {
            let values = row
                .as_array()
                .ok_or_else(|| "新浪宏观接口返回了非数组数据行".to_string())?;
            if values.len() != names.len() {
                return Err("新浪宏观接口数据行与字段定义长度不一致".to_string());
            }
            let mut data = HashMap::new();
            for (name, value) in names.iter().zip(values) {
                data.insert(name.clone(), value.clone());
            }
            result.push(MacroItem { data });
        }

        if offset + source.page_size >= page_total || page_total == 0 {
            break;
        }
        offset += source.page_size;
    }

    if matches!(
        function,
        "macro_china_society_electricity"
            | "macro_china_fx_gold_sina"
            | "macro_china_retail_price_index"
    ) {
        let date_column = match function {
            "macro_china_society_electricity" => "统计时间",
            "macro_china_fx_gold_sina" => "统计时间",
            _ => "统计月份",
        };
        result.sort_by(|left, right| {
            left.data
                .get(date_column)
                .and_then(Value::as_str)
                .cmp(&right.data.get(date_column).and_then(Value::as_str))
        });
    }

    Ok(result)
}

fn parse_jsonp(body: &str) -> Result<Value, String> {
    let start = body
        .find('{')
        .ok_or_else(|| "新浪宏观响应中缺失 JSON 对象".to_string())?;
    let end = body
        .rfind('}')
        .filter(|end| *end >= start)
        .ok_or_else(|| "新浪宏观响应 JSON 对象不完整".to_string())?;
    serde_json::from_str(&body[start..=end])
        .map_err(|error| format!("解析新浪宏观 JSONP 失败: {error}"))
}

fn parse_usize(value: &Value) -> Option<usize> {
    value
        .as_u64()
        .and_then(|count| usize::try_from(count).ok())
        .or_else(|| value.as_str().and_then(|count| count.parse().ok()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_jsonp_wrapped_payload() {
        let parsed = parse_jsonp("callback({\"count\":\"1\",\"data\":[]});").unwrap();
        assert_eq!(parsed["count"], "1");
    }

    #[test]
    fn rejects_invalid_jsonp() {
        assert!(parse_jsonp("not json").is_err());
    }
}
