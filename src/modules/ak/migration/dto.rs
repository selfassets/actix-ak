use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct BaiduMigrationQuery {
    pub area: Option<String>,
    pub indicator: Option<String>,
    pub date: Option<String>,
}
