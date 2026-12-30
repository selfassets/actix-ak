use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct OptionQuery {
    pub symbol: Option<String>,
    pub date: Option<String>,
    pub year: Option<String>,
    pub contract: Option<String>,
    pub end_month: Option<String>,
    pub trade_date: Option<String>,
    pub underlying: Option<String>,
    pub exchange: Option<String>,
    pub indicator: Option<String>,
}
