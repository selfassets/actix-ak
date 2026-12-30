//! 债券convertibles数据服务

use super::*;

/// 1. 沪深可转债实时行情（新浪数据源）
pub async fn get_bond_zh_cov_spot() -> Result<Vec<BondZhCovSpotItem>, String> {
    let url = "http://vip.stock.finance.sina.com.cn/quotes_service/api/json_srv.php/Market_Center.getHQNodeData?page=1&num=500&sort=symbol&asc=1&node=hsb_z&symbol=";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求新浪可转债行情失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("请求可转债行情失败，HTTP 状态码: {}", res.status()));
    }

    let text = res
        .text()
        .await
        .map_err(|e| format!("读取响应数据失败: {}", e))?;
    parse_sina_cov_spot_json(&text)
}

/// 7. 集思录可转债等权指数历史
pub async fn get_bond_cb_index_jsl() -> Result<Vec<BondJslItem>, String> {
    let url = "https://www.jisilu.cn/webapi/cb/index_history/";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求集思录指数失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("集思录接口响应状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let data_arr = json_val["data"]
        .as_array()
        .ok_or_else(|| "响应结果中缺失 data 列表".to_string())?;

    let mut result = Vec::new();
    for row in data_arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondJslItem { data });
    }

    Ok(result)
}

/// 8. 集思录可转债-强赎信息列表
pub async fn get_bond_cb_redeem_jsl() -> Result<Vec<BondJslItem>, String> {
    let url = "https://www.jisilu.cn/data/cbnew/redeem_list/";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .header("Referer", "https://www.jisilu.cn/data/cbnew/")
        .header("X-Requested-With", "XMLHttpRequest")
        .form(&[("rp", "50")])
        .send()
        .await
        .map_err(|e| format!("请求集思录强赎数据失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("集思录强赎接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析强赎 JSON 失败: {}", e))?;
    let rows_arr = json_val["rows"]
        .as_array()
        .ok_or_else(|| "缺失 rows 列表".to_string())?;

    let mut result = Vec::new();
    for row in rows_arr {
        let mut data = HashMap::new();
        if let Some(cell) = row["cell"].as_object() {
            for (k, v) in cell {
                data.insert(k.clone(), v.clone());
            }
        } else if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondJslItem { data });
    }

    Ok(result)
}

/// 9. 新浪财经-可转债-详情资料
pub async fn get_bond_cb_profile_sina(query: BondQuery) -> Result<Vec<BondCbProfileItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "sz128039".to_string());
    let url = format!(
        "https://money.finance.sina.com.cn/bond/info/{}.html",
        symbol
    );

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求新浪可转债详情失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("新浪可转债详情响应状态码: {}", res.status()));
    }

    let html_bytes = res
        .bytes()
        .await
        .map_err(|e| format!("读取响应数据失败: {}", e))?;
    let (text, _, _) = encoding_rs::GBK.decode(&html_bytes);

    parse_sina_cb_profile_html(&text)
}

/// 10. 东方财富网-可转债比价表
pub async fn get_bond_cov_comparison() -> Result<Vec<BondCovComparisonItem>, String> {
    let url = "https://16.push2.eastmoney.com/api/qt/clist/get";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .query(&[
            ("pn", "1"),
            ("pz", "100"),
            ("po", "1"),
            ("np", "1"),
            ("ut", "bd1d9ddb04089700cf9c27f6f7426281"),
            ("fltt", "2"),
            ("invt", "2"),
            ("fid", "f243"),
            ("fs", "b:MK0354"),
            (
                "fields",
                "f1,f152,f2,f3,f12,f13,f14,f227,f228,f229,f230,f231,f232,f233,f234,f235,f236,f237,f238,f239,f240,f241,f242,f26,f243",
            ),
        ])
        .send()
        .await
        .map_err(|e| format!("请求可转债比价表失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("东方财富接口响应状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let diff_arr = json_val["data"]["diff"]
        .as_array()
        .ok_or_else(|| "缺失 data.diff 列表".to_string())?;

    let mut result = Vec::new();
    for row in diff_arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondCovComparisonItem { data });
    }

    Ok(result)
}

