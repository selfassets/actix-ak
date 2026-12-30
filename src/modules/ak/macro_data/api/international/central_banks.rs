//! 国际央行利率接口处理器

use crate::modules::ak::macro_data::service as macro_data;
use crate::shared::dto::ApiResponse;
use actix_web::{HttpResponse, Result};

/// 获取欧洲央行基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_euro_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_euro_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧洲央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_euro_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_euro_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取日本央行基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_japan_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_japan_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取日本央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_japan_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_japan_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取新西兰联储基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_newzealand_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_newzealand_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取新西兰央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_newzealand_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_newzealand_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取瑞士央行基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_switzerland_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_switzerland_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取瑞士央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_switzerland_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_switzerland_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国央行基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_english_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_english_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_english_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_english_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取澳洲联储基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_australia_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_australia_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取澳洲联储利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_australia_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_australia_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取俄罗斯央行基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_russia_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_russia_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取俄罗斯央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_russia_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_russia_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取印度央行基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_india_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_india_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取印度央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_india_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_india_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取巴西央行基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_brazil_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_brazil_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取巴西央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_brazil_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_brazil_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取加拿大央行利率决议数据
///
/// GET /api/v1/ak/macro/bank_canada_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_canada_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取加拿大央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_canada_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_canada_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
