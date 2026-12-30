use crate::modules::ak::cal::dto::OhlcItem;
use crate::modules::ak::research::service::{self, ResearchQuery};
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

/// Dispatches one of the public AkShare research endpoints.
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/research/{function}",
        tag = "research",
        params(
            ("function" = String, Path, description = "AkShare research_* 函数名"),
            ResearchQuery
        ),
        responses(
            (status = 200, description = "研究数据"),
            (status = 400, description = "不支持的接口名称或参数"),
            (status = 500, description = "上游数据源错误")
        )
    )
)]
pub async fn get_research(
    function: web::Path<String>,
    query: web::Query<ResearchQuery>,
) -> Result<HttpResponse> {
    let function = function.into_inner();
    if !service::is_supported_get(&function) {
        return Ok(
            HttpResponse::BadRequest().json(ApiResponse::<()>::error(format!(
                "不支持的 AkShare Research 接口: {function}"
            ))),
        );
    }

    match service::dispatch_get(&function, query.into_inner()).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// Calculates daily Yang-Zhang realized volatility from OHLC rows.
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        post,
        path = "/ak/research/{function}",
        tag = "research",
        params(
            ("function" = String, Path, description = "AkShare 函数名")
        ),
        request_body = Vec<OhlcItem>,
        responses(
            (status = 200, description = "逐日 Yang-Zhang 已实现波动率"),
            (status = 400, description = "不支持的接口名称或无效 OHLC 数据")
        )
    )
)]
pub async fn post_research(
    function: web::Path<String>,
    body: web::Json<Vec<OhlcItem>>,
) -> Result<HttpResponse> {
    let function = function.into_inner();
    if function != "research_yz_rv" {
        return Ok(
            HttpResponse::BadRequest().json(ApiResponse::<()>::error(format!(
                "Research 接口 {function} 不支持 POST"
            ))),
        );
    }

    match service::research_yz_rv(&body) {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::BadRequest().json(ApiResponse::<()>::error(err))),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/research")
            .route("/{function}", web::get().to(get_research))
            .route("/{function}", web::post().to(post_research)),
    );
}
