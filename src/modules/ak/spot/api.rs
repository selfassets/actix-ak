use crate::modules::ak::spot::service::{self, SpotQuery};
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

/// Dispatches one of the public AkShare spot endpoints.
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/spot/{function}",
        tag = "spot",
        params(
            ("function" = String, Path, description = "AkShare spot_* 函数名"),
            SpotQuery
        ),
        responses(
            (status = 200, description = "现货数据"),
            (status = 400, description = "不支持的接口名称"),
            (status = 500, description = "上游数据源错误")
        )
    )
)]
pub async fn get_spot(
    function: web::Path<String>,
    query: web::Query<SpotQuery>,
) -> Result<HttpResponse> {
    let function = function.into_inner();
    if !service::is_supported(&function) {
        return Ok(
            HttpResponse::BadRequest().json(ApiResponse::<()>::error(format!(
                "不支持的 AkShare Spot 接口: {function}"
            ))),
        );
    }

    match service::dispatch(&function, query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/spot").route("/{function}", web::get().to(get_spot)));
}