/// 16. 同花顺-数据中心-可转债信息
pub async fn get_bond_zh_cov_info_ths() -> Result<Vec<BondCovInfoThsItem>, String> {
    let url = "https://data.10jqka.com.cn/ipo/kzz/";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求同花顺可转债失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("同花顺接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析同花顺 JSON 失败: {}", e))?;
    let list_arr = json_val["list"]
        .as_array()
        .ok_or_else(|| "响应结果缺失 list 列表".to_string())?;

    let mut result = Vec::new();
    for row in list_arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondCovInfoThsItem { data });
    }

    Ok(result)
}

/// 17. 新浪财经-可转债-债券概况
pub async fn get_bond_cb_summary_sina(query: BondQuery) -> Result<Vec<BondCbProfileItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "sh155255".to_string());
    let url = format!(
        "https://money.finance.sina.com.cn/bond/quotes/{}.html",
        symbol
    );

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("请求新浪可转债概况失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("新浪可转债概况状态码: {}", res.status()));
    }

    let html_bytes = res
        .bytes()
        .await
        .map_err(|e| format!("读取响应数据失败: {}", e))?;
    let (text, _, _) = encoding_rs::GBK.decode(&html_bytes);

    parse_sina_cb_profile_html(&text)
}

/// 30. 集思录-可转债转股价调整记录
pub async fn get_bond_cb_adj_logs_jsl(
    query: BondQuery,
) -> Result<Vec<BondCbAdjLogJslItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "128013".to_string());
    let url = format!(
        "https://www.jisilu.cn/data/cbnew/adj_logs/?bond_id={}",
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
        .map_err(|e| format!("请求集思录转股价调整日志失败: {}", e))?;
    if !res.status().is_success() {
        return Err(format!("集思录接口状态码: {}", res.status()));
    }

    let text = res
        .text()
        .await
        .map_err(|e| format!("读取文本失败: {}", e))?;
    if !text.contains("</table>") {
        return Ok(Vec::new());
    }

    parse_jsl_adj_logs_html(&text)
}

/// 31. 中国债券信息网-中债指数可选项列表
pub async fn get_bond_available_index_cbond() -> Result<Vec<BondAvailableIndexItem>, String> {
    let index_names = vec![
        "新综合指数",
        "中债-国债指数",
        "金融债指数",
        "企业债指数",
        "央行票据指数",
        "短融指数",
        "中期票据指数",
        "综合指数",
        "高信用等级债券指数",
        "中高信用等级债券指数",
    ];

    let mut result = Vec::new();
    for (idx, name) in index_names.into_iter().enumerate() {
        result.push(BondAvailableIndexItem {
            index: idx + 1,
            name: name.to_string(),
        });
    }

    Ok(result)
}

/// 26. 东方财富网-可转债价值分析 (溢价率分析)
pub async fn get_bond_zh_cov_value_analysis(
    query: BondQuery,
) -> Result<Vec<BondZhCovValueAnalysisItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "113527".to_string());
    let url = "https://datacenter-web.eastmoney.com/api/data/get";

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let filter_param = format!("(zcode=\"{}\")", symbol);

    let res = client
        .get(url)
        .query(&[
            ("sty", "ALL"),
            ("token", "894050c76af8597a853f5b408b759f5d"),
            ("st", "date"),
            ("sr", "1"),
            ("source", "WEB"),
            ("type", "RPTA_WEB_KZZ_LS"),
            ("filter", filter_param.as_str()),
            ("p", "1"),
            ("ps", "8000"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求可转债价值分析失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("东方财富可转债分析接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let data_arr = json_val["result"]["data"]
        .as_array()
        .ok_or_else(|| "缺失 result.data 列表".to_string())?;

    let mut result = Vec::new();
    for row in data_arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondZhCovValueAnalysisItem { data });
    }

    Ok(result)
}
