use crate::modules::ak::macro_data::dto::MacroItem;
use chrono::{TimeZone, Utc};
use serde_json::Value;
use std::collections::HashMap;

const BASE_URL: &str = "https://gs.amac.org.cn/amac-infodisc/api";
const PAGE_LIMIT: u64 = 10_000;

#[derive(Clone, Copy)]
struct Field {
    source: &'static str,
    output: &'static str,
    date: bool,
    yes_no: bool,
    number: bool,
}

const fn field(source: &'static str, output: &'static str) -> Field {
    Field {
        source,
        output,
        date: false,
        yes_no: false,
        number: false,
    }
}

const fn date_field(source: &'static str, output: &'static str) -> Field {
    Field {
        source,
        output,
        date: true,
        yes_no: false,
        number: false,
    }
}

const fn bool_field(source: &'static str, output: &'static str) -> Field {
    Field {
        source,
        output,
        date: false,
        yes_no: true,
        number: false,
    }
}

const fn number_field(source: &'static str, output: &'static str) -> Field {
    Field {
        source,
        output,
        date: false,
        yes_no: false,
        number: true,
    }
}

fn numeric_value(value: Value) -> Value {
    match value {
        Value::String(text) => {
            let text = text.trim();
            if let Ok(number) = text.parse::<i64>() {
                Value::from(number)
            } else if let Ok(number) = text.parse::<f64>() {
                serde_json::Number::from_f64(number)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            } else {
                Value::String(text.to_string())
            }
        }
        other => other,
    }
}

fn parse_rows(rows: &[Value], fields: &[Field]) -> Vec<MacroItem> {
    rows.iter()
        .map(|row| {
            let mut data = HashMap::new();
            for field in fields {
                let value = row.get(field.source).cloned().unwrap_or(Value::Null);
                let value = if field.date {
                    timestamp_date(&value)
                } else if field.yes_no {
                    match value {
                        Value::Bool(true) => Value::String("是".to_string()),
                        Value::Bool(false) => Value::String("否".to_string()),
                        other => other,
                    }
                } else if field.number {
                    numeric_value(value)
                } else {
                    value
                };
                data.insert(field.output.to_string(), value);
            }
            MacroItem { data }
        })
        .collect()
}

fn timestamp_date(value: &Value) -> Value {
    if value.is_null() {
        return Value::Null;
    }
    let millis = value
        .as_i64()
        .or_else(|| value.as_f64().map(|number| number as i64))
        .or_else(|| value.as_str().and_then(|text| text.parse::<i64>().ok()));
    match millis.and_then(|millis| Utc.timestamp_millis_opt(millis).single()) {
        Some(date) => Value::String(date.format("%Y-%m-%d").to_string()),
        None => value.clone(),
    }
}

fn response_rows(value: &Value) -> Result<&[Value], String> {
    value["content"]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| "AMAC 响应缺少 content 数组".to_string())
}

fn total_pages(value: &Value) -> Result<u64, String> {
    let pages = value["totalPages"]
        .as_u64()
        .or_else(|| value["totalPages"].as_str().and_then(|n| n.parse().ok()))
        .ok_or_else(|| "AMAC 响应缺少有效的 totalPages".to_string())?;
    if pages > PAGE_LIMIT {
        return Err(format!("AMAC 返回页数过大: {pages}"));
    }
    Ok(pages)
}

async fn post_page(
    client: &reqwest::Client,
    endpoint: &str,
    page: u64,
    size: u64,
    body: &Value,
) -> Result<Value, String> {
    let url = format!("{BASE_URL}/{endpoint}");
    let page = page.to_string();
    let size = size.to_string();
    let response = client
        .post(&url)
        .query(&[
            ("rand", "0.7665138514630696"),
            ("page", page.as_str()),
            ("size", size.as_str()),
        ])
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.0.0 Safari/537.36",
        )
        .json(body)
        .send()
        .await
        .map_err(|error| format!("AMAC 请求失败 ({endpoint}, page {page}): {error}"))?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!("AMAC 接口报错 ({endpoint}, page {page}): {status}"));
    }
    response
        .json()
        .await
        .map_err(|error| format!("AMAC JSON 解析失败 ({endpoint}, page {page}): {error}"))
}

