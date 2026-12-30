//! 基金市场(Fund) HTTP 处理器
pub(super) use crate::modules::ak::fund::service as fund;
pub(super) use crate::shared::dto::ApiResponse;
use actix_web::web;
pub(super) use actix_web::{HttpResponse, Result};

mod catalog;
pub use catalog::*;
mod ranking;
pub use ranking::*;
mod products;
pub use products::*;
mod portfolio;
pub use portfolio::*;
mod extras;
pub use extras::*;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/fund")
            .route("/name_em", web::get().to(get_fund_name_em))
            .route("/purchase_em", web::get().to(get_fund_purchase_em))
            .route("/etf_spot_em", web::get().to(get_fund_etf_spot_em))
            .route(
                "/open_fund_rank_em",
                web::get().to(get_fund_open_fund_rank_em),
            )
            .route("/manager_em", web::get().to(get_fund_manager_em))
            .route("/lof_spot_em", web::get().to(get_fund_lof_spot_em))
            .route(
                "/portfolio_hold_em",
                web::get().to(get_fund_portfolio_hold_em),
            )
            .route("/rating_all", web::get().to(get_fund_rating_all))
            .route("/fh_em", web::get().to(get_fund_fh_em))
            .route("/aum_em", web::get().to(get_fund_aum_em))
            .route("/aum_trend_em", web::get().to(get_fund_aum_trend_em))
            .route(
                "/value_estimation_em",
                web::get().to(get_fund_value_estimation_em),
            )
            .route("/new_found_em", web::get().to(get_fund_new_found_em))
            .route("/scale_change_em", web::get().to(get_fund_scale_change_em))
            .route(
                "/hold_structure_em",
                web::get().to(get_fund_hold_structure_em),
            )
            .route("/fee_em", web::get().to(get_fund_fee_em))
            .route("/etf_hist_em", web::get().to(get_fund_etf_hist_em))
            .route("/lof_hist_em", web::get().to(get_fund_lof_hist_em))
            .route(
                "/portfolio_bond_hold_em",
                web::get().to(get_fund_portfolio_bond_hold_em),
            )
            .route(
                "/portfolio_industry_allocation_em",
                web::get().to(get_fund_portfolio_industry_allocation_em),
            )
            .route(
                "/individual_basic_info_xq",
                web::get().to(get_fund_individual_basic_info_xq),
            )
            .route("/info_index_em", web::get().to(get_fund_info_index_em))
            .route(
                "/open_fund_daily_em",
                web::get().to(get_fund_open_fund_daily_em),
            )
            .route(
                "/money_fund_daily_em",
                web::get().to(get_fund_money_fund_daily_em),
            )
            .route(
                "/exchange_rank_em",
                web::get().to(get_fund_exchange_rank_em),
            )
            .route("/overview_em", web::get().to(get_fund_overview_em))
            .route(
                "/individual_achievement_xq",
                web::get().to(get_fund_individual_achievement_xq),
            )
            .route("/info_ths", web::get().to(get_fund_info_ths))
            .route(
                "/individual_profit_probability_xq",
                web::get().to(get_fund_individual_profit_probability_xq),
            )
            .route(
                "/individual_detail_hold_xq",
                web::get().to(get_fund_individual_detail_hold_xq),
            )
            .route("/money_rank_em", web::get().to(get_fund_money_rank_em))
            .route("/lcx_rank_em", web::get().to(get_fund_lcx_rank_em))
            .route("/hk_rank_em", web::get().to(get_fund_hk_rank_em))
            .route("/amac_member_info", web::get().to(get_amac_member_info))
            .route("/amac_manager_info", web::get().to(get_amac_manager_info))
            .route(
                "/announcement_dividend_em",
                web::get().to(get_fund_announcement_dividend_em),
            )
            .route(
                "/announcement_report_em",
                web::get().to(get_fund_announcement_report_em),
            )
            .route(
                "/announcement_personnel_em",
                web::get().to(get_fund_announcement_personnel_em),
            )
            .route(
                "/report_industry_allocation_cninfo",
                web::get().to(get_fund_report_industry_allocation_cninfo),
            )
            .route(
                "/portfolio_change_em",
                web::get().to(get_fund_portfolio_change_em),
            )
            .route(
                "/etf_category_sina",
                web::get().to(get_fund_etf_category_sina),
            )
            .route("/etf_scale_sse", web::get().to(get_fund_etf_scale_sse))
            .route("/etf_scale_szse", web::get().to(get_fund_etf_scale_szse))
            .route("/scale_open_sina", web::get().to(get_fund_scale_open_sina))
            .route(
                "/report_asset_allocation_cninfo",
                web::get().to(get_fund_report_asset_allocation_cninfo),
            )
            .route(
                "/report_stock_cninfo",
                web::get().to(get_fund_report_stock_cninfo),
            )
            .route(
                "/stock_position_lg",
                web::get().to(get_fund_stock_position_lg),
            )
            .route(
                "/balance_position_lg",
                web::get().to(get_fund_balance_position_lg),
            )
            .route(
                "/linghuo_position_lg",
                web::get().to(get_fund_linghuo_position_lg),
            )
            .route("/rating_sh", web::get().to(get_fund_rating_sh))
            .route("/rating_zs", web::get().to(get_fund_rating_zs))
            .route("/rating_ja", web::get().to(get_fund_rating_ja))
            .route("/aum_hist_em", web::get().to(get_fund_aum_hist_em))
            .route("/new_found_ths", web::get().to(get_fund_new_found_ths))
            .route(
                "/individual_analysis_xq",
                web::get().to(get_fund_individual_analysis_xq),
            )
            .route(
                "/etf_category_ths",
                web::get().to(get_fund_etf_category_ths),
            )
            .route("/cf_em", web::get().to(get_fund_cf_em))
            .route("/fh_rank_em", web::get().to(get_fund_fh_rank_em))
            .route(
                "/scale_close_sina",
                web::get().to(get_fund_scale_close_sina),
            )
            .route("/abs_amac", web::get().to(get_fund_abs_amac))
            .route(
                "/account_info_amac",
                web::get().to(get_fund_account_info_amac),
            )
            .route("/aoin_info_amac", web::get().to(get_fund_aoin_info_amac))
            .route(
                "/etf_dividend_sina",
                web::get().to(get_fund_etf_dividend_sina),
            )
            .route("/etf_hist_min_em", web::get().to(get_fund_etf_hist_min_em))
            .route("/etf_hist_sina", web::get().to(get_fund_etf_hist_sina))
            .route("/etf_holdings_tx", web::get().to(get_fund_etf_holdings_tx))
            .route("/etf_pcf", web::get().to(get_fund_etf_pcf))
            .route("/etf_spot_ths", web::get().to(get_fund_etf_spot_ths))
            .route("/exchange_nav_em", web::get().to(get_fund_exchange_nav_em))
            .route(
                "/exchange_nav_hist_em",
                web::get().to(get_fund_exchange_nav_hist_em),
            )
            .route(
                "/financial_nav_hist_em",
                web::get().to(get_fund_financial_nav_hist_em),
            )
            .route(
                "/futures_info_amac",
                web::get().to(get_fund_futures_info_amac),
            )
            .route(
                "/gold_etf_holding_js",
                web::get().to(get_fund_gold_etf_holding_js),
            )
            .route(
                "/graded_nav_hist_em",
                web::get().to(get_fund_graded_nav_hist_em),
            )
            .route("/hk_fund_hist_em", web::get().to(get_fund_hk_fund_hist_em))
            .route(
                "/individual_detail_info_xq",
                web::get().to(get_fund_individual_detail_info_xq),
            )
            .route("/lof_hist_min_em", web::get().to(get_fund_lof_hist_min_em))
            .route(
                "/manager_cancelled_info_amac",
                web::get().to(get_fund_manager_cancelled_info_amac),
            )
            .route(
                "/manager_classify_info_amac",
                web::get().to(get_fund_manager_classify_info_amac),
            )
            .route(
                "/member_sub_info_amac",
                web::get().to(get_fund_member_sub_info_amac),
            )
            .route("/money_yield_em", web::get().to(get_fund_money_yield_em))
            .route(
                "/money_yield_hist_em",
                web::get().to(get_fund_money_yield_hist_em),
            )
            .route(
                "/open_fund_info_em",
                web::get().to(get_fund_open_fund_info_em),
            )
            .route("/open_nav_em", web::get().to(get_fund_open_nav_em))
            .route(
                "/person_bond_org_list_amac",
                web::get().to(get_fund_person_bond_org_list_amac),
            )
            .route(
                "/person_fund_org_list_amac",
                web::get().to(get_fund_person_fund_org_list_amac),
            )
            .route(
                "/private_fund_info_amac",
                web::get().to(get_fund_private_fund_info_amac),
            )
            .route(
                "/private_sub_fund_info_amac",
                web::get().to(get_fund_private_sub_fund_info_amac),
            )
            .route(
                "/qdii_a_index_jsl",
                web::get().to(get_fund_qdii_a_index_jsl),
            )
            .route(
                "/qdii_e_commodity_jsl",
                web::get().to(get_fund_qdii_e_commodity_jsl),
            )
            .route(
                "/qdii_e_index_jsl",
                web::get().to(get_fund_qdii_e_index_jsl),
            )
            .route("/reits_hist_em", web::get().to(get_fund_reits_hist_em))
            .route(
                "/reits_hist_min_em",
                web::get().to(get_fund_reits_hist_min_em),
            )
            .route("/reits_spot_em", web::get().to(get_fund_reits_spot_em))
            .route(
                "/scale_daily_szse",
                web::get().to(get_fund_scale_daily_szse),
            )
            .route(
                "/scale_structured_sina",
                web::get().to(get_fund_scale_structured_sina),
            )
            .route(
                "/securities_info_amac",
                web::get().to(get_fund_securities_info_amac),
            )
            .route(
                "/silver_etf_holding_js",
                web::get().to(get_fund_silver_etf_holding_js),
            ),
    );
}
