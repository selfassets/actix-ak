//! 欧洲宏观经济接口处理器

use crate::modules::ak::macro_data::service as macro_data;
use crate::shared::dto::ApiResponse;
use actix_web::{HttpResponse, Result};

/// 获取欧元区 GDP 季率数据
///
/// GET /api/v1/ak/macro/euro_gdp_yoy
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/euro_gdp_yoy",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧元区 GDP 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_euro_gdp_yoy() -> Result<HttpResponse> {
    match macro_data::get_macro_euro_gdp_yoy().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取欧元区 CPI 年率数据
///
/// GET /api/v1/ak/macro/euro_cpi_yoy
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/euro_cpi_yoy",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧元区 CPI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_euro_cpi_yoy() -> Result<HttpResponse> {
    match macro_data::get_macro_euro_cpi_yoy().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取德国 IFO 商业景气指数数据
///
/// GET /api/v1/ak/macro/germany_ifo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/germany_ifo",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取德国 IFO 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_germany_ifo() -> Result<HttpResponse> {
    match macro_data::get_macro_germany_ifo().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国 GDP 季率数据
///
/// GET /api/v1/ak/macro/uk_gdp_quarterly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_gdp_quarterly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国 GDP 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_gdp_quarterly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_gdp_quarterly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取欧元区工业产出月率数据
///
/// GET /api/v1/ak/macro/euro_industrial_production_mom
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/euro_industrial_production_mom",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧元区工业产出数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_euro_industrial_production_mom() -> Result<HttpResponse> {
    match macro_data::get_macro_euro_industrial_production_mom().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取欧元区制造业 PMI 数据
///
/// GET /api/v1/ak/macro/euro_manufacturing_pmi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/euro_manufacturing_pmi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧元区制造业 PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_euro_manufacturing_pmi() -> Result<HttpResponse> {
    match macro_data::get_macro_euro_manufacturing_pmi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取欧元区服务业 PMI 数据
///
/// GET /api/v1/ak/macro/euro_services_pmi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/euro_services_pmi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧元区服务业 PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_euro_services_pmi() -> Result<HttpResponse> {
    match macro_data::get_macro_euro_services_pmi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取欧元区 ZEW 经济景气指数数据
///
/// GET /api/v1/ak/macro/euro_zew_economic_sentiment
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/euro_zew_economic_sentiment",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧元区 ZEW 经济景气指数", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_euro_zew_economic_sentiment() -> Result<HttpResponse> {
    match macro_data::get_macro_euro_zew_economic_sentiment().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取德国 CPI 月率数据
///
/// GET /api/v1/ak/macro/germany_cpi_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/germany_cpi_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取德国 CPI 月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_germany_cpi_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_germany_cpi_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取德国 GDP 季率数据
///
/// GET /api/v1/ak/macro/germany_gdp
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/germany_gdp",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取德国 GDP 季率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_germany_gdp() -> Result<HttpResponse> {
    match macro_data::get_macro_germany_gdp().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国 CPI 月率数据
///
/// GET /api/v1/ak/macro/uk_cpi_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_cpi_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国 CPI 月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_cpi_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_cpi_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国失业率数据
///
/// GET /api/v1/ak/macro/uk_unemployment_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_unemployment_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国失业率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_unemployment_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_unemployment_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取瑞士 CPI 年率数据
///
/// GET /api/v1/ak/macro/swiss_cpi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/swiss_cpi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取瑞士 CPI 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_swiss_cpi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_swiss_cpi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取瑞士 SVME 采购经理人指数数据
///
/// GET /api/v1/ak/macro/swiss_svme
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/swiss_svme",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取瑞士 SVME PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_swiss_svme() -> Result<HttpResponse> {
    match macro_data::get_macro_swiss_svme().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国贸易帐数据
///
/// GET /api/v1/ak/macro/uk_trade
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_trade",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国贸易帐数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_trade() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_trade().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取欧洲存款机制利率数据
///
/// GET /api/v1/ak/macro/euro_deposit_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/euro_deposit_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧洲存款机制利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_euro_deposit_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_euro_deposit_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取欧洲边际贷款利率数据
///
/// GET /api/v1/ak/macro/euro_marginal_lending_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/euro_marginal_lending_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取欧洲边际贷款利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_euro_marginal_lending_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_euro_marginal_lending_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取德国零售销售月率数据
///
/// GET /api/v1/ak/macro/germany_retail_sale_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/germany_retail_sale_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取德国零售销售月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_germany_retail_sale_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_germany_retail_sale_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国零售销售月率数据
///
/// GET /api/v1/ak/macro/uk_retail_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_retail_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国零售销售月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_retail_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_retail_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取瑞士贸易帐数据
///
/// GET /api/v1/ak/macro/swiss_trade
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/swiss_trade",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取瑞士贸易帐数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_swiss_trade() -> Result<HttpResponse> {
    match macro_data::get_macro_swiss_trade().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取德国经调贸易帐数据
///
/// GET /api/v1/ak/macro/germany_trade_adjusted
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/germany_trade_adjusted",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取德国经调贸易帐数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_germany_trade_adjusted() -> Result<HttpResponse> {
    match macro_data::get_macro_germany_trade_adjusted().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取瑞士 GBD 年率数据
///
/// GET /api/v1/ak/macro/swiss_gbd_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/swiss_gbd_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取瑞士 GBD 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_swiss_gbd_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_swiss_gbd_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国 Halifax 房价指数月率数据
///
/// GET /api/v1/ak/macro/uk_halifax_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_halifax_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国 Halifax 房价指数月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_halifax_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_halifax_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国 Halifax 房价指数年率数据
///
/// GET /api/v1/ak/macro/uk_halifax_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_halifax_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国 Halifax 房价指数年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_halifax_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_halifax_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国 Rightmove 房价指数月率数据
///
/// GET /api/v1/ak/macro/uk_rightmove_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_rightmove_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国 Rightmove 房价指数月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_rightmove_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_rightmove_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取德国零售销售年率数据
///
/// GET /api/v1/ak/macro/germany_retail_sale_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/germany_retail_sale_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取德国零售销售年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_germany_retail_sale_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_germany_retail_sale_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国核心 CPI 年率数据
///
/// GET /api/v1/ak/macro/uk_core_cpi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_core_cpi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国核心 CPI 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_core_cpi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_core_cpi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国核心 CPI 月率数据
///
/// GET /api/v1/ak/macro/uk_core_cpi_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_core_cpi_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国核心 CPI 月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_core_cpi_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_core_cpi_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国 CPI 年率数据
///
/// GET /api/v1/ak/macro/uk_cpi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_cpi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国 CPI 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_cpi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_cpi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取德国 GDP 年率数据
///
/// GET /api/v1/ak/macro/germany_gdp_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/germany_gdp_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取德国 GDP 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_germany_gdp_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_germany_gdp_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取英国 Rightmove 房价指数年率数据
///
/// GET /api/v1/ak/macro/uk_rightmove_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/uk_rightmove_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取英国 Rightmove 房价指数年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_uk_rightmove_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_uk_rightmove_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