async fn fetch_pages(
    endpoint: &str,
    size: u64,
    body: Value,
    start_page: u64,
    end_page: Option<u64>,
) -> Result<Vec<Value>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|error| format!("构建 HTTP 客户端失败: {error}"))?;

    let first = post_page(&client, endpoint, 0, size, &body).await?;
    let pages = total_pages(&first)?;
    let last_page = end_page.unwrap_or(pages).min(pages);
    if start_page >= last_page || pages == 0 {
        return Ok(Vec::new());
    }

    let mut rows = Vec::new();
    for page in start_page..last_page {
        let response = if page == 0 {
            first.clone()
        } else {
            post_page(&client, endpoint, page, size, &body).await?
        };
        rows.extend_from_slice(response_rows(&response)?);
    }
    Ok(rows)
}

fn amac_field_map(symbol: &str) -> Option<&'static str> {
    Some(match symbol {
        "保险公司子公司" => "bxgszgs",
        "期货公司资管子公司" => "qhgszgzgs",
        "公募基金管理公司资管子公司" => "gmjjglgszgzgs",
        "商业银行" => "syyh",
        "交易所" => "jys",
        "证券公司私募基金子公司" => "zqgssmjjzgs",
        "地方自律组织" => "dfzlzz",
        "证券公司" => "zqgs",
        "评价机构" => "pjjg",
        "独立第三方销售机构" => "dldsfxsjg",
        "证券投资咨询机构" => "zqtzzxjg",
        "外资私募证券基金管理人" => "wzsmzqjjglr",
        "境外机构" => "jwjg",
        "证券公司子公司" => "zqgszgs",
        "公募基金管理公司" => "gmjjglgs",
        "媒体机构" => "mtjg",
        "支付结算" => "zfjs",
        "证券公司资管子公司" => "zqgszgzgs",
        "会计师事务所" => "kjssws",
        "独立服务机构" => "dlfwjg",
        "律师事务所" => "lssws",
        "期货公司" => "qhgs",
        "保险公司" => "bxgs",
        "其他" => "qt",
        "外包服务机构" => "wbfwjg",
        "私募基金管理人" => "smjjglr",
        _ => return None,
    })
}

/// 基金从业人员资格注册信息-机构汇总
pub async fn fund_person_fund_org_list_amac(
    symbol: Option<&str>,
) -> Result<Vec<MacroItem>, String> {
    let symbol = symbol.unwrap_or("公募基金管理公司");
    let org_type =
        amac_field_map(symbol).ok_or_else(|| format!("不支持的 AMAC 机构类型: {symbol}"))?;
    let body = serde_json::json!({"orgType": org_type, "page": "1"});
    let rows = fetch_pages("pof/personOrg", 20, body, 0, None).await?;
    let fields = [
        field("orgName", "机构名称"),
        field("orgType", "机构类型"),
        number_field("workerTotalNum", "员工人数"),
        number_field("operNum", "基金从业资格"),
        number_field("salesmanNum", "基金销售业务资格"),
        number_field("fundManagerNum", "基金经理"),
        number_field("investmentManagerNum", "投资经理"),
    ];
    let mut result = parse_rows(&rows, &fields);
    for (index, item) in result.iter_mut().enumerate() {
        item.data.insert("序号".to_string(), Value::from(index + 1));
    }
    Ok(result)
}

/// 债券投资交易相关人员公示
pub async fn fund_person_bond_org_list_amac() -> Result<Vec<MacroItem>, String> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|error| format!("构建 HTTP 客户端失败: {error}"))?;
    let response = client
        .get("https://human.amac.org.cn/web/api/publicityAddress")
        .query(&[
            ("rand", "0.6288001872566391"),
            ("pageNum", "1"),
            ("pageSize", "5000"),
        ])
        .send()
        .await
        .map_err(|error| format!("请求 AMAC 债券人员公示失败: {error}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("AMAC 债券人员接口报错: {status}"));
    }
    let value: Value = response
        .json()
        .await
        .map_err(|error| format!("AMAC 债券人员 JSON 解析失败: {error}"))?;
    let rows = value["list"]
        .as_array()
        .ok_or_else(|| "AMAC 债券人员响应缺少 list 数组".to_string())?;
    let fields = [
        field("orgClass", "机构类型"),
        field("orgName", "机构名称"),
        field("publicityAddress", "公示网址"),
    ];
    let mut result = parse_rows(rows, &fields);
    for (index, item) in result.iter_mut().enumerate() {
        item.data.insert("序号".to_string(), Value::from(index + 1));
    }
    Ok(result)
}

