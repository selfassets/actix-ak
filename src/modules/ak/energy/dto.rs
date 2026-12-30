//! 能源接口模型定义

use serde::{Deserialize, Serialize};

/// 原油油价查询参数
#[derive(Debug, Deserialize, Serialize)]
#[cfg_attr(feature = "swagger", derive(utoipa::IntoParams, utoipa::ToSchema))]
pub struct EnergyOilQuery {
    /// 日期, 默认 "20220517" 等
    pub date: Option<String>,
    pub symbol: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[allow(dead_code)]
pub struct EnergyItem {
    pub date: String,
    pub symbol: String,
    pub price: Option<f64>,
    pub change: Option<f64>,
    pub volume: Option<f64>,
    pub amount: Option<f64>,
    pub city: Option<String>,
}

/// 湖北碳排放权交易中心配额每日概况
#[derive(Debug, Deserialize, Serialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct EnergyCarbonHbItem {
    /// 日期
    #[serde(rename = "日期")]
    pub date: Option<String>,
    /// 成交价
    #[serde(rename = "成交价")]
    pub deal_price: Option<f64>,
    /// 成交量
    #[serde(rename = "成交量")]
    pub volume: Option<f64>,
    /// 最新价
    #[serde(rename = "最新")]
    pub latest: Option<f64>,
    /// 涨跌
    #[serde(rename = "涨跌")]
    pub change: Option<f64>,
}
