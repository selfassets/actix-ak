//! 乘联会（CPCA）乘用车市场数据的 Actix 接口与服务。

use actix_web::{web, HttpResponse, Result};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::result::Result as StdResult;

use crate::shared::dto::ApiResponse;

const CPCA_API_BASE: &str = "http://data.cpcadata.com/api";

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct CpcaMarketQuery {
    pub symbol: Option<String>,
    pub indicator: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct CpcaSymbolQuery {
    pub symbol: Option<String>,
}

async fn cpca_chart(charttype: &str, api: &str) -> StdResult<Value, String> {
    let url = format!("{}/{}", CPCA_API_BASE, api);
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|err| format!("构建 CPCA HTTP 客户端失败: {}", err))?
        .get(url)
        .query(&[("charttype", charttype)])
        .send()
        .await
        .map_err(|err| format!("请求乘联会 CPCA 图表数据失败: {}", err))?;

    if !response.status().is_success() {
        return Err(format!(
            "乘联会 CPCA 接口返回状态码错误: {}",
            response.status()
        ));
    }
    response
        .json()
        .await
        .map_err(|err| format!("解析乘联会 CPCA JSON 响应失败: {}", err))
}

fn chart_rows(data: &Value, block: usize) -> Option<&Vec<Value>> {
    data.as_array()?.get(block)?.get("dataList")?.as_array()
}

