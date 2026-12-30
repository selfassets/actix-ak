//! Alternative data HTTP handlers.

use crate::modules::ak::alternative::service;
use crate::modules::ak::bank::dto::BankFjcfQuery;
use crate::modules::ak::bank::service as bank;
use crate::modules::ak::migration::dto::BaiduMigrationQuery;
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};
use serde_json::{json, Value};

/// 获取百度迁徙迁入或迁出详情。
///
/// GET /api/v1/ak/alternative/migration_area_baidu
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/migration_area_baidu",
        tag = "ak",
        params(BaiduMigrationQuery),
        responses(
            (status = 200, description = "成功获取百度迁徙地区详情", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_alternative_migration_area_baidu(
    query: web::Query<BaiduMigrationQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    let area = query.area.unwrap_or_else(|| "重庆市".to_string());
    let indicator = query.indicator.unwrap_or_else(|| "move_in".to_string());
    let date = query.date.unwrap_or_default();

    match service::alternative_migration_area_baidu(&area, &indicator, &date).await {
        Ok(rows) => Ok(HttpResponse::Ok().json(ApiResponse::success(rows))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取百度迁徙规模历史曲线。
///
/// GET /api/v1/ak/alternative/migration_scale_baidu
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/migration_scale_baidu",
        tag = "ak",
        params(BaiduMigrationQuery),
        responses(
            (status = 200, description = "成功获取百度迁徙规模历史曲线", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_alternative_migration_scale_baidu(
    query: web::Query<BaiduMigrationQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    let area = query.area.unwrap_or_else(|| "广州市".to_string());
    let indicator = query.indicator.unwrap_or_else(|| "move_in".to_string());

    match service::alternative_migration_scale_baidu(&area, &indicator).await {
        Ok(rows) => Ok(HttpResponse::Ok().json(ApiResponse::success(rows))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 NFRA 行政处罚数据总数。
///
/// GET /api/v1/ak/alternative/bank_fjcf_total_num
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/bank_fjcf_total_num",
        tag = "ak",
        params(BankFjcfQuery),
        responses(
            (status = 200, description = "成功获取行政处罚数据总数", body = ApiResponse<i64>)
        )
    )
)]
pub async fn get_alternative_bank_fjcf_total_num(
    query: web::Query<BankFjcfQuery>,
) -> Result<HttpResponse> {
    match bank::get_bank_fjcf_total_num(query.item.clone()).await {
        Ok(value) => Ok(HttpResponse::Ok().json(ApiResponse::success(value))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 NFRA 行政处罚数据总页数。
///
/// GET /api/v1/ak/alternative/bank_fjcf_total_page
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/bank_fjcf_total_page",
        tag = "ak",
        params(BankFjcfQuery),
        responses(
            (status = 200, description = "成功获取行政处罚数据总页数", body = ApiResponse<i64>)
        )
    )
)]
pub async fn get_alternative_bank_fjcf_total_page(
    query: web::Query<BankFjcfQuery>,
) -> Result<HttpResponse> {
    match bank::get_bank_fjcf_total_page(query.item.clone(), query.begin).await {
        Ok(value) => Ok(HttpResponse::Ok().json(ApiResponse::success(value))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 NFRA 行政处罚分页列表。
///
/// GET /api/v1/ak/alternative/bank_fjcf_page_url
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/bank_fjcf_page_url",
        tag = "ak",
        params(BankFjcfQuery),
        responses((status = 200, description = "成功获取行政处罚分页列表"))
    )
)]
pub async fn get_alternative_bank_fjcf_page_url(
    query: web::Query<BankFjcfQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    let page = query.page.unwrap_or(5).max(1);
    let begin = query.begin.unwrap_or(1).max(1);
    match bank::get_bank_fjcf_list(Some(page), query.item, Some(begin)).await {
        Ok(rows) => {
            let rows = rows
                .into_iter()
                .map(|row| {
                    json!({
                        "docId": row.doc_id.and_then(|id| id.parse::<i64>().ok()),
                        "docSubtitle": row.doc_subtitle,
                        "publishDate": row.publish_date,
                        "docFileUrl": row.doc_file_url,
                        "docTitle": row.doc_title,
                        "generaltype": row.general_type.unwrap_or(Value::Null),
                    })
                })
                .collect::<Vec<_>>();
            Ok(HttpResponse::Ok().json(ApiResponse::success(rows)))
        }
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 NFRA 行政处罚公开表详情。
///
/// GET /api/v1/ak/alternative/bank_penalty_nfra
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/bank_penalty_nfra",
        tag = "ak",
        params(BankFjcfQuery),
        responses((status = 200, description = "成功获取行政处罚公开表详情"))
    )
)]
pub async fn get_alternative_bank_penalty_nfra(
    query: web::Query<BankFjcfQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    let page = query.page.unwrap_or(5).max(1);
    let begin = query.begin.unwrap_or(1).max(1);
    match bank::get_bank_fjcf_detail(Some(page), query.item, Some(begin)).await {
        Ok(rows) => {
            let rows = rows
                .into_iter()
                .map(|row| {
                    json!({
                        "行政处罚决定书文号": row.doc_number,
                        "姓名": row.name,
                        "单位": row.unit,
                        "单位名称": row.company_name,
                        "主要负责人姓名": row.principal_name,
                        "主要违法违规事实（案由）": row.main_facts,
                        "行政处罚依据": row.penalty_basis,
                        "行政处罚决定": row.penalty_decision,
                        "作出处罚决定的机关名称": row.agency_name,
                        "作出处罚决定的日期": row.decision_date,
                        "处罚ID": row.penalty_id,
                        "处罚公布日期": row.publish_date,
                    })
                })
                .collect::<Vec<_>>();
            Ok(HttpResponse::Ok().json(ApiResponse::success(rows)))
        }
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取河北省空气质量预报信息。
///
/// GET /api/v1/ak/alternative/air_quality_hebei
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/alternative/air_quality_hebei",
        tag = "ak",
        responses(
            (status = 200, description = "成功获取河北省空气质量预报", body = ApiResponse<Vec<super::dto::HebeiAirQualityItem>>)
        )
    )
)]
pub async fn get_alternative_air_quality_hebei() -> Result<HttpResponse> {
    match service::alternative_air_quality_hebei().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/alternative")
            .route(
                "/migration_area_baidu",
                web::get().to(get_alternative_migration_area_baidu),
            )
            .route(
                "/migration_scale_baidu",
                web::get().to(get_alternative_migration_scale_baidu),
            )
            .route(
                "/bank_fjcf_total_num",
                web::get().to(get_alternative_bank_fjcf_total_num),
            )
            .route(
                "/bank_fjcf_total_page",
                web::get().to(get_alternative_bank_fjcf_total_page),
            )
            .route(
                "/bank_fjcf_page_url",
                web::get().to(get_alternative_bank_fjcf_page_url),
            )
            .route(
                "/bank_penalty_nfra",
                web::get().to(get_alternative_bank_penalty_nfra),
            )
            .route(
                "/air_quality_hebei",
                web::get().to(get_alternative_air_quality_hebei),
            )
            .configure(super::zhenqi::config)
            .configure(super::cpca::config)
            .configure(super::movie_yien::config)
            .configure(super::fortune_alt::config)
            .configure(super::misc::config),
    );
}
