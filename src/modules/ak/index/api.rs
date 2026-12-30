use crate::modules::ak::index::{dto::IndexQuery, service};
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

/// Dispatches one of the public AkShare `index_*` endpoints.
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/index/{function}",
        tag = "index",
        params(
            ("function" = String, Path, description = "AkShare index_* 函数名"),
            IndexQuery
        ),
        responses((status = 200, description = "指数数据"))
    )
)]
pub async fn get_index(
    function: web::Path<String>,
    query: web::Query<IndexQuery>,
) -> Result<HttpResponse> {
    match service::dispatch(&function, query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/index").route("/{function}", web::get().to(get_index)));
}
