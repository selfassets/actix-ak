use serde::{Deserialize, Serialize};

/// 单个交易日历日期
#[derive(Debug, Serialize, Deserialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct TradeDateItem {
    /// 交易日期，格式 YYYY-MM-DD
    pub trade_date: String,
}
