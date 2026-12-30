//! 债券market HTTP 处理器

use super::*;

/// 获取上证质押式国债逆回购行情（东方财富）
///
/// GET /api/v1/ak/bond/sh_buy_back
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/sh_buy_back",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取上证质押式国债逆回购行情", body = ApiResponse<Vec<BondBuyBackItem>>)
        )
    )
)]
pub async fn get_bond_sh_buy_back() -> Result<HttpResponse> {
    match bond::get_bond_sh_buy_back().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取深证质押式国债逆回购行情（东方财富）
///
/// GET /api/v1/ak/bond/sz_buy_back
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/sz_buy_back",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取深证质押式国债逆回购行情", body = ApiResponse<Vec<BondBuyBackItem>>)
        )
    )
)]
pub async fn get_bond_sz_buy_back() -> Result<HttpResponse> {
    match bond::get_bond_sz_buy_back().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新浪财经沪深债券实时行情数据
///
/// GET /api/v1/ak/bond/zh_hs_spot
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/zh_hs_spot",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取沪深债券实时行情", body = ApiResponse<Vec<BondZhHsSpotItem>>)
        )
    )
)]
pub async fn get_bond_zh_hs_spot() -> Result<HttpResponse> {
    match bond::get_bond_zh_hs_spot().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取质押式国债逆回购历史 K 线行情
///
/// GET /api/v1/ak/bond/buy_back_hist
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/buy_back_hist",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取质押式国债逆回购历史 K 线行情", body = ApiResponse<Vec<BondGbKlineItem>>)
        )
    )
)]
pub async fn get_bond_buy_back_hist(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_buy_back_hist_em(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取上交所债券现货概览汇总数据
///
/// GET /api/v1/ak/bond/cash_summary_sse
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cash_summary_sse",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取上交所债券现货概览", body = ApiResponse<Vec<BondSseSummaryItem>>)
        )
    )
)]
pub async fn get_bond_cash_summary_sse(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_cash_summary_sse(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取上交所债券成交概览汇总数据
///
/// GET /api/v1/ak/bond/deal_summary_sse
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/deal_summary_sse",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取上交所债券成交概览", body = ApiResponse<Vec<BondSseSummaryItem>>)
        )
    )
)]
pub async fn get_bond_deal_summary_sse(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_deal_summary_sse(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国外汇交易中心现券市场做市报价
///
/// GET /api/v1/ak/bond/spot_quote
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/spot_quote",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取现券做市报价", body = ApiResponse<Vec<BondSpotQuoteItem>>)
        )
    )
)]
pub async fn get_bond_spot_quote() -> Result<HttpResponse> {
    match bond::get_bond_spot_quote().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国外汇交易中心现券市场成交行情
///
/// GET /api/v1/ak/bond/spot_deal
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/spot_deal",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取现券成交行情", body = ApiResponse<Vec<BondSpotDealItem>>)
        )
    )
)]
pub async fn get_bond_spot_deal() -> Result<HttpResponse> {
    match bond::get_bond_spot_deal().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
