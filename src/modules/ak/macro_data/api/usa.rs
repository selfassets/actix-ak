//! 美国宏观经济接口处理器

use crate::modules::ak::macro_data::service as macro_data;
use crate::shared::dto::ApiResponse;
use actix_web::{HttpResponse, Result};

/// 获取美国非农就业人口变动数据
///
/// GET /api/v1/ak/macro/usa_non_farm
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_non_farm",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国非农数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_non_farm() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_non_farm().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国失业率数据
///
/// GET /api/v1/ak/macro/usa_unemployment
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_unemployment",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国失业率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_unemployment() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_unemployment().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 CPI 消费者物价指数数据
///
/// GET /api/v1/ak/macro/usa_cpi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_cpi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 CPI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_cpi() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_cpi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 GDP 增长数据
///
/// GET /api/v1/ak/macro/usa_gdp
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_gdp",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 GDP 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_gdp() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_gdp().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美联储基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_usa_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_usa_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美联储利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_usa_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_usa_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 ADP 就业数据
///
/// GET /api/v1/ak/macro/usa_adp_employment
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_adp_employment",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 ADP 就业数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_adp_employment() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_adp_employment().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国初请失业金数据
///
/// GET /api/v1/ak/macro/usa_initial_jobless
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_initial_jobless",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国初请失业金数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_initial_jobless() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_initial_jobless().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 PPI 生产者物价指数数据
///
/// GET /api/v1/ak/macro/usa_ppi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_ppi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 PPI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_ppi() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_ppi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 ISM 制造业 PMI 数据
///
/// GET /api/v1/ak/macro/usa_ism_pmi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_ism_pmi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 ISM PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_ism_pmi() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_ism_pmi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国零售销售月率数据
///
/// GET /api/v1/ak/macro/usa_retail_sales
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_retail_sales",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国零售销售数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_retail_sales() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_retail_sales().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国工业产出月率数据
///
/// GET /api/v1/ak/macro/usa_industrial_production
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_industrial_production",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国工业产出数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_industrial_production() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_industrial_production().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 CPI 月率数据
///
/// GET /api/v1/ak/macro/usa_cpi_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_cpi_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 CPI 月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_cpi_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_cpi_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国核心 CPI 月率数据
///
/// GET /api/v1/ak/macro/usa_core_cpi_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_core_cpi_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国核心 CPI 月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_core_cpi_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_core_cpi_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国核心 PCE 物价指数数据
///
/// GET /api/v1/ak/macro/usa_core_pce_price
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_core_pce_price",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国核心 PCE 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_core_pce_price() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_core_pce_price().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国贸易帐数据
///
/// GET /api/v1/ak/macro/usa_trade_balance
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_trade_balance",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国贸易帐数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_trade_balance() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_trade_balance().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 API 原油库存数据
///
/// GET /api/v1/ak/macro/usa_api_crude_stock
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_api_crude_stock",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 API 原油库存数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_api_crude_stock() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_api_crude_stock().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 Markit 制造业 PMI 数据
///
/// GET /api/v1/ak/macro/usa_pmi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_pmi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 Markit PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_pmi() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_pmi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 ISM 非制造业 PMI 数据
///
/// GET /api/v1/ak/macro/usa_ism_non_pmi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_ism_non_pmi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 ISM 非制造业 PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_ism_non_pmi() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_ism_non_pmi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国新屋开工总数年化数据
///
/// GET /api/v1/ak/macro/usa_house_starts
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_house_starts",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国新屋开工数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_house_starts() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_house_starts().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国新屋销售总数年化数据
///
/// GET /api/v1/ak/macro/usa_new_home_sales
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_new_home_sales",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国新屋销售数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_new_home_sales() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_new_home_sales().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国营建许可总数数据
///
/// GET /api/v1/ak/macro/usa_building_permits
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_building_permits",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国营建许可数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_building_permits() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_building_permits().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国谘商会消费者信心指数数据
///
/// GET /api/v1/ak/macro/usa_cb_consumer_confidence
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_cb_consumer_confidence",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 CB 消费者信心数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_cb_consumer_confidence() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_cb_consumer_confidence().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国密歇根大学消费者信心指数数据
///
/// GET /api/v1/ak/macro/usa_michigan_consumer_sentiment
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_michigan_consumer_sentiment",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国密歇根消费者信心数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_michigan_consumer_sentiment() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_michigan_consumer_sentiment().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国成屋签约销售指数数据
///
/// GET /api/v1/ak/macro/usa_pending_home_sales
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_pending_home_sales",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国成屋签约销售数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_pending_home_sales() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_pending_home_sales().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国成屋销售总数年化数据
///
/// GET /api/v1/ak/macro/usa_exist_home_sales
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_exist_home_sales",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国成屋销售数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_exist_home_sales() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_exist_home_sales().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国商业库存月率数据
///
/// GET /api/v1/ak/macro/usa_business_inventories
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_business_inventories",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国商业库存数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_business_inventories() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_business_inventories().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国工厂订单月率数据
///
/// GET /api/v1/ak/macro/usa_factory_orders
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_factory_orders",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国工厂订单数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_factory_orders() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_factory_orders().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国耐用品订单月率数据
///
/// GET /api/v1/ak/macro/usa_durable_goods_orders
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_durable_goods_orders",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国耐用品订单数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_durable_goods_orders() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_durable_goods_orders().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国个人支出月率数据
///
/// GET /api/v1/ak/macro/usa_personal_spending
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_personal_spending",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国个人支出数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_personal_spending() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_personal_spending().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取贝克休斯美国钻井总数数据
///
/// GET /api/v1/ak/macro/usa_rig_count
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_rig_count",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国钻井总数数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_rig_count() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_rig_count().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美国 EIA 原油库存变化率数据
///
/// GET /api/v1/ak/macro/usa_eia_crude_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/usa_eia_crude_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取美国 EIA 原油变化率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_usa_eia_crude_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_usa_eia_crude_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
