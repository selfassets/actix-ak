//! 新浪财经交易日历 HTTP 接口

use crate::modules::ak::calendar::service as calendar;
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

/// 获取新浪财经历史交易日历
///
/// GET /api/v1/ak/calendar/trade_date_hist_sina
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/calendar/trade_date_hist_sina",
        tag = "calendar",
        responses(
            (status = 200, description = "成功获取历史交易日历", body = ApiResponse<Vec<crate::modules::ak::calendar::dto::TradeDateItem>>)
        )
    )
)]
pub async fn get_calendar_trade_date_hist_sina() -> Result<HttpResponse> {
    match calendar::get_calendar_trade_date_hist_sina().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 配置交易日历路由
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/calendar").route(
        "/trade_date_hist_sina",
        web::get().to(get_calendar_trade_date_hist_sina),
    ));
}
