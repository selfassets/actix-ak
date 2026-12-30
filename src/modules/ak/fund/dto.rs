//! 基金接口数据结构模型

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct FundQuery {
    pub symbol: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[allow(dead_code)]
pub struct FundIndexQuery {
    pub symbol: Option<String>,
    pub indicator: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct FundExtraQuery {
    /// Fund, ETF, LOF, or REIT code; Sina ETF endpoints use a market-prefixed code.
    pub symbol: Option<String>,
    /// Exchange-traded fund code used by the historical NAV endpoint.
    pub fund: Option<String>,
    /// Data indicator, such as NAV history or dividend details.
    pub indicator: Option<String>,
    /// NAV interval or minute-bar period.
    pub period: Option<String>,
    /// Price adjustment mode, such as qfq or hfq.
    pub adjust: Option<String>,
    /// Start date in the format expected by the selected endpoint.
    pub start_date: Option<String>,
    /// End date in the format expected by the selected endpoint.
    pub end_date: Option<String>,
    /// Query date for the Tonghuashun ETF endpoint.
    pub date: Option<String>,
    /// AMAC private-fund first page, one-based.
    pub start_page: Option<String>,
    /// AMAC private-fund last page, inclusive.
    pub end_page: Option<String>,
}