fn value_at(value: &Value, index: usize) -> Value {
    match value.as_array().and_then(|array| array.get(index)) {
        Some(Value::Number(number)) => Value::Number(number.clone()),
        Some(Value::String(text)) => text
            .trim()
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

fn numeric_coerce(value: &Value) -> Value {
    match value {
        Value::Number(number) => Value::Number(number.clone()),
        Value::String(text) => text
            .trim()
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

fn is_year_field(field: &str) -> bool {
    let mut chars = field.chars();
    let prefix: Vec<char> = chars.by_ref().take(5).collect();
    prefix.len() == 5
        && prefix[..4]
            .iter()
            .all(|character| character.is_ascii_digit())
        && prefix[4] == '年'
}

fn cpca_table(
    rows: &[Value],
    key: &str,
    fields: &[&str],
    value_index: usize,
    label: &str,
) -> Vec<Value> {
    rows.iter()
        .map(|row| {
            let mut output = Map::new();
            output.insert(
                label.to_string(),
                row.get(key).cloned().unwrap_or(Value::Null),
            );
            for field in fields {
                let value = row
                    .get(*field)
                    .map(|field_value| value_at(field_value, value_index))
                    .unwrap_or(Value::Null);
                output.insert((*field).to_string(), value);
            }
            Value::Object(output)
        })
        .collect()
}

fn cpca_year_table(rows: &[Value], key: &str, value_index: usize, label: &str) -> Vec<Value> {
    let mut years: Vec<String> = rows
        .iter()
        .filter_map(Value::as_object)
        .flat_map(|row| row.keys())
        .filter(|field| is_year_field(field))
        .cloned()
        .collect();
    years.sort();
    years.dedup();
    cpca_table(
        rows,
        key,
        &years.iter().map(String::as_str).collect::<Vec<_>>(),
        value_index,
        label,
    )
}

pub async fn alternative_car_market_total_cpca(
    symbol: &str,
    indicator: &str,
) -> StdResult<Vec<Value>, String> {
    let indicator_map = [("产量", 0), ("批发", 1), ("零售", 2), ("出口", 3)];
    let Some((_, value_index)) = indicator_map.iter().find(|(name, _)| *name == indicator) else {
        return Ok(Vec::new());
    };
    let data = cpca_chart("1", "chartlist").await?;
    let block = if symbol == "狭义乘用车" { 0 } else { 1 };
    let rows = chart_rows(&data, block)
        .ok_or_else(|| "乘联会 CPCA 总体市场响应缺少 dataList 或目标图表块".to_string())?;
    Ok(cpca_year_table(rows, "month", *value_index, "月份"))
}

pub async fn alternative_car_market_man_rank_cpca(
    symbol: &str,
    indicator: &str,
) -> StdResult<Vec<Value>, String> {
    let symbol_block = match symbol {
        "狭义乘用车-累计" => 0,
        "狭义乘用车-单月" => 1,
        "广义乘用车-累计" => 2,
        "广义乘用车-单月" => 3,
        _ => return Ok(Vec::new()),
    };
    let (api, value_index) = if indicator == "批发" {
        ("chartlist", 0)
    } else {
        ("chartlist_2", 1)
    };
    let data = cpca_chart("2", api).await?;
    let rows = chart_rows(&data, symbol_block)
        .ok_or_else(|| "乘联会 CPCA 厂商排名响应缺少 dataList 或目标图表块".to_string())?;
    Ok(cpca_year_table(rows, "厂商", value_index, "厂商"))
}

pub async fn alternative_car_market_cate_cpca(
    symbol: &str,
    indicator: &str,
) -> StdResult<Vec<Value>, String> {
    let symbol_block = match symbol {
        "MPV" => 0,
        "SUV" => 1,
        "轿车" => 2,
        "占比" => 3,
        _ => return Ok(Vec::new()),
    };
    let data = cpca_chart("3", "chartlist").await?;
    let rows = chart_rows(&data, symbol_block)
        .ok_or_else(|| "乘联会 CPCA 车型大类响应缺少 dataList 或目标图表块".to_string())?;
    if symbol == "占比" {
        let value_index = if indicator == "批发" { 2 } else { 3 };
        Ok(cpca_table(
            rows,
            "月份",
            &["MPV", "SUV", "轿车"],
            value_index,
            "月份",
        ))
    } else {
        let value_index = if indicator == "批发" { 1 } else { 2 };
        Ok(cpca_year_table(rows, "month", value_index, "月份"))
    }
}

pub async fn alternative_car_market_country_cpca() -> StdResult<Vec<Value>, String> {
    let data = cpca_chart("4", "chartlist").await?;
    let rows = chart_rows(&data, 0)
        .ok_or_else(|| "乘联会 CPCA 国别细分市场响应缺少 dataList".to_string())?;
    convert_position_table(rows, "月份", 2)
}

pub async fn alternative_car_market_segment_cpca(symbol: &str) -> StdResult<Vec<Value>, String> {
    let data = cpca_chart("5", "chartlist").await?;
    let block = match symbol {
        "MPV" => 0,
        "SUV" => 1,
        _ => 2,
    };
    let rows = chart_rows(&data, block)
        .ok_or_else(|| "乘联会 CPCA 级别细分市场响应缺少 dataList".to_string())?;
    convert_position_table(rows, "月份", 2)
}

fn convert_position_table(
    rows: &[Value],
    label: &str,
    index: usize,
) -> StdResult<Vec<Value>, String> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let fields: Vec<String> = rows
        .first()
        .and_then(Value::as_object)
        .map(|row| {
            row.keys()
                .filter(|key| key.as_str() != label)
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let mut output = Vec::with_capacity(rows.len());
    for row in rows {
        let mut item = Map::new();
        if let Some(object) = row.as_object() {
            for (key, value) in object {
                if key == label {
                    item.insert(key.clone(), value.clone());
                } else if fields.contains(key) {
                    item.insert(
                        key.clone(),
                        value
                            .as_array()
                            .and_then(|a| a.get(index))
                            .cloned()
                            .map(|value| numeric_coerce(&value))
                            .unwrap_or(Value::Null),
                    );
                }
            }
        }
        output.push(Value::Object(item));
    }
    Ok(output)
}

pub async fn alternative_car_market_fuel_cpca(symbol: &str) -> StdResult<Vec<Value>, String> {
    let data = cpca_chart("6", "chartlist").await?;
    if symbol == "整体市场" {
        let rows = chart_rows(&data, 0)
            .ok_or_else(|| "乘联会 CPCA 新能源整体市场响应缺少 dataList".to_string())?;
        return Ok(cpca_year_table(rows, "month", 2, "月份"));
    }
    if symbol == "销量占比-PHEV-BEV" {
        let rows = chart_rows(&data, 1)
            .ok_or_else(|| "乘联会 CPCA PHEV-BEV 占比响应缺少 dataList".to_string())?;
        return Ok(cpca_table(rows, "月份", &["PHEV", "BEV"], 2, "月份"));
    }
    let rows = chart_rows(&data, 2)
        .ok_or_else(|| "乘联会 CPCA ICE-NEV 占比响应缺少 dataList".to_string())?;
    Ok(cpca_table(rows, "月份", &["NEV", "ICE"], 2, "月份"))
}

/// 获取 CPCA 总体乘用车市场数据
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_car_market_total_cpca",
        tag = "alternative",
        params(CpcaMarketQuery),
        responses(
            (status = 200, description = "成功获取总体市场数据")
        )
    )
)]
pub async fn get_alternative_car_market_total_cpca(
    query: web::Query<CpcaMarketQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    let symbol = query.symbol.unwrap_or_else(|| "狭义乘用车".to_string());
    let indicator = query.indicator.unwrap_or_else(|| "产量".to_string());
    match alternative_car_market_total_cpca(&symbol, &indicator).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 CPCA 厂商排名数据
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_car_market_man_rank_cpca",
        tag = "alternative",
        params(CpcaMarketQuery),
        responses(
            (status = 200, description = "成功获取厂商排名数据")
        )
    )
)]
pub async fn get_alternative_car_market_man_rank_cpca(
    query: web::Query<CpcaMarketQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    let symbol = query
        .symbol
        .unwrap_or_else(|| "狭义乘用车-累计".to_string());
    let indicator = query.indicator.unwrap_or_else(|| "批发".to_string());
    match alternative_car_market_man_rank_cpca(&symbol, &indicator).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 CPCA 车型大类数据
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_car_market_cate_cpca",
        tag = "alternative",
        params(CpcaMarketQuery),
        responses(
            (status = 200, description = "成功获取车型大类数据")
        )
    )
)]
pub async fn get_alternative_car_market_cate_cpca(
    query: web::Query<CpcaMarketQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    let symbol = query.symbol.unwrap_or_else(|| "轿车".to_string());
    let indicator = query.indicator.unwrap_or_else(|| "批发".to_string());
    match alternative_car_market_cate_cpca(&symbol, &indicator).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 CPCA 国别细分市场数据
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_car_market_country_cpca",
        tag = "alternative",
        responses(
            (status = 200, description = "成功获取国别细分市场数据")
        )
    )
)]
pub async fn get_alternative_car_market_country_cpca() -> Result<HttpResponse> {
    match alternative_car_market_country_cpca().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 CPCA 级别细分市场数据
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_car_market_segment_cpca",
        tag = "alternative",
        params(CpcaSymbolQuery),
        responses(
            (status = 200, description = "成功获取级别细分市场数据")
        )
    )
)]
pub async fn get_alternative_car_market_segment_cpca(
    query: web::Query<CpcaSymbolQuery>,
) -> Result<HttpResponse> {
    let symbol = query
        .into_inner()
        .symbol
        .unwrap_or_else(|| "轿车".to_string());
    match alternative_car_market_segment_cpca(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 CPCA 新能源细分市场数据
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/alternative_car_market_fuel_cpca",
        tag = "alternative",
        params(CpcaSymbolQuery),
        responses(
            (status = 200, description = "成功获取新能源细分市场数据")
        )
    )
)]
pub async fn get_alternative_car_market_fuel_cpca(
    query: web::Query<CpcaSymbolQuery>,
) -> Result<HttpResponse> {
    let symbol = query
        .into_inner()
        .symbol
        .unwrap_or_else(|| "整体市场".to_string());
    match alternative_car_market_fuel_cpca(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/alternative_car_market_total_cpca",
        web::get().to(get_alternative_car_market_total_cpca),
    )
    .route(
        "/alternative_car_market_man_rank_cpca",
        web::get().to(get_alternative_car_market_man_rank_cpca),
    )
    .route(
        "/alternative_car_market_cate_cpca",
        web::get().to(get_alternative_car_market_cate_cpca),
    )
    .route(
        "/alternative_car_market_country_cpca",
        web::get().to(get_alternative_car_market_country_cpca),
    )
    .route(
        "/alternative_car_market_segment_cpca",
        web::get().to(get_alternative_car_market_segment_cpca),
    )
    .route(
        "/alternative_car_market_fuel_cpca",
        web::get().to(get_alternative_car_market_fuel_cpca),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_table_sorts_year_fields_and_uses_null_for_missing_values() {
        let rows = vec![serde_json::json!({
            "month": "1月",
            "2025年": [10.0, 11.0],
            "2026年": [20.0]
        })];
        let data = cpca_year_table(&rows, "month", 1, "月份");
        assert_eq!(data[0]["月份"], "1月");
        assert_eq!(data[0]["2025年"], 11.0);
        assert_eq!(data[0]["2026年"], Value::Null);
    }

    #[test]
    fn position_table_coerces_numeric_values_and_preserves_keys() {
        let rows = vec![serde_json::json!({
            "月份": "2026-1月",
            "自主": [100.0, 90.0, 68.5, 64.4],
            "法系": [1.0, "bad", 0.2, 0.1]
        })];
        let data = convert_position_table(&rows, "月份", 2).unwrap();
        assert_eq!(data[0]["月份"], "2026-1月");
        assert_eq!(data[0]["自主"], 68.5);
        assert_eq!(data[0]["法系"], 0.2);
    }
}
