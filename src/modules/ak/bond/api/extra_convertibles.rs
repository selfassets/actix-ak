//! Additional convertible-bond HTTP handlers.

use super::*;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct BondCbJslQuery {
    /// Optional browser cookie used by Jisilu.
    pub cookie: Option<String>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct BondCbHistMinEmQuery {
    /// Convertible code; defaults to sz128039.
    pub symbol: Option<String>,
    /// Minute period: 1, 5, 15, 30, or 60; defaults to 15.
    pub period: Option<String>,
    /// Adjustment: empty, qfq, or hfq; defaults to empty.
    pub adjust: Option<String>,
    /// Inclusive start time; defaults to 1979-09-01 09:32:00.
    pub start_date: Option<String>,
    /// Inclusive end time; defaults to 2222-01-01 09:32:00.
    pub end_date: Option<String>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct BondCbSymbolQuery {
    /// Convertible code; defaults to sh113570.
    pub symbol: Option<String>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct BondCbInfoEmQuery {
    /// Convertible code; defaults to 123121.
    pub symbol: Option<String>,
    /// One of 基本信息, 中签号, 筹资用途, 重要日期; defaults to 基本信息.
    pub indicator: Option<String>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct BondZhHsRealtimeSinaQuery {
    /// Starting page, inclusive; defaults to 1.
    pub start_page: Option<String>,
    /// Ending page, inclusive; defaults to 10 and is capped at available pages.
    pub end_page: Option<String>,
}

/// 获取同花顺可转债列表
///
/// GET /api/v1/ak/bond/cb_list_ths
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_list_ths",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取同花顺可转债列表", body = ApiResponse<Vec<bond::extra_convertibles::ExtraConvertibleRow>>)
        )
    )
)]
pub async fn get_bond_cb_list_ths() -> Result<HttpResponse> {
    match bond::extra_convertibles::get_bond_cb_list_ths().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 获取集思录可转债列表
///
/// GET /api/v1/ak/bond/cb_jsl
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_jsl",
        tag = "bond",
        params(BondCbJslQuery),
        responses(
            (status = 200, description = "成功获取集思录可转债列表", body = ApiResponse<Vec<bond::extra_convertibles::ExtraConvertibleRow>>)
        )
    )
)]
pub async fn get_bond_cb_jsl(query: web::Query<BondCbJslQuery>) -> Result<HttpResponse> {
    match bond::extra_convertibles::get_bond_cb_jsl(query.into_inner().cookie).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 获取新浪可转债实时行情
///
/// GET /api/v1/ak/bond/cb_realtime_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_realtime_sina",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取新浪可转债实时行情", body = ApiResponse<Vec<bond::extra_convertibles::ExtraConvertibleRow>>)
        )
    )
)]
pub async fn get_bond_cb_realtime_sina() -> Result<HttpResponse> {
    match bond::extra_convertibles::get_bond_cb_realtime_sina().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 获取东方财富可转债分钟行情
///
/// GET /api/v1/ak/bond/cb_hist_min_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_hist_min_em",
        tag = "bond",
        params(BondCbHistMinEmQuery),
        responses(
            (status = 200, description = "成功获取东方财富可转债分钟行情", body = ApiResponse<Vec<bond::extra_convertibles::ExtraConvertibleRow>>)
        )
    )
)]
pub async fn get_bond_cb_hist_min_em(
    query: web::Query<BondCbHistMinEmQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    match bond::extra_convertibles::get_bond_cb_hist_min_em(
        query.symbol.unwrap_or_else(|| "sz128039".to_string()),
        query.period.unwrap_or_else(|| "15".to_string()),
        query.adjust.unwrap_or_default(),
        query
            .start_date
            .unwrap_or_else(|| "1979-09-01 09:32:00".to_string()),
        query
            .end_date
            .unwrap_or_else(|| "2222-01-01 09:32:00".to_string()),
    )
    .await
    {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 获取东方财富可转债盘前行情
///
/// GET /api/v1/ak/bond/cb_pre_min_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_pre_min_em",
        tag = "bond",
        params(BondCbSymbolQuery),
        responses(
            (status = 200, description = "成功获取东方财富可转债盘前行情", body = ApiResponse<Vec<bond::extra_convertibles::ExtraConvertibleRow>>)
        )
    )
)]
pub async fn get_bond_cb_pre_min_em(query: web::Query<BondCbSymbolQuery>) -> Result<HttpResponse> {
    let symbol = query
        .into_inner()
        .symbol
        .unwrap_or_else(|| "sh113570".to_string());
    match bond::extra_convertibles::get_bond_cb_pre_min_em(symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 获取东方财富可转债发行列表
///
/// GET /api/v1/ak/bond/cb_list_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_list_em",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取东方财富可转债发行列表", body = ApiResponse<Vec<bond::extra_convertibles::ExtraConvertibleRow>>)
        )
    )
)]
pub async fn get_bond_cb_list_em() -> Result<HttpResponse> {
    match bond::extra_convertibles::get_bond_cb_list_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 获取东方财富可转债详情
///
/// GET /api/v1/ak/bond/cb_info_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_info_em",
        tag = "bond",
        params(BondCbInfoEmQuery),
        responses(
            (status = 200, description = "成功获取东方财富可转债详情", body = ApiResponse<Vec<bond::extra_convertibles::ExtraConvertibleRow>>)
        )
    )
)]
pub async fn get_bond_cb_info_em(query: web::Query<BondCbInfoEmQuery>) -> Result<HttpResponse> {
    let query = query.into_inner();
    match bond::extra_convertibles::get_bond_cb_info_em(
        query.symbol.unwrap_or_else(|| "123121".to_string()),
        query.indicator.unwrap_or_else(|| "基本信息".to_string()),
    )
    .await
    {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 获取新浪沪深债券总页数
///
/// GET /api/v1/ak/bond/zh_hs_page_count
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_hs_page_count",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取新浪沪深债券总页数", body = ApiResponse<usize>)
        )
    )
)]
pub async fn get_zh_bond_hs_page_count() -> Result<HttpResponse> {
    match bond::extra_convertibles::get_zh_bond_hs_page_count().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 按页获取新浪沪深债券实时行情
///
/// GET /api/v1/ak/bond/zh_hs_realtime_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_hs_realtime_sina",
        tag = "bond",
        params(BondZhHsRealtimeSinaQuery),
        responses(
            (status = 200, description = "成功获取新浪沪深债券实时行情", body = ApiResponse<Vec<bond::extra_convertibles::ExtraConvertibleRow>>)
        )
    )
)]
pub async fn get_bond_zh_hs_realtime_sina(
    query: web::Query<BondZhHsRealtimeSinaQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    match bond::extra_convertibles::get_bond_zh_hs_realtime_sina(
        query.start_page.unwrap_or_else(|| "1".to_string()),
        query.end_page.unwrap_or_else(|| "10".to_string()),
    )
    .await
    {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// Configure route suffixes to be mounted inside the `/bond` scope.
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/cb_list_ths", web::get().to(get_bond_cb_list_ths))
        .route("/cb_jsl", web::get().to(get_bond_cb_jsl))
        .route(
            "/cb_realtime_sina",
            web::get().to(get_bond_cb_realtime_sina),
        )
        .route("/cb_hist_min_em", web::get().to(get_bond_cb_hist_min_em))
        .route("/cb_pre_min_em", web::get().to(get_bond_cb_pre_min_em))
        .route("/cb_list_em", web::get().to(get_bond_cb_list_em))
        .route("/cb_info_em", web::get().to(get_bond_cb_info_em))
        .route(
            "/zh_hs_page_count",
            web::get().to(get_zh_bond_hs_page_count),
        )
        .route(
            "/zh_hs_realtime_sina",
            web::get().to(get_bond_zh_hs_realtime_sina),
        );
}
