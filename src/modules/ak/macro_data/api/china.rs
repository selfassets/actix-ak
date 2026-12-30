//! 中国宏观经济接口处理器

use crate::modules::ak::macro_data::service as macro_data;
use crate::shared::dto::ApiResponse;
use actix_web::{HttpResponse, Result};

/// 获取中国 GDP 年率/季率数据
///
/// GET /api/v1/ak/macro/china_gdp
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_gdp",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 GDP 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_gdp() -> Result<HttpResponse> {
    match macro_data::get_macro_china_gdp().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国 CPI 居民消费价格指数数据
///
/// GET /api/v1/ak/macro/china_cpi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_cpi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 CPI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_cpi() -> Result<HttpResponse> {
    match macro_data::get_macro_china_cpi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国 PPI 工业生产者出厂价格指数数据
///
/// GET /api/v1/ak/macro/china_ppi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_ppi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 PPI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_ppi() -> Result<HttpResponse> {
    match macro_data::get_macro_china_ppi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国官方 PMI 采购经理人指数数据
///
/// GET /api/v1/ak/macro/china_pmi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_pmi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_pmi() -> Result<HttpResponse> {
    match macro_data::get_macro_china_pmi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国社会融资规模增量及数据
///
/// GET /api/v1/ak/macro/china_shrzgm
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_shrzgm",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国社会融资规模数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_shrzgm() -> Result<HttpResponse> {
    match macro_data::get_macro_china_shrzgm().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国 M2 货币供应量数据
