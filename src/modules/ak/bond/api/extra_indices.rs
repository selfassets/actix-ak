//! Extra bond HTTP routes, configured directly without a nested /bond scope.

use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

use crate::modules::ak::bond::service::extra_indices as service;

/// 获取中债指数可选项列表
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_available_index_cbond", tag = "bond", responses((status = 200, body = ApiResponse<Vec<service::CbondAvailableItem>>))))]
pub async fn get_bond_available_index_cbond() -> Result<HttpResponse> {
    match service::bond_available_index_cbond().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中债通用指数序列
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_index_general_cbond", tag = "bond", params(service::CbondQuery), responses((status = 200, body = ApiResponse<Vec<service::CbondIndexItem>>))))]
pub async fn get_bond_index_general_cbond(
    query: web::Query<service::CbondQuery>,
) -> Result<HttpResponse> {
    match service::bond_index_general_cbond(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中债国债指数
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_treasury_index_cbond", tag = "bond", params(service::CbondQuery), responses((status = 200, body = ApiResponse<Vec<service::CbondIndexItem>>))))]
pub async fn get_bond_treasury_index_cbond(
    query: web::Query<service::CbondQuery>,
) -> Result<HttpResponse> {
    match service::bond_treasury_index_cbond(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中债新综合指数
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_new_composite_index_cbond", tag = "bond", params(service::CbondQuery), responses((status = 200, body = ApiResponse<Vec<service::CbondIndexItem>>))))]
pub async fn get_bond_new_composite_index_cbond(
    query: web::Query<service::CbondQuery>,
) -> Result<HttpResponse> {
    match service::bond_new_composite_index_cbond(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中债综合指数
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_composite_index_cbond", tag = "bond", params(service::CbondQuery), responses((status = 200, body = ApiResponse<Vec<service::CbondIndexItem>>))))]
pub async fn get_bond_composite_index_cbond(
    query: web::Query<service::CbondQuery>,
) -> Result<HttpResponse> {
    match service::bond_composite_index_cbond(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 ChinaMoney 收盘收益率曲线品种映射
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_zh_close_yield_map_cm", tag = "bond", responses((status = 200, body = ApiResponse<Vec<service::ChinaCloseYieldMapItem>>))))]
pub async fn get_bond_zh_close_yield_map_cm() -> Result<HttpResponse> {
    match service::bond_zh_close_yield_map_cm().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 ChinaMoney 收盘收益率曲线历史数据
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_zh_close_yield_cm", tag = "bond", params(service::ChinaCloseYieldQuery), responses((status = 200, body = ApiResponse<Vec<service::ChinaCloseYieldItem>>))))]
pub async fn get_bond_zh_close_yield_cm(
    query: web::Query<service::ChinaCloseYieldQuery>,
) -> Result<HttpResponse> {
    match service::bond_zh_close_yield_cm(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中美国债收益率
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_zh_us_yield_em", tag = "bond", params(service::StartDateQuery), responses((status = 200, body = ApiResponse<Vec<service::ZhUsYieldItem>>))))]
pub async fn get_bond_zh_us_yield_em(
    query: web::Query<service::StartDateQuery>,
) -> Result<HttpResponse> {
    match service::bond_zh_us_yield_em(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新浪中国国债收益率历史行情
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_gb_zh_sina", tag = "bond", params(service::SymbolQuery), responses((status = 200, body = ApiResponse<Vec<service::GbSinaKlineItem>>))))]
pub async fn get_bond_gb_zh_sina(query: web::Query<service::SymbolQuery>) -> Result<HttpResponse> {
    match service::bond_gb_zh_sina(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新浪美国国债收益率历史行情
#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/bond_gb_us_sina", tag = "bond", params(service::SymbolQuery), responses((status = 200, body = ApiResponse<Vec<service::GbSinaKlineItem>>))))]
pub async fn get_bond_gb_us_sina(query: web::Query<service::SymbolQuery>) -> Result<HttpResponse> {
    match service::bond_gb_us_sina(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// Directly export all extra bond routes with no `/bond` scope.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/bond_available_index_cbond",
        web::get().to(get_bond_available_index_cbond),
    )
    .route(
        "/bond_index_general_cbond",
        web::get().to(get_bond_index_general_cbond),
    )
    .route(
        "/bond_treasury_index_cbond",
        web::get().to(get_bond_treasury_index_cbond),
    )
    .route(
        "/bond_new_composite_index_cbond",
        web::get().to(get_bond_new_composite_index_cbond),
    )
    .route(
        "/bond_composite_index_cbond",
        web::get().to(get_bond_composite_index_cbond),
    )
    .route(
        "/bond_zh_close_yield_map_cm",
        web::get().to(get_bond_zh_close_yield_map_cm),
    )
    .route(
        "/bond_zh_close_yield_cm",
        web::get().to(get_bond_zh_close_yield_cm),
    )
    .route(
        "/bond_zh_us_yield_em",
        web::get().to(get_bond_zh_us_yield_em),
    )
    .route("/bond_gb_zh_sina", web::get().to(get_bond_gb_zh_sina))
    .route("/bond_gb_us_sina", web::get().to(get_bond_gb_us_sina));
}
