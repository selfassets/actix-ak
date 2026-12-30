//! 宏观经济数据 HTTP 处理器
use actix_web::web;

mod china;
pub use china::*;
mod usa;
pub use usa::*;
mod international;
pub use international::*;

/// 配置宏观数据路由
///
/// 挂载路径：/macro
pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/macro")
            .route("/china_gdp", web::get().to(get_macro_china_gdp))
            .route("/china_cpi", web::get().to(get_macro_china_cpi))
            .route("/china_ppi", web::get().to(get_macro_china_ppi))
            .route("/china_pmi", web::get().to(get_macro_china_pmi))
            .route("/china_shrzgm", web::get().to(get_macro_china_shrzgm))
            .route("/china_m2", web::get().to(get_macro_china_m2))
            .route("/china_lpr", web::get().to(get_macro_china_lpr))
            .route("/usa_non_farm", web::get().to(get_macro_usa_non_farm))
            .route(
                "/usa_unemployment",
                web::get().to(get_macro_usa_unemployment),
            )
            .route("/usa_cpi", web::get().to(get_macro_usa_cpi))
            .route("/usa_gdp", web::get().to(get_macro_usa_gdp))
            .route(
                "/bank_china_interest_rate",
                web::get().to(get_macro_bank_china_interest_rate),
            )
            .route(
                "/bank_usa_interest_rate",
                web::get().to(get_macro_bank_usa_interest_rate),
            )
            .route(
                "/bank_euro_interest_rate",
                web::get().to(get_macro_bank_euro_interest_rate),
            )
            .route(
                "/bank_japan_interest_rate",
                web::get().to(get_macro_bank_japan_interest_rate),
            )
            .route(
                "/bank_newzealand_interest_rate",
                web::get().to(get_macro_bank_newzealand_interest_rate),
            )
            .route(
                "/bank_switzerland_interest_rate",
                web::get().to(get_macro_bank_switzerland_interest_rate),
            )
            .route(
                "/bank_english_interest_rate",
                web::get().to(get_macro_bank_english_interest_rate),
            )
            .route(
                "/bank_australia_interest_rate",
                web::get().to(get_macro_bank_australia_interest_rate),
            )
            .route(
                "/bank_russia_interest_rate",
                web::get().to(get_macro_bank_russia_interest_rate),
            )
            .route(
                "/bank_india_interest_rate",
                web::get().to(get_macro_bank_india_interest_rate),
            )
            .route(
                "/bank_brazil_interest_rate",
                web::get().to(get_macro_bank_brazil_interest_rate),
            )
            .route(
                "/china_exports_yoy",
                web::get().to(get_macro_china_exports_yoy),
            )
            .route(
                "/china_imports_yoy",
                web::get().to(get_macro_china_imports_yoy),
            )
            .route(
                "/china_trade_balance",
                web::get().to(get_macro_china_trade_balance),
            )
            .route(
                "/china_industrial_production_yoy",
                web::get().to(get_macro_china_industrial_production_yoy),
            )
            .route(
                "/china_cx_pmi_yearly",
                web::get().to(get_macro_china_cx_pmi_yearly),
            )
            .route(
                "/china_cx_services_pmi_yearly",
                web::get().to(get_macro_china_cx_services_pmi_yearly),
            )
            .route(
                "/china_non_man_pmi",
                web::get().to(get_macro_china_non_man_pmi),
            )
            .route(
                "/china_fx_reserves_yearly",
                web::get().to(get_macro_china_fx_reserves_yearly),
            )
            .route(
                "/usa_adp_employment",
                web::get().to(get_macro_usa_adp_employment),
            )
            .route(
                "/usa_initial_jobless",
                web::get().to(get_macro_usa_initial_jobless),
            )
            .route("/usa_ppi", web::get().to(get_macro_usa_ppi))
            .route("/usa_ism_pmi", web::get().to(get_macro_usa_ism_pmi))
            .route(
                "/usa_retail_sales",
                web::get().to(get_macro_usa_retail_sales),
            )
            .route(
                "/usa_industrial_production",
                web::get().to(get_macro_usa_industrial_production),
            )
            .route("/euro_gdp_yoy", web::get().to(get_macro_euro_gdp_yoy))
            .route("/euro_cpi_yoy", web::get().to(get_macro_euro_cpi_yoy))
            .route("/germany_ifo", web::get().to(get_macro_germany_ifo))
            .route(
                "/uk_gdp_quarterly",
                web::get().to(get_macro_uk_gdp_quarterly),
            )
            .route(
                "/australia_unemployment_rate",
                web::get().to(get_macro_australia_unemployment_rate),
            )
            .route("/cons_gold", web::get().to(get_macro_cons_gold))
            .route("/cons_silver", web::get().to(get_macro_cons_silver))
            .route("/cons_opec_month", web::get().to(get_macro_cons_opec_month))
            .route("/usa_cpi_monthly", web::get().to(get_macro_usa_cpi_monthly))
            .route(
                "/usa_core_cpi_monthly",
                web::get().to(get_macro_usa_core_cpi_monthly),
            )
            .route(
                "/usa_core_pce_price",
                web::get().to(get_macro_usa_core_pce_price),
            )
            .route(
                "/usa_trade_balance",
                web::get().to(get_macro_usa_trade_balance),
            )
            .route(
                "/usa_api_crude_stock",
                web::get().to(get_macro_usa_api_crude_stock),
            )
            .route("/usa_pmi", web::get().to(get_macro_usa_pmi))
            .route("/usa_ism_non_pmi", web::get().to(get_macro_usa_ism_non_pmi))
            .route(
                "/usa_house_starts",
                web::get().to(get_macro_usa_house_starts),
            )
            .route(
                "/usa_new_home_sales",
                web::get().to(get_macro_usa_new_home_sales),
            )
            .route(
                "/usa_building_permits",
                web::get().to(get_macro_usa_building_permits),
            )
            .route(
                "/usa_cb_consumer_confidence",
                web::get().to(get_macro_usa_cb_consumer_confidence),
            )
            .route(
                "/usa_michigan_consumer_sentiment",
                web::get().to(get_macro_usa_michigan_consumer_sentiment),
            )
            .route(
                "/euro_industrial_production_mom",
                web::get().to(get_macro_euro_industrial_production_mom),
            )
            .route(
                "/euro_manufacturing_pmi",
                web::get().to(get_macro_euro_manufacturing_pmi),
            )
            .route(
                "/euro_services_pmi",
                web::get().to(get_macro_euro_services_pmi),
            )
            .route(
                "/euro_zew_economic_sentiment",
                web::get().to(get_macro_euro_zew_economic_sentiment),
            )
            .route(
                "/germany_cpi_monthly",
                web::get().to(get_macro_germany_cpi_monthly),
            )
            .route("/germany_gdp", web::get().to(get_macro_germany_gdp))
            .route("/uk_cpi_monthly", web::get().to(get_macro_uk_cpi_monthly))
            .route(
                "/uk_unemployment_rate",
                web::get().to(get_macro_uk_unemployment_rate),
            )
            .route(
                "/australia_retail_rate_monthly",
                web::get().to(get_macro_australia_retail_rate_monthly),
            )
            .route(
                "/australia_ppi_quarterly",
                web::get().to(get_macro_australia_ppi_quarterly),
            )
            .route(
                "/canada_unemployment_rate",
                web::get().to(get_macro_canada_unemployment_rate),
            )
            .route(
                "/japan_cpi_yearly",
                web::get().to(get_macro_japan_cpi_yearly),
            )
            .route(
                "/swiss_cpi_yearly",
                web::get().to(get_macro_swiss_cpi_yearly),
            )
            .route("/swiss_svme", web::get().to(get_macro_swiss_svme))
            .route(
                "/china_urban_unemployment",
                web::get().to(get_macro_china_urban_unemployment),
            )
            .route(
                "/china_consumer_goods_retail",
                web::get().to(get_macro_china_consumer_goods_retail),
            )
            .route(
                "/china_cpi_monthly",
                web::get().to(get_macro_china_cpi_monthly),
            )
            .route(
                "/china_ppi_yearly",
                web::get().to(get_macro_china_ppi_yearly),
            )
            .route(
                "/china_pmi_yearly",
                web::get().to(get_macro_china_pmi_yearly),
            )
            .route("/china_m2_yearly", web::get().to(get_macro_china_m2_yearly))
            .route(
                "/usa_pending_home_sales",
                web::get().to(get_macro_usa_pending_home_sales),
            )
            .route(
                "/usa_exist_home_sales",
                web::get().to(get_macro_usa_exist_home_sales),
            )
            .route(
                "/usa_business_inventories",
                web::get().to(get_macro_usa_business_inventories),
            )
            .route(
                "/usa_factory_orders",
                web::get().to(get_macro_usa_factory_orders),
            )
            .route(
                "/canada_cpi_yearly",
                web::get().to(get_macro_canada_cpi_yearly),
            )
            .route(
                "/australia_cpi_quarterly",
                web::get().to(get_macro_australia_cpi_quarterly),
            )
            .route("/uk_trade", web::get().to(get_macro_uk_trade))
            .route(
                "/japan_core_cpi_yearly",
                web::get().to(get_macro_japan_core_cpi_yearly),
            )
            .route("/stock_finance", web::get().to(get_macro_stock_finance))
            .route("/china_hk_cpi", web::get().to(get_macro_china_hk_cpi))
            .route(
                "/china_hk_rate_of_unemployment",
                web::get().to(get_macro_china_hk_rate_of_unemployment),
            )
            .route("/china_hk_gbp", web::get().to(get_macro_china_hk_gbp))
            .route(
                "/china_hk_trade_diff_ratio",
                web::get().to(get_macro_china_hk_trade_diff_ratio),
            )
            .route(
                "/euro_deposit_rate",
                web::get().to(get_macro_euro_deposit_rate),
            )
            .route(
                "/euro_marginal_lending_rate",
                web::get().to(get_macro_euro_marginal_lending_rate),
            )
            .route(
                "/bank_canada_interest_rate",
                web::get().to(get_macro_bank_canada_interest_rate),
            )
            .route(
                "/usa_durable_goods_orders",
                web::get().to(get_macro_usa_durable_goods_orders),
            )
            .route(
                "/usa_personal_spending",
                web::get().to(get_macro_usa_personal_spending),
            )
            .route("/china_gdzctz", web::get().to(get_macro_china_gdzctz))
            .route("/china_hgjck", web::get().to(get_macro_china_hgjck))
            .route("/china_czsr", web::get().to(get_macro_china_czsr))
            .route("/china_whxd", web::get().to(get_macro_china_whxd))
            .route("/china_xfzxx", web::get().to(get_macro_china_xfzxx))
            .route(
                "/china_reserve_requirement_ratio",
                web::get().to(get_macro_china_reserve_requirement_ratio),
            )
            .route(
                "/canada_retail_rate_monthly",
                web::get().to(get_macro_canada_retail_rate_monthly),
            )
            .route(
                "/germany_retail_sale_monthly",
                web::get().to(get_macro_germany_retail_sale_monthly),
            )
            .route(
                "/uk_retail_monthly",
                web::get().to(get_macro_uk_retail_monthly),
            )
            .route("/swiss_trade", web::get().to(get_macro_swiss_trade))
            .route(
                "/germany_trade_adjusted",
                web::get().to(get_macro_germany_trade_adjusted),
            )
            .route("/canada_trade", web::get().to(get_macro_canada_trade))
            .route(
                "/swiss_gbd_yearly",
                web::get().to(get_macro_swiss_gbd_yearly),
            )
            .route(
                "/uk_halifax_monthly",
                web::get().to(get_macro_uk_halifax_monthly),
            )
            .route(
                "/uk_halifax_yearly",
                web::get().to(get_macro_uk_halifax_yearly),
            )
            .route(
                "/uk_rightmove_monthly",
                web::get().to(get_macro_uk_rightmove_monthly),
            )
            .route(
                "/uk_rightmove_yearly",
                web::get().to(get_macro_uk_rightmove_yearly),
            )
            .route(
                "/germany_retail_sale_yearly",
                web::get().to(get_macro_germany_retail_sale_yearly),
            )
            .route(
                "/canada_new_house_rate",
                web::get().to(get_macro_canada_new_house_rate),
            )
            .route(
                "/canada_bank_rate",
                web::get().to(get_macro_canada_bank_rate),
            )
            .route(
                "/china_hk_building_volume",
                web::get().to(get_macro_china_hk_building_volume),
            )
            .route(
                "/china_hk_building_amount",
                web::get().to(get_macro_china_hk_building_amount),
            )
            .route(
                "/canada_core_cpi_yearly",
                web::get().to(get_macro_canada_core_cpi_yearly),
            )
            .route(
                "/canada_core_cpi_monthly",
                web::get().to(get_macro_canada_core_cpi_monthly),
            )
            .route(
                "/canada_cpi_monthly",
                web::get().to(get_macro_canada_cpi_monthly),
            )
            .route(
                "/uk_core_cpi_yearly",
                web::get().to(get_macro_uk_core_cpi_yearly),
            )
            .route(
                "/uk_core_cpi_monthly",
                web::get().to(get_macro_uk_core_cpi_monthly),
            )
            .route("/uk_cpi_yearly", web::get().to(get_macro_uk_cpi_yearly))
            .route(
                "/germany_gdp_yearly",
                web::get().to(get_macro_germany_gdp_yearly),
            )
            .route("/usa_rig_count", web::get().to(get_macro_usa_rig_count))
            .route(
                "/usa_eia_crude_rate",
                web::get().to(get_macro_usa_eia_crude_rate),
            )
            .route("/rmb_loan", web::get().to(get_macro_rmb_loan))
            .route("/rmb_deposit", web::get().to(get_macro_rmb_deposit))
            .route("/info_ws", web::get().to(get_macro_info_ws)),
    );
}
