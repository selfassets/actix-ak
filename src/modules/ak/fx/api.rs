use crate::modules::ak::fx::{dto::FxQuery, service as fx};
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

fn reply(data: Result<Vec<serde_json::Value>, String>) -> Result<HttpResponse> {
    match data {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/spot_quote", tag = "fx", responses((status = 200, description = "人民币外汇即期报价"))))]
pub async fn spot_quote() -> Result<HttpResponse> {
    reply(fx::fx_spot_quote().await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/swap_quote", tag = "fx", responses((status = 200, description = "人民币外汇远掉报价"))))]
pub async fn swap_quote() -> Result<HttpResponse> {
    reply(fx::fx_swap_quote().await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/pair_quote", tag = "fx", responses((status = 200, description = "外币对即期报价"))))]
pub async fn pair_quote() -> Result<HttpResponse> {
    reply(fx::fx_pair_quote().await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/c_swap_cm", tag = "fx", responses((status = 200, description = "外汇掉期 C-Swap 定盘曲线"))))]
pub async fn c_swap_cm() -> Result<HttpResponse> {
    reply(fx::fx_c_swap_cm().await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/realtime_em", tag = "fx", responses((status = 200, description = "东方财富外汇实时行情"))))]
pub async fn realtime_em() -> Result<HttpResponse> {
    reply(fx::fx_realtime_em().await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/hist_em", tag = "fx", params(FxQuery), responses((status = 200, description = "东方财富外汇历史行情"))))]
pub async fn hist_em(query: web::Query<FxQuery>) -> Result<HttpResponse> {
    reply(fx::fx_hist_em(query.symbol.as_deref().unwrap_or("USDCNH")).await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/boc_rate_sina", tag = "fx", params(FxQuery), responses((status = 200, description = "新浪中行人民币牌价历史"))))]
pub async fn boc_rate_sina(query: web::Query<FxQuery>) -> Result<HttpResponse> {
    reply(
        fx::fx_boc_rate_sina(
            query.symbol.as_deref().unwrap_or("美元"),
            query.start_date.as_deref().unwrap_or("20230304"),
            query.end_date.as_deref().unwrap_or("20231110"),
        )
        .await,
    )
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/central_parity_safe", tag = "fx", params(FxQuery), responses((status = 200, description = "SAFE 人民币汇率中间价"))))]
pub async fn central_parity_safe(query: web::Query<FxQuery>) -> Result<HttpResponse> {
    reply(
        fx::fx_central_parity_safe(
            query.start_date.as_deref().unwrap_or("20230101"),
            query.end_date.as_deref().unwrap_or("20261230"),
        )
        .await,
    )
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/sentiment_js", tag = "fx", params(FxQuery), responses((status = 200, description = "金十外汇投机情绪"))))]
pub async fn sentiment_js(query: web::Query<FxQuery>) -> Result<HttpResponse> {
    reply(
        fx::fx_sentiment(
            query.start_date.as_deref().unwrap_or(""),
            query.end_date.as_deref().unwrap_or(""),
        )
        .await,
    )
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/pair_map_investing", tag = "fx", params(FxQuery), responses((status = 200, description = "Investing 指定币种货币对"))))]
pub async fn pair_map_investing(query: web::Query<FxQuery>) -> Result<HttpResponse> {
    reply(fx::fx_pair_map_investing(query.symbol.as_deref().unwrap_or("美元")).await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/fx/quote_baidu", tag = "fx", params(FxQuery), responses((status = 200, description = "百度股市通外汇榜单"))))]
pub async fn quote_baidu(query: web::Query<FxQuery>) -> Result<HttpResponse> {
    reply(
        fx::fx_quote_baidu(
            query.symbol.as_deref().unwrap_or("人民币"),
            query.token.as_deref().unwrap_or(""),
        )
        .await,
    )
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/fx")
            .route("/spot_quote", web::get().to(spot_quote))
            .route("/swap_quote", web::get().to(swap_quote))
            .route("/pair_quote", web::get().to(pair_quote))
            .route("/c_swap_cm", web::get().to(c_swap_cm))
            .route("/realtime_em", web::get().to(realtime_em))
            .route("/hist_em", web::get().to(hist_em))
            .route("/boc_rate_sina", web::get().to(boc_rate_sina))
            .route("/central_parity_safe", web::get().to(central_parity_safe))
            .route("/sentiment_js", web::get().to(sentiment_js))
            .route("/pair_map_investing", web::get().to(pair_map_investing))
            .route("/quote_baidu", web::get().to(quote_baidu)),
    );
}
