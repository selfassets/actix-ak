//! 债券information数据服务

use super::*;

/// 21. 中国货币网 (ChinaMoney) - 债券信息查询参数 (主承销商、债券类型、评级等)
pub async fn get_bond_info_cm_query(query: BondQuery) -> Result<Vec<BondInfoCmQueryItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "评级等级".to_string());

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    if symbol == "主承销商" {
        let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-bond-md/EntyFullNameSearchCondition";
        let res = client
            .post(url)
            .send()
            .await
            .map_err(|e| format!("请求 ChinaMoney 承销商失败: {}", e))?;
        let json_val: serde_json::Value = res
            .json()
            .await
            .map_err(|e| format!("解析 JSON 失败: {}", e))?;

        let mut result = Vec::new();
        if let Some(arr) = json_val["data"]["enty"].as_array() {
            for row in arr {
                let code = row["code"]
                    .as_str()
                    .map(|s| s.to_string())
                    .or_else(|| row["code"].as_i64().map(|i| i.to_string()));
                let name = row["name"].as_str().map(|s| s.to_string());
                result.push(BondInfoCmQueryItem { code, name });
            }
        }
        Ok(result)
    } else {
        let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-bond-md/BondBaseInfoSearchCondition";
        let res = client
            .post(url)
            .send()
            .await
            .map_err(|e| format!("请求 ChinaMoney 参数失败: {}", e))?;
        let json_val: serde_json::Value = res
            .json()
            .await
            .map_err(|e| format!("解析 JSON 失败: {}", e))?;

        let key_field = match symbol.as_str() {
            "债券类型" => "bondType",
            "息票类型" => "couponType",
            "发行年份" => "issueYear",
            "评级等级" | _ => "bondRtngShrt",
        };

        let mut result = Vec::new();
        if let Some(arr) = json_val["data"][key_field].as_array() {
            for row in arr {
                let code = row["code"]
                    .as_str()
                    .map(|s| s.to_string())
                    .or_else(|| row["code"].as_i64().map(|i| i.to_string()));
                let name = row["name"].as_str().map(|s| s.to_string());
                result.push(BondInfoCmQueryItem { code, name });
            }
        }
        Ok(result)
    }
}

/// 22. 中国货币网 (ChinaMoney) - 债券信息列表查询
pub async fn get_bond_info_cm(query: BondQuery) -> Result<Vec<BondInfoCmItem>, String> {
    let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-bond-md/BondBaseInfoList";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let bond_code = query.symbol.unwrap_or_default();

    let res = client
        .post(url)
        .form(&[
            ("pageNo", "1"),
            ("pageSize", "100"),
            ("bondCode", bond_code.as_str()),
        ])
        .send()
        .await
        .map_err(|e| format!("请求 ChinaMoney 债券信息列表失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("ChinaMoney 接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let data_arr = json_val["data"]["resultList"]
        .as_array()
        .or_else(|| json_val["records"].as_array())
        .ok_or_else(|| "缺失 resultList 字段".to_string())?;

    let mut result = Vec::new();
    for row in data_arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondInfoCmItem { data });
    }

    Ok(result)
}

/// 23. 中国银行间市场交易商协会 (NAFMII) - 非金融企业债务融资工具注册信息
pub async fn get_bond_debt_nafmii(query: BondQuery) -> Result<Vec<BondDebtNafmiiItem>, String> {
    let url = "http://zhuce.nafmii.org.cn/fans/publicQuery/releFileProjDataGrid";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let page_str = query.symbol.unwrap_or_else(|| "1".to_string());

    let res = client
        .post(url)
        .form(&[
            ("regFileName", ""),
            ("itemType", ""),
            ("startTime", ""),
            ("endTime", ""),
            ("entityName", ""),
            ("leadManager", ""),
            ("regPrdtType", ""),
            ("page", page_str.as_str()),
            ("rows", "50"),
        ])
        .send()
        .await
        .map_err(|e| format!("请求 NAFMII 注册信息失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("NAFMII 接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 NAFMII JSON 失败: {}", e))?;
    let rows_arr = json_val["rows"]
        .as_array()
        .ok_or_else(|| "缺失 rows 列表".to_string())?;

    let mut result = Vec::new();
    for row in rows_arr {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondDebtNafmiiItem { data });
    }

    Ok(result)
}

/// 24. 中国外汇交易中心 (ChinaMoney) - 单只债券详情
pub async fn get_bond_info_detail_cm(query: BondQuery) -> Result<BondInfoDetailCmItem, String> {
    let bond_code = query.symbol.unwrap_or_else(|| "egfjh08154".to_string());
    let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-bond-md/BondDetailInfo";

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .header("origin", "https://www.chinamoney.com.cn")
        .header(
            "referer",
            format!(
                "https://www.chinamoney.com.cn/chinese/zqjc/?bondDefinedCode={}",
                bond_code
            ),
        )
        .form(&[("bondDefinedCode", bond_code.as_str())])
        .send()
        .await
        .map_err(|e| format!("请求 ChinaMoney 债券详情失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("ChinaMoney 详情接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let mut data = HashMap::new();

    if let Some(obj) = json_val["data"]["bondBaseInfo"].as_object() {
        for (k, v) in obj {
            if k != "creditRateEntyList" && k != "exerciseInfoList" {
                data.insert(k.clone(), v.clone());
            }
        }
    }

    Ok(BondInfoDetailCmItem { data })
}

/// 25. 巨潮资讯 - 债券发行数据 (国债/地方债/企业债/可转债)
pub async fn get_bond_issue_cninfo(query: BondQuery) -> Result<Vec<BondIssueCninfoItem>, String> {
    let start_date = query.start_date.unwrap_or_else(|| "20210910".to_string());
    let end_date = query.end_date.unwrap_or_else(|| "20211109".to_string());

    let start_fmt = if start_date.len() >= 8 {
        format!(
            "{}-{}-{}",
            &start_date[0..4],
            &start_date[4..6],
            &start_date[6..8]
        )
    } else {
        "2021-09-10".to_string()
    };
    let end_fmt = if end_date.len() >= 8 {
        format!(
            "{}-{}-{}",
            &end_date[0..4],
            &end_date[4..6],
            &end_date[6..8]
        )
    } else {
        "2021-11-09".to_string()
    };

    let url = "http://webapi.cninfo.com.cn/api/sysapi/p_sysapi1120";
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let res = client
        .post(url)
        .header("Referer", "http://webapi.cninfo.com.cn/")
        .query(&[("sdate", start_fmt.as_str()), ("edate", end_fmt.as_str())])
        .send()
        .await
        .map_err(|e| format!("请求巨潮资讯债券发行接口失败: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("巨潮资讯接口状态码: {}", res.status()));
    }

    let json_val: serde_json::Value = res
        .json()
        .await
        .map_err(|e| format!("解析 JSON 失败: {}", e))?;
    let records = json_val["records"]
        .as_array()
        .ok_or_else(|| "缺失 records 字段".to_string())?;

    let mut result = Vec::new();
    for row in records {
        let mut data = HashMap::new();
        if let Some(obj) = row.as_object() {
            for (k, v) in obj {
                data.insert(k.clone(), v.clone());
            }
        }
        result.push(BondIssueCninfoItem { data });
    }

    Ok(result)
}
