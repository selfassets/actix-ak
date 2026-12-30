//! 债券数据 HTTP 处理器
//!
//! 提供可转债、中国/美国国债收益率等数据端点
pub(super) use super::dto::*;
pub(super) use crate::modules::ak::bond::service as bond;
pub(super) use crate::shared::dto::ApiResponse;
use actix_web::web;
pub(super) use actix_web::{HttpResponse, Result};

mod market;
pub use market::*;
mod rates;
pub use rates::*;
mod convertibles;
pub use convertibles::*;
mod information;
pub use information::*;
pub mod extra_convertibles;
pub mod extra_indices;
pub mod extra_issue;

/// 配置债券路由
///
/// 挂载路径：/bond
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/bond")
            .route("/zh_cov_spot", web::get().to(get_bond_zh_cov_spot))
            .route("/gb_zh_sina", web::get().to(get_bond_gb_zh_sina))
            .route("/gb_us_sina", web::get().to(get_bond_gb_us_sina))
            .route("/zh_us_rate", web::get().to(get_bond_zh_us_rate))
            .route("/sh_buy_back", web::get().to(get_bond_sh_buy_back))
            .route("/sz_buy_back", web::get().to(get_bond_sz_buy_back))
            .route("/buy_back_hist", web::get().to(get_bond_buy_back_hist))
            .route("/cb_index_jsl", web::get().to(get_bond_cb_index_jsl))
            .route("/cb_redeem_jsl", web::get().to(get_bond_cb_redeem_jsl))
            .route("/cb_profile_sina", web::get().to(get_bond_cb_profile_sina))
            .route("/cov_comparison", web::get().to(get_bond_cov_comparison))
            .route("/zh_hs_spot", web::get().to(get_bond_zh_hs_spot))
            .route(
                "/china_close_return_map",
                web::get().to(get_bond_china_close_return_map),
            )
            .route(
                "/cash_summary_sse",
                web::get().to(get_bond_cash_summary_sse),
            )
            .route(
                "/deal_summary_sse",
                web::get().to(get_bond_deal_summary_sse),
            )
            .route("/zh_cov_info_ths", web::get().to(get_bond_zh_cov_info_ths))
            .route("/cb_summary_sina", web::get().to(get_bond_cb_summary_sina))
            .route("/spot_quote", web::get().to(get_bond_spot_quote))
            .route("/spot_deal", web::get().to(get_bond_spot_deal))
            .route("/china_yield", web::get().to(get_bond_china_yield))
            .route("/info_cm_query", web::get().to(get_bond_info_cm_query))
            .route("/info_cm", web::get().to(get_bond_info_cm))
            .route("/debt_nafmii", web::get().to(get_bond_debt_nafmii))
            .route("/info_detail_cm", web::get().to(get_bond_info_detail_cm))
            .route("/issue_cninfo", web::get().to(get_bond_issue_cninfo))
            .route(
                "/zh_cov_value_analysis",
                web::get().to(get_bond_zh_cov_value_analysis),
            )
            .route(
                "/treasury_index_cbond",
                web::get().to(get_bond_treasury_index_cbond),
            )
            .route("/zh_hs_cov_daily", web::get().to(get_bond_zh_hs_cov_daily))
            .route("/zh_hs_daily", web::get().to(get_bond_zh_hs_daily))
            .route("/cb_adj_logs_jsl", web::get().to(get_bond_cb_adj_logs_jsl))
            .route(
                "/available_index_cbond",
                web::get().to(get_bond_available_index_cbond),
            )
            .route(
                "/index_general_cbond",
                web::get().to(get_bond_index_general_cbond),
            )
            .route(
                "/china_close_return",
                web::get().to(get_bond_china_close_return),
            )
            .configure(extra_indices::config)
            .configure(extra_issue::register_routes)
            .configure(extra_convertibles::config),
    );
}
