//! 债券rates HTTP 处理器

use super::*;

/// 获取中国国债收益率历史数据（新浪源）
///
/// GET /api/v1/ak/bond/gb_zh_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/gb_zh_sina",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取中国国债收益率数据", body = ApiResponse<Vec<BondGbKlineItem>>)
        )
    )
)]
pub async fn get_bond_gb_zh_sina(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_gb_zh_sina(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国国债收益率历史数据（新浪源）
///
/// GET /api/v1/ak/bond/gb_us_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/gb_us_sina",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取美国国债收益率数据", body = ApiResponse<Vec<BondGbKlineItem>>)
        )
    )
)]
pub async fn get_bond_gb_us_sina(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_gb_us_sina(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中美国债收益率对比数据（东方财富）
///
/// GET /api/v1/ak/bond/zh_us_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_us_rate",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取中美国债收益率数据", body = ApiResponse<Vec<BondZhUsRateItem>>)
        )
    )
)]
pub async fn get_bond_zh_us_rate() -> Result<HttpResponse> {
    match bond::get_bond_zh_us_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国外汇交易中心收益率曲线品种映射表
///
/// GET /api/v1/ak/bond/china_close_return_map
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/china_close_return_map",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取收益率曲线品种映射表", body = ApiResponse<Vec<BondChinaMoneyItem>>)
        )
    )
)]
pub async fn get_bond_china_close_return_map() -> Result<HttpResponse> {
    match bond::get_bond_china_close_return_map().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国债券信息网国债及各期限收益率曲线
///
/// GET /api/v1/ak/bond/china_yield
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/china_yield",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取中国债券信息网国债收益率曲线", body = ApiResponse<Vec<BondChinaYieldItem>>)
        )
    )
)]
pub async fn get_bond_china_yield(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_china_yield(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国债券信息网中债国债指数
///
/// GET /api/v1/ak/bond/treasury_index_cbond
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/treasury_index_cbond",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取中债国债指数", body = ApiResponse<Vec<BondCbondIndexItem>>)
        )
    )
)]
pub async fn get_bond_treasury_index_cbond(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_treasury_index_cbond(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取沪深可转债历史日 K 线行情
///
/// GET /api/v1/ak/bond/zh_hs_cov_daily
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_hs_cov_daily",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取沪深可转债历史日 K 线行情", body = ApiResponse<Vec<BondGbKlineItem>>)
        )
    )
)]
pub async fn get_bond_zh_hs_cov_daily(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_zh_hs_cov_daily(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取沪深现券/债券历史日 K 线行情
///
/// GET /api/v1/ak/bond/zh_hs_daily
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_hs_daily",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取沪深现券历史日 K 线行情", body = ApiResponse<Vec<BondGbKlineItem>>)
        )
    )
)]
pub async fn get_bond_zh_hs_daily(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_zh_hs_daily(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国外汇交易中心收盘收益率曲线历史数据
///
/// GET /api/v1/ak/bond/china_close_return
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/china_close_return",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取中国外汇交易中心收盘收益率曲线", body = ApiResponse<Vec<BondChinaCloseReturnItem>>)
        )
    )
)]
pub async fn get_bond_china_close_return(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_china_close_return(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国债券信息网中债通用指数序列
///
/// GET /api/v1/ak/bond/index_general_cbond
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/index_general_cbond",
        tag = "bond",
        params(
            BondCbondQuery
        ),
        responses(
            (status = 200, description = "成功获取中债通用指数序列", body = ApiResponse<Vec<BondCbondIndexItem>>)
        )
    )
)]
pub async fn get_bond_index_general_cbond(
    query: web::Query<BondCbondQuery>,
) -> Result<HttpResponse> {
    match bond::get_bond_index_general_cbond(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
