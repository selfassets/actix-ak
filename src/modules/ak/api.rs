//! AkShare (AK) 请求处理器
//!
//! 提供 AK 模块相关的 HTTP 端点

use super::dto::{EpuIndexQuery, FredQuery, OmanRvQuery, OmanRvShortQuery, RlabRvQuery};
use super::service as ak;
use super::{
    alternative, bank, bond, cal, calendar, crypto, currency, energy, forex, fortune, fund,
    futures, futures_settle, fx, index, interest_rate, macro_cnbs, macro_data, migration, option,
    research, spot, stock,
};
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

/// 获取 AK 模块元数据与信息
///
/// GET /api/v1/ak/info
/// 返回 AK 接口服务的服务信息与分类
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/info",
        tag = "ak",
        responses(
            (status = 200, description = "成功获取 AK 信息", body = ApiResponse<crate::modules::ak::dto::AkInfo>)
        )
    )
)]
pub async fn get_info() -> Result<HttpResponse> {
    match ak::get_ak_info().await {
        Ok(info) => Ok(HttpResponse::Ok().json(ApiResponse::success(info))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取经济政策不确定性指数（EPU Index）
///
/// GET /api/v1/ak/article_epu_index
/// 可传入 symbol 参数（例如 China, USA, Hong Kong 等，默认为 China）
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/article_epu_index",
        tag = "ak",
        params(
            EpuIndexQuery
        ),
        responses(
            (status = 200, description = "成功获取经济政策不确定性指数数据", body = ApiResponse<Vec<crate::modules::ak::dto::EpuIndexItem>>)
        )
    )
)]
pub async fn get_article_epu_index(query: web::Query<EpuIndexQuery>) -> Result<HttpResponse> {
    match ak::get_article_epu_index(query.symbol.clone()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美联储 FRED-MD (月度) 宏观经济数据
///
/// GET /api/v1/ak/fred_md
/// 可传入 date 参数（例如 "2020-01", "2023-03"，默认为 "2020-01"）
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fred_md",
        tag = "ak",
        params(
            FredQuery
        ),
        responses(
            (status = 200, description = "成功获取 FRED-MD 月度数据", body = ApiResponse<Vec<crate::modules::ak::dto::FredItem>>)
        )
    )
)]
pub async fn get_fred_md(query: web::Query<FredQuery>) -> Result<HttpResponse> {
    match ak::fred_md(query.date.clone()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取美联储 FRED-QD (季度) 宏观经济数据
///
/// GET /api/v1/ak/fred_qd
/// 可传入 date 参数（例如 "2020-01", "2023-03"，默认为 "2020-01"）
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/fred_qd",
        tag = "ak",
        params(
            FredQuery
        ),
        responses(
            (status = 200, description = "成功获取 FRED-QD 季度数据", body = ApiResponse<Vec<crate::modules::ak::dto::FredItem>>)
        )
    )
)]
pub async fn get_fred_qd(query: web::Query<FredQuery>) -> Result<HttpResponse> {
    match ak::fred_qd(query.date.clone()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 Oxford-Man 研究所 Realized Volatility 数据
///
/// GET /api/v1/ak/article_oman_rv
/// 可传入 symbol, index 参数
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/article_oman_rv",
        tag = "ak",
        params(
            OmanRvQuery
        ),
        responses(
            (status = 200, description = "成功获取 Oxford-Man 实际波动率数据", body = ApiResponse<Vec<crate::modules::ak::dto::VolatilityItem>>)
        )
    )
)]
pub async fn get_article_oman_rv(query: web::Query<OmanRvQuery>) -> Result<HttpResponse> {
    match ak::article_oman_rv(query.symbol.clone(), query.index.clone()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取 Oxford-Man 研究所 Realized Volatility 简易数据
///
/// GET /api/v1/ak/article_oman_rv_short
/// 可传入 symbol 参数
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/article_oman_rv_short",
        tag = "ak",
        params(
            OmanRvShortQuery
        ),
        responses(
            (status = 200, description = "成功获取 Oxford-Man 简易实际波动率数据", body = ApiResponse<Vec<crate::modules::ak::dto::VolatilityItem>>)
        )
    )
)]
pub async fn get_article_oman_rv_short(
    query: web::Query<OmanRvShortQuery>,
) -> Result<HttpResponse> {
    match ak::article_oman_rv_short(query.symbol.clone()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取修大成主页 Risk Lab - Realized Volatility 数据
///
/// GET /api/v1/ak/article_rlab_rv
/// 可传入 symbol 参数（默认 "39693"）
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/article_rlab_rv",
        tag = "ak",
        params(
            RlabRvQuery
        ),
        responses(
            (status = 200, description = "成功获取 Risk Lab 实际波动率数据", body = ApiResponse<Vec<crate::modules::ak::dto::VolatilityItem>>)
        )
    )
)]
pub async fn get_article_rlab_rv(query: web::Query<RlabRvQuery>) -> Result<HttpResponse> {
    match ak::article_rlab_rv(query.symbol.clone()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 配置 AK、股票与期货业务路由
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/ak")
            .configure(stock::api::config)
            .configure(futures::api::config)
            .route("/info", web::get().to(get_info))
            .route("/article_epu_index", web::get().to(get_article_epu_index))
            .route("/fred_md", web::get().to(get_fred_md))
            .route("/fred_qd", web::get().to(get_fred_qd))
            .route("/article_oman_rv", web::get().to(get_article_oman_rv))
            .route(
                "/article_oman_rv_short",
                web::get().to(get_article_oman_rv_short),
            )
            .route("/article_rlab_rv", web::get().to(get_article_rlab_rv))
            .configure(bank::api::config)
            .configure(bond::api::config)
            .configure(currency::api::config)
            .configure(cal::api::config)
            .configure(calendar::api::config)
            .configure(interest_rate::api::config)
            .configure(crypto::api::config)
            .configure(energy::api::config)
            .configure(forex::api::config)
            .configure(fx::api::config)
            .configure(index::api::config)
            .configure(fortune::api::config)
            .configure(fund::api::config)
            .configure(futures_settle::api::config)
            .configure(macro_cnbs::api::config)
            .configure(migration::api::config)
            .configure(macro_data::api::config)
            .configure(option::api::config)
            .configure(research::api::config)
            .configure(spot::api::config)
            .configure(alternative::api::config),
    );
}
