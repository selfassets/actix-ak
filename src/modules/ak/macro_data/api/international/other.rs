//! 其他国际宏观经济接口处理器

use crate::modules::ak::macro_data::service as macro_data;
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

/// 获取澳大利亚失业率数据
///
/// GET /api/v1/ak/macro/australia_unemployment_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/australia_unemployment_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取澳大利亚失业率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_australia_unemployment_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_australia_unemployment_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取黄金 ETF 持仓数据
///
/// GET /api/v1/ak/macro/cons_gold
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/cons_gold",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取黄金 ETF 持仓数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_cons_gold() -> Result<HttpResponse> {
    match macro_data::get_macro_cons_gold().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取白银 ETF 持仓数据
///
/// GET /api/v1/ak/macro/cons_silver
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/cons_silver",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取白银 ETF 持仓数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_cons_silver() -> Result<HttpResponse> {
    match macro_data::get_macro_cons_silver().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 OPEC 月度原油产量数据
///
/// GET /api/v1/ak/macro/cons_opec_month
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/cons_opec_month",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取 OPEC 原油产量数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_cons_opec_month() -> Result<HttpResponse> {
    match macro_data::get_macro_cons_opec_month().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取澳大利亚零售销售月率数据
///
/// GET /api/v1/ak/macro/australia_retail_rate_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/australia_retail_rate_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取澳大利亚零售销售数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_australia_retail_rate_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_australia_retail_rate_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取澳大利亚 PPI 季率数据
///
/// GET /api/v1/ak/macro/australia_ppi_quarterly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/australia_ppi_quarterly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取澳大利亚 PPI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_australia_ppi_quarterly() -> Result<HttpResponse> {
    match macro_data::get_macro_australia_ppi_quarterly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大失业率数据
///
/// GET /api/v1/ak/macro/canada_unemployment_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_unemployment_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大失业率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_unemployment_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_unemployment_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取日本 CPI 年率数据
///
/// GET /api/v1/ak/macro/japan_cpi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/japan_cpi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取日本 CPI 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_japan_cpi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_japan_cpi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大 CPI 年率数据
///
/// GET /api/v1/ak/macro/canada_cpi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_cpi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大 CPI 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_cpi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_cpi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取澳大利亚 CPI 季率数据
///
/// GET /api/v1/ak/macro/australia_cpi_quarterly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/australia_cpi_quarterly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取澳大利亚 CPI 季率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_australia_cpi_quarterly() -> Result<HttpResponse> {
    match macro_data::get_macro_australia_cpi_quarterly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取日本央行核心 CPI 年率数据
///
/// GET /api/v1/ak/macro/japan_core_cpi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/japan_core_cpi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取日本核心 CPI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_japan_core_cpi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_japan_core_cpi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取同花顺股票筹资数据
///
/// GET /api/v1/ak/macro/stock_finance
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/stock_finance",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取同花顺股票筹资数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_stock_finance() -> Result<HttpResponse> {
    match macro_data::get_macro_stock_finance().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大零售销售月率数据
///
/// GET /api/v1/ak/macro/canada_retail_rate_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_retail_rate_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大零售销售月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_retail_rate_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_retail_rate_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大贸易帐数据
///
/// GET /api/v1/ak/macro/canada_trade
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_trade",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大贸易帐数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_trade() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_trade().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大新屋指数数据
///
/// GET /api/v1/ak/macro/canada_new_house_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_new_house_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大新屋指数数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_new_house_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_new_house_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大央行其他小类利率数据
///
/// GET /api/v1/ak/macro/canada_bank_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_bank_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大其他央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_bank_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_bank_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大核心 CPI 年率数据
///
/// GET /api/v1/ak/macro/canada_core_cpi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_core_cpi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大核心 CPI 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_core_cpi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_core_cpi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大核心 CPI 月率数据
///
/// GET /api/v1/ak/macro/canada_core_cpi_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_core_cpi_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大核心 CPI 月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_core_cpi_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_core_cpi_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大 CPI 月率数据
///
/// GET /api/v1/ak/macro/canada_cpi_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/canada_cpi_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大 CPI 月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_canada_cpi_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_canada_cpi_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取华尔街见闻宏观经济日历
///
/// GET /api/v1/ak/macro/info_ws
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/info_ws",
        tag = "macro",
        params(
            ("date" = Option<String>, Query, description = "要查询的日期，如 20240514 等")
        ),
        responses(
            (status = 200, description = "成功获取宏观经济日历数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_info_ws(
    query: web::Query<crate::modules::ak::energy::dto::EnergyOilQuery>,
) -> Result<HttpResponse> {
    let date = query.date.clone().unwrap_or_else(|| "20240514".to_string());
    match macro_data::get_macro_info_ws(&date).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
