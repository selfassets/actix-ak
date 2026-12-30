//! 债券information HTTP 处理器

use super::*;

/// 获取中国货币网债券信息查询参数 (主承销商/债券类型/息票类型/评级等)
///
/// GET /api/v1/ak/bond/info_cm_query
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/info_cm_query",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取中国货币网债券查询参数", body = ApiResponse<Vec<BondInfoCmQueryItem>>)
        )
    )
)]
pub async fn get_bond_info_cm_query(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_info_cm_query(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国货币网债券信息列表
///
/// GET /api/v1/ak/bond/info_cm
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/info_cm",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取中国货币网债券信息列表", body = ApiResponse<Vec<BondInfoCmItem>>)
        )
    )
)]
pub async fn get_bond_info_cm(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_info_cm(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国银行间市场交易商协会 (NAFMII) 非金融企业债务融资工具注册信息
///
/// GET /api/v1/ak/bond/debt_nafmii
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/debt_nafmii",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取 NAFMII 债务融资工具注册信息", body = ApiResponse<Vec<BondDebtNafmiiItem>>)
        )
    )
)]
pub async fn get_bond_debt_nafmii(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_debt_nafmii(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国货币网单只债券详情信息
///
/// GET /api/v1/ak/bond/info_detail_cm
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/info_detail_cm",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取中国货币网单只债券详情", body = ApiResponse<BondInfoDetailCmItem>)
        )
    )
)]
pub async fn get_bond_info_detail_cm(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_info_detail_cm(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取巨潮资讯债券发行数据
///
/// GET /api/v1/ak/bond/issue_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/issue_cninfo",
        tag = "bond",
        params(
            BondQuery
        ),
        responses(
            (status = 200, description = "成功获取巨潮资讯债券发行数据", body = ApiResponse<Vec<BondIssueCninfoItem>>)
        )
    )
)]
pub async fn get_bond_issue_cninfo(query: web::Query<BondQuery>) -> Result<HttpResponse> {
    match bond::get_bond_issue_cninfo(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
