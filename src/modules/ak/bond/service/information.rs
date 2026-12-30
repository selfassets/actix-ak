//! 债券information数据服务

use super::*;
use serde_json::Value;

/// 21. 中国货币网 (ChinaMoney) - 债券信息查询参数 (主承销商、债券类型、评级等)
pub async fn get_bond_info_cm_query(query: BondQuery) -> Result<Vec<BondInfoCmQueryItem>, String> {
    let symbol = query.symbol.unwrap_or_else(|| "债券类型".to_string());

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
        if !res.status().is_success() {
            return Err(format!("ChinaMoney 承销商参数接口状态码: {}", res.status()));
        }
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
        if !res.status().is_success() {
            return Err(format!("ChinaMoney 参数接口状态码: {}", res.status()));
        }
        let json_val: serde_json::Value = res
            .json()
            .await
            .map_err(|e| format!("解析 JSON 失败: {}", e))?;

        let key_field = match symbol.as_str() {
            "债券类型" => "bondType",
            "息票类型" => "couponType",
            "发行年份" => "issueYear",
            "评级等级" => "bondRtngShrt",
            _ => return Err(format!("不支持的债券查询参数类型: {}", symbol)),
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
pub async fn get_bond_info_cm(query: BondInfoCmQuery) -> Result<Vec<BondInfoCmItem>, String> {
    let bond_type = query.bond_type.unwrap_or_default();
    let coupon_type = query.coupon_type.unwrap_or_default();
    let underwriter = query.underwriter.unwrap_or_default();
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|e| format!("构建 HTTP 客户端失败: {}", e))?;

    let bond_type_code = lookup_bond_info_code("债券类型", &bond_type).await?;
    let coupon_type_code = lookup_bond_info_code("息票类型", &coupon_type).await?;
    let underwriter_code = lookup_bond_info_code("主承销商", &underwriter).await?;

    let mut params = vec![
        ("pageNo".to_string(), "1".to_string()),
        ("pageSize".to_string(), "15".to_string()),
        (
            "bondName".to_string(),
            query.bond_name.clone().unwrap_or_default(),
        ),
        (
            "bondCode".to_string(),
            query.bond_code.clone().unwrap_or_default(),
        ),
        (
            "issueEnty".to_string(),
            query.bond_issue.unwrap_or_default(),
        ),
        ("bondType".to_string(), bond_type_code.clone()),
        ("bondSpclPrjctVrty".to_string(), String::new()),
        ("couponType".to_string(), coupon_type_code),
        (
            "issueYear".to_string(),
            query.issue_year.unwrap_or_default(),
        ),
        ("entyDefinedCode".to_string(), underwriter_code),
        ("rtngShrt".to_string(), query.grade.unwrap_or_default()),
    ];

    if bond_type_code.is_empty() {
        if query.bond_name.as_deref().unwrap_or_default().is_empty()
            && query.bond_code.as_deref().unwrap_or_default().is_empty()
        {
            return Err(
                "中国货币网要求指定 bond_type，或提供 bond_name/bond_code 查询单只债券".to_string(),
            );
        }

        let types = get_bond_info_cm_query(BondQuery {
            symbol: Some("债券类型".to_string()),
            ..BondQuery::default()
        })
        .await?;
        for item in types {
            if let Some(code) = item.code {
                params
                    .iter_mut()
                    .find(|(key, _)| key == "bondType")
                    .unwrap()
                    .1 = code;
                let rows = fetch_bond_info_cm_page(&client, &params).await?;
                if !rows.is_empty() {
                    return Ok(rows);
                }
            }
        }
        return Ok(Vec::new());
    }

    fetch_bond_info_cm_page(&client, &params).await
}

async fn lookup_bond_info_code(category: &str, name: &str) -> Result<String, String> {
    if name.is_empty() {
        return Ok(String::new());
    }
    let rows = get_bond_info_cm_query(BondQuery {
        symbol: Some(category.to_string()),
        ..BondQuery::default()
    })
    .await?;
    rows.into_iter()
        .find(|row| row.name.as_deref() == Some(name))
        .and_then(|row| row.code)
        .ok_or_else(|| format!("ChinaMoney 未找到 {category}：{name}"))
}

async fn fetch_bond_info_cm_page(
    client: &reqwest::Client,
    params: &[(String, String)],
) -> Result<Vec<BondInfoCmItem>, String> {
    let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-bond-md/BondMarketInfoList2";
    let mut result = Vec::new();
    let mut page = 1;
    let mut total_page = 1;

    while page <= total_page {
        let mut page_params = params.to_vec();
        if let Some((_, value)) = page_params.iter_mut().find(|(key, _)| key == "pageNo") {
            *value = page.to_string();
        }
        let response = client
            .post(url)
            .form(&page_params)
            .send()
            .await
            .map_err(|e| format!("请求 ChinaMoney 债券信息列表失败: {}", e))?;
        if !response.status().is_success() {
            return Err(format!("ChinaMoney 接口状态码: {}", response.status()));
        }
        let json: Value = response
            .json()
            .await
            .map_err(|e| format!("解析 ChinaMoney 债券信息 JSON 失败: {}", e))?;
        let data = &json["data"];
        if let Some(message) = data["errorMsg"].as_str().filter(|msg| !msg.is_empty()) {
            return Err(format!("中国货币网返回错误：{message}"));
        }
        if let Some(pages) = data["pageTotal"].as_u64() {
            total_page = pages as usize;
        }
        let Some(rows) = data["resultList"].as_array() else {
            return Err("ChinaMoney 响应缺少 data.resultList".to_string());
        };
        for row in rows {
            let Some(object) = row.as_object() else {
                continue;
            };
            let mut data = HashMap::new();
            for (source, target) in [
                ("bondDefinedCode", "查询代码"),
                ("bondName", "债券简称"),
                ("bondCode", "债券代码"),
                ("issueStartDate", "发行日期"),
                ("bondType", "债券类型"),
                ("entyFullName", "发行人/受托机构"),
                ("debtRtng", "最新债项评级"),
            ] {
                if let Some(value) = object.get(source) {
                    data.insert(target.to_string(), value.clone());
                }
            }
            result.push(BondInfoCmItem { data });
        }
        if rows.is_empty() {
            break;
        }
        page += 1;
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
    let bond_name = query.symbol.unwrap_or_else(|| "24国开10".to_string());
    let url = "https://www.chinamoney.com.cn/ags/ms/cm-u-bond-md/BondDetailInfo";

    let bonds = get_bond_info_cm(BondInfoCmQuery {
        bond_name: Some(bond_name.clone()),
        ..BondInfoCmQuery::default()
    })
    .await?;
    let bond_code = bonds
        .first()
        .and_then(|item| item.data.get("查询代码"))
        .and_then(Value::as_str)
        .ok_or_else(|| format!("ChinaMoney 未找到债券：{bond_name}"))?;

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
        .form(&[("bondDefinedCode", bond_code)])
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