/// 私募基金管理人分类公示
pub async fn fund_manager_classify_info_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("pof/manager", 100, serde_json::json!({}), 0, None).await?;
    let fields = [
        field("managerName", "私募基金管理人名称"),
        field(
            "artificialPersonName",
            "法定代表人/执行事务合伙人(委派代表)姓名",
        ),
        field("primaryInvestType", "机构类型"),
        field("registerNo", "登记编号"),
        field("registerProvince", "注册地"),
        field("officeAdrAgg", "办公地"),
        date_field("establishDate", "成立时间"),
        date_field("registerDate", "登记时间"),
        number_field("fundCount", "在管基金数量"),
        field("memberType", "会员类型"),
        bool_field("hasSpecialTips", "是否有提示信息"),
        bool_field("hasCreditTips", "是否有诚信信息"),
    ];
    Ok(parse_rows(&rows, &fields))
}

/// 证券公司私募基金子公司管理人信息公示
pub async fn fund_member_sub_info_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("pof/pofMember", 20, serde_json::json!({}), 0, None).await?;
    let fields = [
        field("managerName", "机构（会员）名称"),
        field("memberBehalf", "会员代表"),
        field("memberType", "会员类型"),
        field("memberCode", "会员编号"),
        date_field("memberDate", "入会时间"),
        field("primaryInvestType", "公司类型"),
    ];
    Ok(parse_rows(&rows, &fields))
}

/// 私募基金管理人基金产品
pub async fn fund_private_fund_info_amac(
    start_page: Option<&str>,
    end_page: Option<&str>,
) -> Result<Vec<MacroItem>, String> {
    let start = parse_user_page(start_page.unwrap_or("1"), "start_page")?;
    let end = parse_user_page(end_page.unwrap_or("2000"), "end_page")?;
    if start == 0 || end < start {
        return Err("AMAC 页码范围无效；页码从 1 开始且结束页不得早于起始页".to_string());
    }
    let rows = fetch_pages("pof/fund", 100, serde_json::json!({}), start - 1, Some(end)).await?;
    let fields = [
        field("fundName", "基金名称"),
        field("managerName", "私募基金管理人名称"),
        field("managerType", "私募基金管理人类型"),
        field("workingState", "运行状态"),
        date_field("putOnRecordDate", "备案时间"),
        date_field("establishDate", "建立时间"),
        field("mandatorName", "托管人名称"),
    ];
    Ok(parse_rows(&rows, &fields))
}

fn parse_user_page(page: &str, name: &str) -> Result<u64, String> {
    page.parse::<u64>()
        .map_err(|_| format!("AMAC {name} 必须是正整数: {page}"))
}

/// 证券公司集合资管产品公示
pub async fn fund_securities_info_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("pof/securities", 20, serde_json::json!({}), 0, None).await?;
    let fields = [
        field("cpmc", "产品名称"),
        field("cpbm", "产品编码"),
        field("gljg", "管理人名称"),
        field("slrq", "成立日期"),
        field("dqr", "到期时间"),
        field("tzlx", "投资类型"),
        field("sffj", "是否分级"),
        field("tgjg", "托管人名称"),
        field("barq", "备案日期"),
        field("yzzt", "运作状态"),
    ];
    Ok(parse_rows(&rows, &fields))
}

/// 证券公司直投基金
pub async fn fund_aoin_info_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("aoin/product", 20, serde_json::json!({}), 0, None).await?;
    let fields = [
        field("code", "产品编码"),
        field("name", "产品名称"),
        field("aoinName", "直投子公司"),
        field("managerName", "管理机构"),
        date_field("createDate", "设立日期"),
    ];
    Ok(parse_rows(&rows, &fields))
}

/// 证券公司私募投资基金
pub async fn fund_private_sub_fund_info_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("pof/subfund", 20, serde_json::json!({}), 0, None).await?;
    let fields = [
        field("productCode", "产品编码"),
        field("productName", "产品名称"),
        field("mgrName", "私募基金管理人名称"),
        field("trustee", "托管人名称"),
        date_field("foundDate", "成立日期"),
        date_field("registeredDate", "备案日期"),
    ];
    Ok(parse_rows(&rows, &fields))
}

/// 基金公司及子公司集合资管产品公示
pub async fn fund_account_info_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("fund/account", 20, serde_json::json!({}), 0, None).await?;
    let fields = [
        date_field("registerDate", "成立日期"),
        field("registerCode", "产品编码"),
        field("name", "产品名称"),
        field("manager", "管理人名称"),
    ];
    Ok(parse_rows(&rows, &fields))
}

