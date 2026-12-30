//! HTTP handlers for specialized CNINFO bond-issue datasets.

use super::*;
#[allow(unused_imports)]
use crate::modules::ak::bond::service::extra_issue::{
    get_bond_cb_conversion_cninfo as fetch_cb_conversion_cninfo,
    get_bond_cb_issue_cninfo as fetch_cb_issue_cninfo,
    get_bond_corporate_issue_cninfo as fetch_corporate_issue_cninfo,
    get_bond_local_government_issue_cninfo as fetch_local_government_issue_cninfo,
    get_bond_treasury_issue_cninfo as fetch_treasury_issue_cninfo, CninfoIssueItem,
};
use serde::Deserialize;

/// CNINFO issue date range.
#[derive(Debug, Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct CninfoIssueQuery {
    /// Start date in YYYYMMDD format (defaults to 20260914).
    pub start_date: Option<String>,
    /// End date in YYYYMMDD format (defaults to 20261113).
    pub end_date: Option<String>,
}

/// Register routes on a service already scoped under `/bond`.
pub fn register_routes(cfg: &mut web::ServiceConfig) {
    cfg.route(
        "/treasury_issue_cninfo",
        web::get().to(get_bond_treasury_issue_cninfo),
    )
    .route(
        "/local_government_issue_cninfo",
        web::get().to(get_bond_local_government_issue_cninfo),
    )
    .route(
        "/corporate_issue_cninfo",
        web::get().to(get_bond_corporate_issue_cninfo),
    )
    .route("/cb_issue_cninfo", web::get().to(get_bond_cb_issue_cninfo))
    .route(
        "/cb_conversion_cninfo",
        web::get().to(get_bond_cb_conversion_cninfo),
    );
}

fn issue_dates(query: CninfoIssueQuery) -> (String, String) {
    (
        query.start_date.unwrap_or_else(|| "20260914".to_string()),
        query.end_date.unwrap_or_else(|| "20261113".to_string()),
    )
}

/// GET /api/v1/ak/bond/treasury_issue_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/treasury_issue_cninfo",
        tag = "bond",
        params(CninfoIssueQuery),
        responses(
            (status = 200, description = "成功获取巨潮资讯国债发行数据", body = ApiResponse<Vec<CninfoIssueItem>>)
        )
    )
)]
pub async fn get_bond_treasury_issue_cninfo(
    query: web::Query<CninfoIssueQuery>,
) -> Result<HttpResponse> {
    let (start_date, end_date) = issue_dates(query.into_inner());
    match fetch_treasury_issue_cninfo(&start_date, &end_date).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// GET /api/v1/ak/bond/local_government_issue_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/local_government_issue_cninfo",
        tag = "bond",
        params(CninfoIssueQuery),
        responses(
            (status = 200, description = "成功获取巨潮资讯地方债发行数据", body = ApiResponse<Vec<CninfoIssueItem>>)
        )
    )
)]
pub async fn get_bond_local_government_issue_cninfo(
    query: web::Query<CninfoIssueQuery>,
) -> Result<HttpResponse> {
    let (start_date, end_date) = issue_dates(query.into_inner());
    match fetch_local_government_issue_cninfo(&start_date, &end_date).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// GET /api/v1/ak/bond/corporate_issue_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/corporate_issue_cninfo",
        tag = "bond",
        params(CninfoIssueQuery),
        responses(
            (status = 200, description = "成功获取巨潮资讯企业债发行数据", body = ApiResponse<Vec<CninfoIssueItem>>)
        )
    )
)]
pub async fn get_bond_corporate_issue_cninfo(
    query: web::Query<CninfoIssueQuery>,
) -> Result<HttpResponse> {
    let (start_date, end_date) = issue_dates(query.into_inner());
    match fetch_corporate_issue_cninfo(&start_date, &end_date).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// GET /api/v1/ak/bond/cb_issue_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_issue_cninfo",
        tag = "bond",
        params(CninfoIssueQuery),
        responses(
            (status = 200, description = "成功获取巨潮资讯可转债发行数据", body = ApiResponse<Vec<CninfoIssueItem>>)
        )
    )
)]
pub async fn get_bond_cb_issue_cninfo(query: web::Query<CninfoIssueQuery>) -> Result<HttpResponse> {
    let (start_date, end_date) = issue_dates(query.into_inner());
    match fetch_cb_issue_cninfo(&start_date, &end_date).await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

/// GET /api/v1/ak/bond/cb_conversion_cninfo
#[cfg_attr(
    feature = "swagger",
    utoipa::path(
        get,
        path = "/ak/bond/cb_conversion_cninfo",
        tag = "bond",
        responses(
            (status = 200, description = "成功获取巨潮资讯可转债转股数据", body = ApiResponse<Vec<CninfoIssueItem>>)
        )
    )
)]
pub async fn get_bond_cb_conversion_cninfo() -> Result<HttpResponse> {
    match fetch_cb_conversion_cninfo().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(err) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err))),
    }
}

#[cfg(test)]
mod tests {
    use super::{issue_dates, CninfoIssueQuery};

    #[test]
    fn issue_query_defaults_match_akshare() {
        assert_eq!(
            issue_dates(CninfoIssueQuery {
                start_date: None,
                end_date: None,
            }),
            ("20260914".to_string(), "20261113".to_string())
        );
    }
}
