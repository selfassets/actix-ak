//! 债券convertibles HTTP 处理器

use super::*;

/// 获取沪深可转债实时行情
///
/// GET /api/v1/ak/bond/zh_cov_spot
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_cov_spot",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取沪深可转债实时行情", body = ApiResponse<Vec<BondZhCovSpotItem>>)
        )
    )
)]
pub async fn get_bond_zh_cov_spot() -> Result<HttpResponse> {
    match bond::get_bond_zh_cov_spot().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取集思录可转债等权指数历史
///
/// GET /api/v1/ak/bond/cb_index_jsl
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_index_jsl",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取集思录可转债等权指数", body = ApiResponse<Vec<BondJslItem>>)
        )
    )
)]
pub async fn get_bond_cb_index_jsl() -> Result<HttpResponse> {
    match bond::get_bond_cb_index_jsl().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取集思录可转债强赎信息列表
///
/// GET /api/v1/ak/bond/cb_redeem_jsl
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_redeem_jsl",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取集思录可转债强赎列表", body = ApiResponse<Vec<BondJslItem>>)
        )
    )
)]
pub async fn get_bond_cb_redeem_jsl() -> Result<HttpResponse> {
    match bond::get_bond_cb_redeem_jsl().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新浪财经可转债详情资料
///
/// GET /api/v1/ak/bond/cb_profile_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_profile_sina",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取新浪可转债详情资料", body = ApiResponse<Vec<BondCbProfileItem>>)
        )
    )
)]
pub async fn get_bond_cb_profile_sina(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_cb_profile_sina(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取东方财富网可转债比价表数据
///
/// GET /api/v1/ak/bond/cov_comparison
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cov_comparison",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取可转债比价表", body = ApiResponse<Vec<BondCovComparisonItem>>)
        )
    )
)]
pub async fn get_bond_cov_comparison() -> Result<HttpResponse> {
    match bond::get_bond_cov_comparison().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取同花顺可转债基本信息列表
///
/// GET /api/v1/ak/bond/zh_cov_info_ths
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_cov_info_ths",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取同花顺可转债基本信息", body = ApiResponse<Vec<BondCovInfoThsItem>>)
        )
    )
)]
pub async fn get_bond_zh_cov_info_ths() -> Result<HttpResponse> {
    match bond::get_bond_zh_cov_info_ths().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新浪财经可转债概况汇总
///
/// GET /api/v1/ak/bond/cb_summary_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_summary_sina",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取新浪可转债概况汇总", body = ApiResponse<Vec<BondCbProfileItem>>)
        )
    )
)]
pub async fn get_bond_cb_summary_sina(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_cb_summary_sina(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取东方财富可转债价值分析数据 (溢价率分析)
///
/// GET /api/v1/ak/bond/zh_cov_value_analysis
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_cov_value_analysis",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取可转债价值分析", body = ApiResponse<Vec<BondZhCovValueAnalysisItem>>)
        )
    )
)]
pub async fn get_bond_zh_cov_value_analysis(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_zh_cov_value_analysis(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取集思录可转债转股价调整日志
///
/// GET /api/v1/ak/bond/cb_adj_logs_jsl
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_adj_logs_jsl",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取集思录转股价调整日志", body = ApiResponse<Vec<BondCbAdjLogJslItem>>)
        )
    )
)]
pub async fn get_bond_cb_adj_logs_jsl(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_cb_adj_logs_jsl(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中债指数可选项列表
///
/// GET /api/v1/ak/bond/available_index_cbond
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/available_index_cbond",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取中债指数可选项列表", body = ApiResponse<Vec<BondAvailableIndexItem>>)
        )
    )
)]
pub async fn get_bond_available_index_cbond() -> Result<HttpResponse> {
    match bond::get_bond_available_index_cbond().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
