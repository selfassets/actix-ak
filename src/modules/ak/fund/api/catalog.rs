//! 基金catalog HTTP 处理器

use super::*;

/// 获取天天基金网各公募基金名录
///
/// GET /api/v1/ak/fund/name_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/name_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金名录数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_name_em() -> Result<HttpResponse> {
    match fund::fund_name_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金网基金申购状态和最新净值
///
/// GET /api/v1/ak/fund/purchase_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/purchase_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金申购状态", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_purchase_em() -> Result<HttpResponse> {
    match fund::fund_purchase_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金全量基金经理列表
///
/// GET /api/v1/ak/fund/manager_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/manager_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金经理列表", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_manager_em() -> Result<HttpResponse> {
    match fund::fund_manager_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金历史分红送配数据
///
/// GET /api/v1/ak/fund/fh_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/fh_em",
        tag = "fund",
        params(
            ("year" = Option<String>, Query, description = "年份，如 2023")
        ),
        responses(
            (status = 200, description = "成功获取历史分红送配数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_fh_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let year = query.year.clone().unwrap_or_else(|| "2023".to_string());
    match fund::fund_fh_em(&year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金拆细折算明细数据
///
/// GET /api/v1/ak/fund/cf_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/cf_em",
        tag = "fund",
        params(
            ("year" = Option<String>, Query, description = "年份，如 2023")
        ),
        responses(
            (status = 200, description = "成功获取拆细折算数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_cf_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let year = query.year.clone().unwrap_or_else(|| "2023".to_string());
    match fund::fund_cf_em(&year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金新成立基金全量数据
///
/// GET /api/v1/ak/fund/new_found_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/new_found_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取新成立基金数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_new_found_em() -> Result<HttpResponse> {
    match fund::fund_new_found_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金单只基金概况档案
///
/// GET /api/v1/ak/fund/overview_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/overview_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001")
        ),
        responses(
            (status = 200, description = "成功获取基金概况档案", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_overview_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    match fund::fund_overview_em(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取同花顺单只基金基本信息明细
///
/// GET /api/v1/ak/fund/info_ths
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/info_ths",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001")
        ),
        responses(
            (status = 200, description = "成功获取同花顺基金信息", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_info_ths(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    match fund::fund_info_ths(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取雪球(蛋卷)基金资产配置详细占比分布
///
/// GET /api/v1/ak/fund/individual_detail_hold_xq
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/individual_detail_hold_xq",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001")
        ),
        responses(
            (status = 200, description = "成功获取雪球持仓占比分布", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_individual_detail_hold_xq(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    match fund::fund_individual_detail_hold_xq(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取证券投资基金业协会(AMAC)会员名录信息
///
/// GET /api/v1/ak/fund/amac_member_info
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/amac_member_info",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取中基协会员名录", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_amac_member_info() -> Result<HttpResponse> {
    match fund::amac_member_info().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取证券投资基金业协会(AMAC)私募基金管理人登记公示信息
///
/// GET /api/v1/ak/fund/amac_manager_info
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/amac_manager_info",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取中基协管理人信息", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_amac_manager_info() -> Result<HttpResponse> {
    match fund::amac_manager_info().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金分红公告
///
/// GET /api/v1/ak/fund/announcement_dividend_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/announcement_dividend_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金分红公告", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_announcement_dividend_em() -> Result<HttpResponse> {
    match fund::fund_announcement_dividend_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金定期报告公告
///
/// GET /api/v1/ak/fund/announcement_report_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/announcement_report_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金定期报告公告", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_announcement_report_em() -> Result<HttpResponse> {
    match fund::fund_announcement_report_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金人员变动公告数据
///
/// GET /api/v1/ak/fund/announcement_personnel_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/announcement_personnel_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金人员变动公告", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_announcement_personnel_em() -> Result<HttpResponse> {
    match fund::fund_announcement_personnel_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取同花顺新发基金列表
///
/// GET /api/v1/ak/fund/new_found_ths
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/new_found_ths",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取同花顺新发基金列表", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_new_found_ths() -> Result<HttpResponse> {
    match fund::fund_new_found_ths().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取雪球蛋卷基金单只基金个人基本详细数据
///
/// GET /api/v1/ak/fund/individual_basic_info_xq
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/individual_basic_info_xq",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001")
        ),
        responses(
            (status = 200, description = "成功获取雪球基金基本信息", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_individual_basic_info_xq(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    match fund::fund_individual_basic_info_xq(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金指数型基金排行及基本数据
///
/// GET /api/v1/ak/fund/info_index_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/info_index_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "指数类型，如 沪深指数, 行业主题, 大盘指数"),
            ("indicator" = Option<String>, Query, description = "指数风格，如 被动指数型, 增强指数型")
        ),
        responses(
            (status = 200, description = "成功获取指数型基金列表", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_info_index_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query
        .symbol
        .clone()
        .unwrap_or_else(|| "沪深指数".to_string());
    let indicator = query
        .indicator
        .clone()
        .unwrap_or_else(|| "被动指数型".to_string());
    match fund::fund_info_index_em(&symbol, &indicator).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
