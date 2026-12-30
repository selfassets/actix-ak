//! 基金portfolio HTTP 处理器

use super::*;

/// 获取天天基金单只基金历年持仓股票明细
///
/// GET /api/v1/ak/fund/portfolio_hold_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/portfolio_hold_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001"),
            ("year" = Option<String>, Query, description = "年份，如 2023")
        ),
        responses(
            (status = 200, description = "成功获取基金持仓股票明细", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_portfolio_hold_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    let year = query.year.clone().unwrap_or_else(|| "2023".to_string());
    match fund::fund_portfolio_hold_em(&symbol, &year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金持有人机构与个人占比结构
///
/// GET /api/v1/ak/fund/hold_structure_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/hold_structure_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取持有人结构数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_hold_structure_em() -> Result<HttpResponse> {
    match fund::fund_hold_structure_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取巨潮资讯基金定期报告行业配置明细
///
/// GET /api/v1/ak/fund/report_industry_allocation_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/report_industry_allocation_cninfo",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取巨潮基金行业配置", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_report_industry_allocation_cninfo() -> Result<HttpResponse> {
    match fund::fund_report_industry_allocation_cninfo().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金单只基金历年持仓重大变动明细
///
/// GET /api/v1/ak/fund/portfolio_change_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/portfolio_change_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001"),
            ("year" = Option<String>, Query, description = "年份，如 2023")
        ),
        responses(
            (status = 200, description = "成功获取持仓重大变动数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_portfolio_change_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    let year = query.year.clone().unwrap_or_else(|| "2023".to_string());
    match fund::fund_portfolio_change_em(&symbol, &year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取巨潮资讯基金定期报告资产配置明细
///
/// GET /api/v1/ak/fund/report_asset_allocation_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/report_asset_allocation_cninfo",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取巨潮基金资产配置", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_report_asset_allocation_cninfo() -> Result<HttpResponse> {
    match fund::fund_report_asset_allocation_cninfo().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取巨潮资讯基金定期报告股票持仓明细
///
/// GET /api/v1/ak/fund/report_stock_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/report_stock_cninfo",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取巨潮股票持仓明细", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_report_stock_cninfo() -> Result<HttpResponse> {
    match fund::fund_report_stock_cninfo().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取股票型基金仓位测算数据
///
/// GET /api/v1/ak/fund/stock_position_lg
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/stock_position_lg",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金仓位测算数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_stock_position_lg() -> Result<HttpResponse> {
    match fund::fund_stock_position_lg().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取混合型基金仓位测算数据
///
/// GET /api/v1/ak/fund/balance_position_lg
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/balance_position_lg",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取混合型基金仓位测算数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_balance_position_lg() -> Result<HttpResponse> {
    match fund::fund_balance_position_lg().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取灵活配置型基金仓位测算数据
///
/// GET /api/v1/ak/fund/linghuo_position_lg
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/linghuo_position_lg",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取灵活配置型基金仓位测算数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_linghuo_position_lg() -> Result<HttpResponse> {
    match fund::fund_linghuo_position_lg().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金单只基金持仓债券明细
///
/// GET /api/v1/ak/fund/portfolio_bond_hold_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/portfolio_bond_hold_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001"),
            ("year" = Option<String>, Query, description = "年份，如 2023")
        ),
        responses(
            (status = 200, description = "成功获取持仓债券明细", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_portfolio_bond_hold_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    let year = query.year.clone().unwrap_or_else(|| "2023".to_string());
    match fund::fund_portfolio_bond_hold_em(&symbol, &year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金单只基金行业配置明细
///
/// GET /api/v1/ak/fund/portfolio_industry_allocation_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/portfolio_industry_allocation_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001")
        ),
        responses(
            (status = 200, description = "成功获取行业配置明细", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_portfolio_industry_allocation_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    match fund::fund_portfolio_industry_allocation_em(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
