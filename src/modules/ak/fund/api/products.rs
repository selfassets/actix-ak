//! 基金products HTTP 处理器

use super::*;

/// 获取东方财富全量 ETF 场内实时行情
///
/// GET /api/v1/ak/fund/etf_spot_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/etf_spot_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取 ETF 实时行情", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_etf_spot_em() -> Result<HttpResponse> {
    match fund::fund_etf_spot_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取东方财富全量 LOF 实时行情
///
/// GET /api/v1/ak/fund/lof_spot_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/lof_spot_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取 LOF 实时行情", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_lof_spot_em() -> Result<HttpResponse> {
    match fund::fund_lof_spot_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新浪财经封闭式基金规模数据
///
/// GET /api/v1/ak/fund/scale_close_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/scale_close_sina",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取封闭式基金规模", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_scale_close_sina() -> Result<HttpResponse> {
    match fund::fund_scale_close_sina().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取基金公司管理规模排名
///
/// GET /api/v1/ak/fund/aum_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/aum_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金公司管理规模排名", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_aum_em() -> Result<HttpResponse> {
    match fund::fund_aum_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取基金市场管理规模历史走势图
///
/// GET /api/v1/ak/fund/aum_trend_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/aum_trend_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取管理规模历史走势图", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_aum_trend_em() -> Result<HttpResponse> {
    match fund::fund_aum_trend_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金盘中实时估算净值
///
/// GET /api/v1/ak/fund/value_estimation_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/value_estimation_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取天天基金盘中实时估算", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_value_estimation_em() -> Result<HttpResponse> {
    match fund::fund_value_estimation_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金规模变动历史明细
///
/// GET /api/v1/ak/fund/scale_change_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/scale_change_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取基金规模变动数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_scale_change_em() -> Result<HttpResponse> {
    match fund::fund_scale_change_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金单只基金买卖费率与管理运作费用规则
///
/// GET /api/v1/ak/fund/fee_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/fee_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金代码，如 015641")
        ),
        responses(
            (status = 200, description = "成功获取基金费率与规则", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_fee_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "015641".to_string());
    match fund::fund_fee_em(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取东方财富 ETF 历史日线及分钟 K 线行情
///
/// GET /api/v1/ak/fund/etf_hist_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/etf_hist_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "ETF代码，如 510300"),
            ("indicator" = Option<String>, Query, description = "K线周期，如 daily(101), 1, 5, 15, 30, 60")
        ),
        responses(
            (status = 200, description = "成功获取 ETF 历史 K 线", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_etf_hist_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "510300".to_string());
    let period = query
        .indicator
        .clone()
        .unwrap_or_else(|| "daily".to_string());
    match fund::fund_etf_hist_em(&symbol, &period).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取东方财富 LOF 历史日线 K 线行情
///
/// GET /api/v1/ak/fund/lof_hist_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/lof_hist_em",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "LOF代码，如 166009")
        ),
        responses(
            (status = 200, description = "成功获取 LOF 历史 K 线", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_lof_hist_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "166009".to_string());
    match fund::fund_lof_hist_em(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金全量开放式基金每日净值
///
/// GET /api/v1/ak/fund/open_fund_daily_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/open_fund_daily_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取开放式基金每日净值", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_open_fund_daily_em() -> Result<HttpResponse> {
    match fund::fund_open_fund_daily_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取天天基金全量货币型基金每日收益与年化率
///
/// GET /api/v1/ak/fund/money_fund_daily_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/money_fund_daily_em",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取货币型基金每日收益", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_money_fund_daily_em() -> Result<HttpResponse> {
    match fund::fund_money_fund_daily_em().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新浪财经 ETF 分类与实时行情
///
/// GET /api/v1/ak/fund/etf_category_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/etf_category_sina",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "类型，如 股票型, QDII")
        ),
        responses(
            (status = 200, description = "成功获取新浪 ETF 分类行情", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_etf_category_sina(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "股票型".to_string());
    match fund::fund_etf_category_sina(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取上交所 ETF 规模分布
///
/// GET /api/v1/ak/fund/etf_scale_sse
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/etf_scale_sse",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取上交所 ETF 规模", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_etf_scale_sse() -> Result<HttpResponse> {
    match fund::fund_etf_scale_sse().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取深交所 ETF 规模分布
///
/// GET /api/v1/ak/fund/etf_scale_szse
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/etf_scale_szse",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取深交所 ETF 规模", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_etf_scale_szse() -> Result<HttpResponse> {
    match fund::fund_etf_scale_szse().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新浪财经开放式基金规模
///
/// GET /api/v1/ak/fund/scale_open_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/scale_open_sina",
        tag = "fund",
        responses(
            (status = 200, description = "成功获取新浪开放式基金规模", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_scale_open_sina() -> Result<HttpResponse> {
    match fund::fund_scale_open_sina().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取东方财富基金公司历年管理规模排行
///
/// GET /api/v1/ak/fund/aum_hist_em
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/aum_hist_em",
        tag = "fund",
        params(
            ("year" = Option<String>, Query, description = "年份，如 2023")
        ),
        responses(
            (status = 200, description = "成功获取历年管理规模排行", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_aum_hist_em(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let year = query.year.clone().unwrap_or_else(|| "2023".to_string());
    match fund::fund_aum_hist_em(&year).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取同花顺理财各分类(ETF/LOF/QDII等)基金每日净值与实时行情
///
/// GET /api/v1/ak/fund/etf_category_ths
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fund/etf_category_ths",
        tag = "fund",
        params(
            ("symbol" = Option<String>, Query, description = "基金类型，如 ETF, LOF, QDII, 股票型, 债券型")
        ),
        responses(
            (status = 200, description = "成功获取同花顺分类基金行情", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_fund_etf_category_ths(
    query: web::Query<crate::modules::ak::fortune::dto::FortuneRankQuery>,
) -> Result<HttpResponse> {
    let symbol = query.symbol.clone().unwrap_or_else(|| "ETF".to_string());
    match fund::fund_etf_category_ths(&symbol).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
