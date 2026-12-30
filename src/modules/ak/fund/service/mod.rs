//! 基金(Fund)相关的数据服务
//! 提供诸如基金名称、申购状态以及排行榜等数据抓取逻辑

pub mod catalog;
pub use catalog::*;
pub mod ranking;
pub use ranking::*;
pub mod products;
pub use products::*;
pub mod products_extra;
pub use products_extra::*;
pub mod portfolio;
pub use portfolio::*;
pub mod amac_extra;
pub use amac_extra::*;
pub mod auxiliary_extra;
pub use auxiliary_extra::*;
