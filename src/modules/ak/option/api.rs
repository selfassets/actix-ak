use crate::modules::ak::option::{dto::OptionQuery, service};
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

/// Dispatches one of the public AkShare option endpoints.
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/option/{function}",
        tag = "option",
        params(
            ("function" = String, Path, description = "AkShare option_* 函数名"),
            OptionQuery
        ),
        responses(
            (status = 200, description = "期权数据"),
            (status = 400, description = "不支持的接口名称或参数")
        )
    )
)]
pub async fn get_option(
    function: web::Path<String>,
    query: web::Query<OptionQuery>,
) -> Result<HttpResponse> {
    let function = function.into_inner();
    if !service::is_supported(&function) {
        return Ok(
            HttpResponse::BadRequest().json(ApiResponse::<()>::error(format!(
                "不支持的 AkShare 期权接口: {function}"
            ))),
        );
    }

    match service::dispatch(&function, query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/option").route("/{function}", web::get().to(get_option)));
}
