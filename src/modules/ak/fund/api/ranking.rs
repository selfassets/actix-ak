//! 基金ranking HTTP 处理器

use super::*;

/// 获取天天基金开放式基金业绩排行
///
/// GET /api/v1/ak/fund/open_fund_rank_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/open_fund_rank_em",
        tag = "fund",
        params(crate::modules::ak::fund::dto::FundQuery),
        responses(
            (status = 200, description = "成功获取开放式基金排行", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_open_fund_rank_em(
    query: web::Query<crate::modules::ak::fund::dto::FundQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "all".to_string());
    match fund::fund_open_fund_rank_em(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金全量基金评级数据
///
/// GET /api/v1/ak/fund/rating_all
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/rating_all",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取全量基金评级数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_rating_all() -> Result<HttpResponse> {
    match fund::fund_rating_all().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金分红排行榜
///
/// GET /api/v1/ak/fund/fh_rank_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/fh_rank_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取分红排行榜", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_fh_rank_em() -> Result<HttpResponse> {
    match fund::fund_fh_rank_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取东方财富场内交易型基金业绩排行
///
/// GET /api/v1/ak/fund/exchange_rank_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/exchange_rank_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取场内基金排行", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_exchange_rank_em() -> Result<HttpResponse> {
    match fund::fund_exchange_rank_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取雪球(蛋卷)基金历史业绩表现数据
///
/// GET /api/v1/ak/fund/individual_achievement_xq
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/individual_achievement_xq",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001")
        ),
        responses(
            (status = 200, description = "成功获取雪球基金业绩表现", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_individual_achievement_xq(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    match fund::fund_individual_achievement_xq(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取雪球(蛋卷)基金持有不同天数的历史盈利概率预测
///
/// GET /api/v1/ak/fund/individual_profit_probability_xq
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/individual_profit_probability_xq",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001")
        ),
        responses(
            (status = 200, description = "成功获取雪球盈利概率预测", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_individual_profit_probability_xq(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    match fund::fund_individual_profit_probability_xq(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金货币型基金业绩排行
///
/// GET /api/v1/ak/fund/money_rank_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/money_rank_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取货币型基金排行", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_money_rank_em() -> Result<HttpResponse> {
    match fund::fund_money_rank_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金理财型基金业绩排行
///
/// GET /api/v1/ak/fund/lcx_rank_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/lcx_rank_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取理财型基金排行", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_lcx_rank_em() -> Result<HttpResponse> {
    match fund::fund_lcx_rank_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金香港基金业绩排行
///
/// GET /api/v1/ak/fund/hk_rank_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/hk_rank_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取香港基金排行", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_hk_rank_em() -> Result<HttpResponse> {
    match fund::fund_hk_rank_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金网上海证券基金评级数据
///
/// GET /api/v1/ak/fund/rating_sh
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/rating_sh",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取上海证券基金评级", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_rating_sh() -> Result<HttpResponse> {
    match fund::fund_rating_sh().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金网招商证券基金评级数据
///
/// GET /api/v1/ak/fund/rating_zs
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/rating_zs",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取招商证券基金评级", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_rating_zs() -> Result<HttpResponse> {
    match fund::fund_rating_zs().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金网济安金信基金评级数据
///
/// GET /api/v1/ak/fund/rating_ja
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/rating_ja",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取济安金信基金评级", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_rating_ja() -> Result<HttpResponse> {
    match fund::fund_rating_ja().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取雪球(蛋卷)基金个人分析与诊断报告
///
/// GET /api/v1/ak/fund/individual_analysis_xq
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/individual_analysis_xq",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 000001")
        ),
        responses(
            (status = 200, description = "成功获取雪球基金分析报告", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_individual_analysis_xq(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "000001".to_string());
    match fund::fund_individual_analysis_xq(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