///
/// GET /api/v1/ak/macro/china_m2
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_m2",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 M2 货币供应量", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_m2() -> Result<HttpResponse> {
    match macro_data::get_macro_china_m2().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国 LPR 贷款市场报价利率历史数据
///
/// GET /api/v1/ak/macro/china_lpr
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_lpr",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 LPR 利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_lpr() -> Result<HttpResponse> {
    match macro_data::get_macro_china_lpr().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国央行基准利率决议数据
///
/// GET /api/v1/ak/macro/bank_china_interest_rate
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/bank_china_interest_rate",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国央行利率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_bank_china_interest_rate() -> Result<HttpResponse> {
    match macro_data::get_macro_bank_china_interest_rate().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国出口年率数据
///
/// GET /api/v1/ak/macro/china_exports_yoy
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_exports_yoy",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国出口年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_exports_yoy() -> Result<HttpResponse> {
    match macro_data::get_macro_china_exports_yoy().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国进口年率数据
///
/// GET /api/v1/ak/macro/china_imports_yoy
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_imports_yoy",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国进口年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_imports_yoy() -> Result<HttpResponse> {
    match macro_data::get_macro_china_imports_yoy().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国贸易帐数据
///
/// GET /api/v1/ak/macro/china_trade_balance
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_trade_balance",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国贸易帐数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_trade_balance() -> Result<HttpResponse> {
    match macro_data::get_macro_china_trade_balance().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国工业增加值年率数据
///
/// GET /api/v1/ak/macro/china_industrial_production_yoy
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_industrial_production_yoy",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国工业增加值数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_industrial_production_yoy() -> Result<HttpResponse> {
    match macro_data::get_macro_china_industrial_production_yoy().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国财新制造业 PMI 数据
///
/// GET /api/v1/ak/macro/china_cx_pmi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_cx_pmi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国财新 PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_cx_pmi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_china_cx_pmi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国财新服务业 PMI 数据
///
/// GET /api/v1/ak/macro/china_cx_services_pmi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_cx_services_pmi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国财新服务业 PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_cx_services_pmi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_china_cx_services_pmi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国官方非制造业 PMI 数据
///
/// GET /api/v1/ak/macro/china_non_man_pmi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_non_man_pmi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国官方非制造业 PMI 数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_non_man_pmi() -> Result<HttpResponse> {
    match macro_data::get_macro_china_non_man_pmi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国外汇储备数据
///
/// GET /api/v1/ak/macro/china_fx_reserves_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_fx_reserves_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国外汇储备数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_fx_reserves_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_china_fx_reserves_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国城镇调查失业率数据
///
/// GET /api/v1/ak/macro/china_urban_unemployment
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_urban_unemployment",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国城镇失业率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_urban_unemployment() -> Result<HttpResponse> {
    match macro_data::get_macro_china_urban_unemployment().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国社会消费品零售总额年率数据
///
/// GET /api/v1/ak/macro/china_consumer_goods_retail
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_consumer_goods_retail",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国社零消费数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_consumer_goods_retail() -> Result<HttpResponse> {
    match macro_data::get_macro_china_consumer_goods_retail().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国 CPI 月率数据
///
/// GET /api/v1/ak/macro/china_cpi_monthly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_cpi_monthly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 CPI 月率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_cpi_monthly() -> Result<HttpResponse> {
    match macro_data::get_macro_china_cpi_monthly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国 PPI 年率数据
///
/// GET /api/v1/ak/macro/china_ppi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_ppi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 PPI 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_ppi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_china_ppi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国官方制造业 PMI 年度数据
///
/// GET /api/v1/ak/macro/china_pmi_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_pmi_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国官方 PMI 年度数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_pmi_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_china_pmi_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国 M2 货币供应年率数据
///
/// GET /api/v1/ak/macro/china_m2_yearly
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_m2_yearly",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国 M2 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_m2_yearly() -> Result<HttpResponse> {
    match macro_data::get_macro_china_m2_yearly().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取香港 CPI 年率数据
///
/// GET /api/v1/ak/macro/china_hk_cpi
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_hk_cpi",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取香港 CPI 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_hk_cpi() -> Result<HttpResponse> {
    match macro_data::get_macro_china_hk_cpi().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取香港失业率数据
///
/// GET /api/v1/ak/macro/china_hk_rate_of_unemployment
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_hk_rate_of_unemployment",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取香港失业率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_hk_rate_of_unemployment() -> Result<HttpResponse> {
    match macro_data::get_macro_china_hk_rate_of_unemployment().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取香港 GDP 年率数据
///
/// GET /api/v1/ak/macro/china_hk_gbp
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_hk_gbp",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取香港 GDP 年率数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_hk_gbp() -> Result<HttpResponse> {
    match macro_data::get_macro_china_hk_gbp().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取香港贸易帐数据
///
/// GET /api/v1/ak/macro/china_hk_trade_diff_ratio
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_hk_trade_diff_ratio",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取香港贸易帐数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_hk_trade_diff_ratio() -> Result<HttpResponse> {
    match macro_data::get_macro_china_hk_trade_diff_ratio().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国城镇固定资产投资数据(东方财富)
///
/// GET /api/v1/ak/macro/china_gdzctz
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_gdzctz",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国固定资产投资数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_gdzctz() -> Result<HttpResponse> {
    match macro_data::get_macro_china_gdzctz().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国海关进出口状况数据
///
/// GET /api/v1/ak/macro/china_hgjck
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_hgjck",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国海关进出口数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_hgjck() -> Result<HttpResponse> {
    match macro_data::get_macro_china_hgjck().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国财政收入数据
///
/// GET /api/v1/ak/macro/china_czsr
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_czsr",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国财政收入数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_czsr() -> Result<HttpResponse> {
    match macro_data::get_macro_china_czsr().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国外汇信贷数据
///
/// GET /api/v1/ak/macro/china_whxd
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_whxd",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国外汇信贷数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_whxd() -> Result<HttpResponse> {
    match macro_data::get_macro_china_whxd().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国消费者信心指数数据
///
/// GET /api/v1/ak/macro/china_xfzxx
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_xfzxx",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国消费者信心数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_xfzxx() -> Result<HttpResponse> {
    match macro_data::get_macro_china_xfzxx().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取中国存款准备金率数据
///
/// GET /api/v1/ak/macro/china_reserve_requirement_ratio
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_reserve_requirement_ratio",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取中国存款准备金数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_reserve_requirement_ratio() -> Result<HttpResponse> {
    match macro_data::get_macro_china_reserve_requirement_ratio().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取香港楼宇买卖交易件数数据
///
/// GET /api/v1/ak/macro/china_hk_building_volume
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_hk_building_volume",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取香港楼宇买卖交易件数数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_hk_building_volume() -> Result<HttpResponse> {
    match macro_data::get_macro_china_hk_building_volume().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取香港楼宇买卖交易金额数据
///
/// GET /api/v1/ak/macro/china_hk_building_amount
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/china_hk_building_amount",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取香港楼宇买卖交易金额数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_china_hk_building_amount() -> Result<HttpResponse> {
    match macro_data::get_macro_china_hk_building_amount().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取同花顺新增人民币贷款数据
///
/// GET /api/v1/ak/macro/rmb_loan
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/rmb_loan",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取新增人民币贷款数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_rmb_loan() -> Result<HttpResponse> {
    match macro_data::get_macro_rmb_loan().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取同花顺人民币存款余额数据
///
/// GET /api/v1/ak/macro/rmb_deposit
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/macro/rmb_deposit",
        tag = "macro",
        responses(
            (status = 200, description = "成功获取人民币存款余额数据", body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
        )
    )
)]
pub async fn get_macro_rmb_deposit() -> Result<HttpResponse> {
    match macro_data::get_macro_rmb_deposit().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}
