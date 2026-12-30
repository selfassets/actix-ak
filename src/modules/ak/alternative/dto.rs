//! Alternative data API models.

use serde::Serialize;

/// 河北省空气质量预报监测点记录。
#[derive(Debug, Default, Serialize, Clone)]
#[cfg_attr(feature = "swagger", derive(utoipa::ToSchema))]
pub struct HebeiAirQualityItem {
    #[serde(rename = "城市")]
    pub city: Option<String>,
    #[serde(rename = "区域")]
    pub region: Option<String>,
    #[serde(rename = "监测点")]
    pub station: Option<String>,
    #[serde(rename = "时间")]
    pub datetime: Option<String>,
    #[serde(rename = "AQI")]
    pub aqi: Option<f64>,
    #[serde(rename = "空气质量等级")]
    pub level: Option<String>,
    #[serde(rename = "首要污染物")]
    pub max_poll: Option<String>,
    #[serde(rename = "经度")]
    pub longitude: Option<f64>,
    #[serde(rename = "纬度")]
    pub latitude: Option<f64>,
    #[serde(rename = "二氧化硫_浓度")]
    pub so2_value: Option<f64>,
    #[serde(rename = "二氧化硫_IAQI")]
    pub so2_iaqi: Option<f64>,
    #[serde(rename = "一氧化碳_浓度")]
    pub co_value: Option<f64>,
    #[serde(rename = "一氧化碳_IAQI")]
    pub co_iaqi: Option<f64>,
    #[serde(rename = "二氧化氮_浓度")]
    pub no2_value: Option<f64>,
    #[serde(rename = "二氧化氮_IAQI")]
    pub no2_iaqi: Option<f64>,
    #[serde(rename = "臭氧1小时_浓度")]
    pub o3_1h_value: Option<f64>,
    #[serde(rename = "臭氧1小时_IAQI")]
    pub o3_1h_iaqi: Option<f64>,
    #[serde(rename = "臭氧8小时_浓度")]
    pub o3_8h_value: Option<f64>,
    #[serde(rename = "臭氧8小时_IAQI")]
    pub o3_8h_iaqi: Option<f64>,
    #[serde(rename = "PM2.5_浓度")]
    pub pm25_value: Option<f64>,
    #[serde(rename = "PM2.5_IAQI")]
    pub pm25_iaqi: Option<f64>,
    #[serde(rename = "PM10_浓度")]
    pub pm10_value: Option<f64>,
    #[serde(rename = "PM10_IAQI")]
    pub pm10_iaqi: Option<f64>,
}
