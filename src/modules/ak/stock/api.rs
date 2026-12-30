//! 股票接口处理器
//!
//! 提供股票数据的 HTTP API 端点

use crate::modules::ak::stock::dto::{StockHistoryData, StockInfo, StockQuery};
use crate::modules::ak::stock::functions::{self, StockParams};
use crate::modules::ak::stock::service as stock;
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};

/// 获取单只股票信息
///
/// GET /api/v1/ak/stocks/{symbol}
///
/// # 参数
/// - symbol: 股票代码
#[cfg_attr(feature = "swagger", utoipa::path(
    get,
    path = "/ak/stocks/{symbol}",
    tag = "stocks",
    params(
        ("symbol" = String, Path, description = "股票代码")
    ),
    responses(
        (status = 200, description = "成功获取股票信息", body = ApiResponse<StockInfo>),
        (status = 500, description = "服务器错误")
    )
))]
pub async fn get_stock_info(path: web::Path<String>) -> Result<HttpResponse> {
    let symbol = path.into_inner();

    match stock::get_stock_info(&symbol).await {
        Ok(stock_info) => {
            let response = ApiResponse::success(stock_info);
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            let response = ApiResponse::<StockInfo>::error(e.to_string());
            Ok(HttpResponse::InternalServerError().json(response))
        }
    }
}

/// 获取股票历史K线数据
///
/// GET /api/v1/ak/stocks/{symbol}/history?limit=30
///
/// # 参数
/// - symbol: 股票代码
/// - limit: 返回数量限制（可选，默认30）
#[cfg_attr(feature = "swagger", utoipa::path(
    get,
    path = "/ak/stocks/{symbol}/history",
    tag = "stocks",
    params(
        ("symbol" = String, Path, description = "股票代码"),
        StockQuery
    ),
    responses(
        (status = 200, description = "成功获取历史K线数据", body = ApiResponse<Vec<StockHistoryData>>),
        (status = 500, description = "服务器错误")
    )
))]
pub async fn get_stock_history(
    path: web::Path<String>,
    query: web::Query<StockQuery>,
) -> Result<HttpResponse> {
    let symbol = path.into_inner();

    match stock::get_stock_history(&symbol, &query).await {
        Ok(history_data) => {
            let response = ApiResponse::success(history_data);
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            let response = ApiResponse::<Vec<StockHistoryData>>::error(e.to_string());
            Ok(HttpResponse::InternalServerError().json(response))
        }
    }
}

/// 获取股票列表
///
/// GET /api/v1/ak/stocks?limit=20
///
/// # 参数
/// - limit: 返回数量限制（可选）
#[cfg_attr(feature = "swagger", utoipa::path(
    get,
    path = "/ak/stocks",
    tag = "stocks",
    params(StockQuery),
    responses(
        (status = 200, description = "成功获取股票列表", body = ApiResponse<Vec<StockInfo>>),
        (status = 500, description = "服务器错误")
    )
))]
pub async fn list_stocks(query: web::Query<StockQuery>) -> Result<HttpResponse> {
    match stock::list_stocks(&query).await {
        Ok(stocks) => {
            let response = ApiResponse::success(stocks);
            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            let response = ApiResponse::<Vec<StockInfo>>::error(e.to_string());
            Ok(HttpResponse::InternalServerError().json(response))
        }
    }
}

/// Dispatches a public AkShare stock function by name.
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/stock/{function}",
        tag = "stocks",
        params(
            ("function" = String, Path, description = "AkShare stock_* 函数名")
        ),
        responses(
            (status = 200, description = "股票数据"),
            (status = 400, description = "不支持的接口名称"),
            (status = 500, description = "上游数据源错误")
        )
    )
)]
pub async fn get_stock_function(
    function: web::Path<String>,
    query: web::Query<StockParams>,
) -> Result<HttpResponse> {
    let function = function.into_inner();
    match functions::dispatch(&function, &query.into_inner()).await {
        Ok(Some(data)) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Ok(None) => Ok(
            HttpResponse::BadRequest().json(ApiResponse::<()>::error(format!(
                "不支持的 AkShare Stock 接口: {function}"
            ))),
        ),
        Err(error) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(error))),
    }
}

/// 配置股票相关路由
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/stock").route("/{function}", web::get().to(get_stock_function)));
    cfg.service(
        web::scope("/stocks")
            .route("", web::get().to(list_stocks)) // 股票列表
            .route("/{symbol}", web::get().to(get_stock_info)) // 单只股票信息
            .route("/{symbol}/history", web::get().to(get_stock_history)), // 历史K线
    );
}