/// 资产支持专项计划公示信息
pub async fn fund_abs_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("fund/abs", 100, serde_json::json!({}), 0, None).await?;
    let fields = [
        field("productCode", "备案编号"),
        field("productName", "专项计划全称"),
        field("orgName", "管理人"),
        field("trustee", "托管人"),
        date_field("fundFoundDate", "成立日期"),
        date_field("fundDueDate", "预期到期时间"),
        date_field("registeredDate", "备案通过时间"),
    ];
    let mut result = parse_rows(&rows, &fields);
    for (index, item) in result.iter_mut().enumerate() {
        item.data.insert("编号".to_string(), Value::from(index + 1));
    }
    Ok(result)
}

/// 期货公司集合资管产品公示
pub async fn fund_futures_info_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("pof/futures", 20, serde_json::json!({}), 0, None).await?;
    let fields = [
        field("mpiName", "产品名称"),
        field("mpiProductCode", "产品编码"),
        field("aoiName", "管理人名称"),
        field("mpiTrustee", "托管人名称"),
        field("mpiCreateDate", "成立日期"),
        field("tzlx", "投资类型"),
        field("sfjgh", "是否分级"),
        field("registeredDate", "备案日期"),
        field("dueDate", "到期日"),
        field("fundStatus", "运作状态"),
    ];
    Ok(parse_rows(&rows, &fields))
}

/// 已注销私募基金管理人名单
pub async fn fund_manager_cancelled_info_amac() -> Result<Vec<MacroItem>, String> {
    let rows = fetch_pages("cancelled/manager", 20, serde_json::json!({}), 0, None).await?;
    let fields = [
        field("orgName", "管理人名称"),
        field("orgCode", "统一社会信用代码"),
        date_field("orgSignDate", "登记时间"),
        date_field("cancelDate", "注销时间"),
        field("status", "注销类型"),
    ];
    let mut result = parse_rows(&rows, &fields);
    result.sort_by(|left, right| {
        left.data
            .get("注销时间")
            .and_then(Value::as_str)
            .cmp(&right.data.get("注销时间").and_then(Value::as_str))
    });
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parser_maps_fields_and_converts_epoch_dates() {
        let rows = [json!({
            "managerName": "基金管理人",
            "establishDate": 0,
            "hasSpecialTips": true,
            "hasCreditTips": false
        })];
        let fields = [
            field("managerName", "私募基金管理人名称"),
            date_field("establishDate", "成立时间"),
            bool_field("hasSpecialTips", "是否有提示信息"),
            bool_field("hasCreditTips", "是否有诚信信息"),
            field("missing", "未提供字段"),
        ];
        let result = parse_rows(&rows, &fields);
        assert_eq!(result[0].data["私募基金管理人名称"], json!("基金管理人"));
        assert_eq!(result[0].data["成立时间"], json!("1970-01-01"));
        assert_eq!(result[0].data["是否有提示信息"], json!("是"));
        assert_eq!(result[0].data["是否有诚信信息"], json!("否"));
        assert_eq!(result[0].data["未提供字段"], Value::Null);
    }

    #[test]
    fn parser_preserves_null_and_unparseable_dates() {
        let rows = [json!({"date": null}), json!({"date": "unknown"})];
        let fields = [date_field("date", "日期")];
        let result = parse_rows(&rows, &fields);
        assert_eq!(result[0].data["日期"], Value::Null);
        assert_eq!(result[1].data["日期"], json!("unknown"));
    }

    #[test]
    fn page_validation_rejects_bad_ranges() {
        assert_eq!(parse_user_page("12", "start_page").unwrap(), 12);
        assert!(parse_user_page("0.5", "start_page").is_err());
        assert_eq!(amac_field_map("公募基金管理公司"), Some("gmjjglgs"));
        assert_eq!(amac_field_map("unknown"), None);
    }

    #[test]
    fn parser_converts_numeric_strings() {
        let rows = [json!({"count": "12"})];
        let result = parse_rows(&rows, &[number_field("count", "数量")]);
        assert_eq!(result[0].data["数量"], json!(12));
    }

    #[test]
    fn total_page_parser_checks_bounds_and_schema() {
        assert_eq!(total_pages(&json!({"totalPages": "2"})).unwrap(), 2);
        assert!(total_pages(&json!({"totalPages": -1})).is_err());
        assert!(response_rows(&json!({"content": {}})).is_err());
    }
}
