//! 拆借利率与利率数据 HTTP 处理器

use crate::modules::ak::interest_rate::dto::{
    InterbankRateQuery, InterestRateDateQuery, InterestRateSymbolQuery,
};
use crate::modules::ak::interest_rate::service as interest_rate;
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

fn json_response(
    data: std::result::Result<Vec<serde_json::Value>, String>,
) -> Result<HttpResponse> {
    match data {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// 获取银行间同业拆借利率历史数据
///
/// GET /api/v1/ak/interest_rate/rate_interbank
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/interest_rate/rate_interbank",
        tag = "interest_rate",
        params(
            InterbankRateQuery
        ),
        responses(
            (status = 200, description = "成功获取银行间拆借利率数据", body = ApiResponse<Vec<crate::modules::ak::interest_rate::dto::InterbankRateItem>>)
        )
    )
)]
pub async fn get_rate_interbank(query: web::Query<InterbankRateQuery>) -> Result<HttpResponse> {
    match interest_rate::get_rate_interbank(query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/interest_rate/swap_cm", tag = "interest_rate", params(InterestRateDateQuery), responses((status = 200, description = "FR007 利率互换曲线历史数据"))))]
pub async fn get_interest_rate_swap_cm(
    query: web::Query<InterestRateDateQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    json_response(
        interest_rate::interest_rate_swap_cm(
            query.start_date.as_deref().unwrap_or("20261101"),
            query.end_date.as_deref().unwrap_or("20261113"),
        )
        .await,
    )
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/interest_rate/repo_query_cm", tag = "interest_rate", params(InterestRateSymbolQuery), responses((status = 200, description = "回购定盘利率历史数据"))))]
pub async fn get_interest_rate_repo_query_cm(
    query: web::Query<InterestRateSymbolQuery>,
) -> Result<HttpResponse> {
    json_response(
        interest_rate::interest_rate_repo_query_cm(
            query.symbol.as_deref().unwrap_or("回购定盘利率"),
        )
        .await,
    )
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/interest_rate/repo_hist_cm", tag = "interest_rate", params(InterestRateDateQuery), responses((status = 200, description = "回购定盘利率历史数据"))))]
pub async fn get_interest_rate_repo_hist_cm(
    query: web::Query<InterestRateDateQuery>,
) -> Result<HttpResponse> {
    let query = query.into_inner();
    json_response(
        interest_rate::interest_rate_repo_hist_cm(
            query.start_date.as_deref().unwrap_or("20261015"),
            query.end_date.as_deref().unwrap_or("20261113"),
        )
        .await,
    )
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/interest_rate/lpr_em", tag = "interest_rate", responses((status = 200, description = "LPR 品种详细数据"))))]
pub async fn get_interest_rate_lpr_em() -> Result<HttpResponse> {
    json_response(interest_rate::interest_rate_lpr_em().await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/interest_rate/shibor_js", tag = "interest_rate", responses((status = 200, description = "金十 Shibor 数据"))))]
pub async fn get_interest_rate_shibor_js() -> Result<HttpResponse> {
    json_response(interest_rate::interest_rate_shibor_js().await)
}

#[cfg_attr(feature = "swagger", utoipa::path(get, path = "/ak/interest_rate/hibor_js", tag = "interest_rate", responses((status = 200, description = "金十 Hibor 数据"))))]
pub async fn get_interest_rate_hibor_js() -> Result<HttpResponse> {
    json_response(interest_rate::interest_rate_hibor_js().await)
}

/// 配置拆借利率与利率路由
///
/// 挂载路径：/interest_rate
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/interest_rate")
            .route("/rate_interbank", web::get().to(get_rate_interbank))
            .route("/swap_cm", web::get().to(get_interest_rate_swap_cm))
            .route(
                "/repo_query_cm",
                web::get().to(get_interest_rate_repo_query_cm),
            )
            .route(
                "/repo_hist_cm",
                web::get().to(get_interest_rate_repo_hist_cm),
            )
            .route("/lpr_em", web::get().to(get_interest_rate_lpr_em))
            .route("/shibor_js", web::get().to(get_interest_rate_shibor_js))
            .route("/hibor_js", web::get().to(get_interest_rate_hibor_js)),
    );
}
