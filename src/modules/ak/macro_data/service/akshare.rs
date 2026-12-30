use crate::modules::ak::macro_data::dto::MacroItem;
use std::collections::HashMap;

struct MacroSource {
    function: &'static str,
    report_name: &'static str,
    indicator_id: Option<&'static str>,
}

const SOURCES: &[MacroSource] = &[
    MacroSource {
        function: "macro_australia_bank_rate",
        report_name: "RPT_ECONOMICVALUE_AUSTRALIA",
        indicator_id: Some("EMG00342255"),
    },
    MacroSource {
        function: "macro_australia_cpi_qoq",
        report_name: "RPT_ECONOMICVALUE_AUSTRALIA",
        indicator_id: Some("EMG00101104"),
    },
    MacroSource {
        function: "macro_australia_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_AUSTRALIA",
        indicator_id: Some("EMG00101093"),
    },
    MacroSource {
        function: "macro_australia_ppi_qoq",
        report_name: "RPT_ECONOMICVALUE_AUSTRALIA",
        indicator_id: Some("EMG00152722"),
    },
    MacroSource {
        function: "macro_australia_retail_sales_mom",
        report_name: "RPT_ECONOMICVALUE_AUSTRALIA",
        indicator_id: Some("EMG00152903"),
    },
    MacroSource {
        function: "macro_australia_trade",
        report_name: "RPT_ECONOMICVALUE_AUSTRALIA",
        indicator_id: Some("EMG00152793"),
    },
    MacroSource {
        function: "macro_australia_unemployment_rate",
        report_name: "RPT_ECONOMICVALUE_AUSTRALIA",
        indicator_id: Some("EMG00101141"),
    },
    MacroSource {
        function: "macro_canada_bank_rate",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00342248"),
    },
    MacroSource {
        function: "macro_canada_core_cpi_mom",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00102044"),
    },
    MacroSource {
        function: "macro_canada_core_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00102030"),
    },
    MacroSource {
        function: "macro_canada_cpi_mom",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00158719"),
    },
    MacroSource {
        function: "macro_canada_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00102029"),
    },
    MacroSource {
        function: "macro_canada_gdp_mom",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00159259"),
    },
    MacroSource {
        function: "macro_canada_house_starts",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00342247"),
    },
    MacroSource {
        function: "macro_canada_retail_sales_mom",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG01337094"),
    },
    MacroSource {
        function: "macro_canada_trade",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00102022"),
    },
    MacroSource {
        function: "macro_canada_unemployment_rate",
        report_name: "RPT_ECONOMICVALUE_CA",
        indicator_id: Some("EMG00157746"),
    },
    MacroSource {
        function: "macro_china_agricultural_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00662543"),
    },
    MacroSource {
        function: "macro_china_agricultural_product",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00009274"),
    },
    MacroSource {
        function: "macro_china_bank_financing",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI01516267"),
    },
    MacroSource {
        function: "macro_china_bdti_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00107668"),
    },
    MacroSource {
        function: "macro_china_bsi_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00107667"),
    },
    MacroSource {
        function: "macro_china_cgpi",
        report_name: "RPT_ECONOMY_GOODS_INDEX",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_commodity_price_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00662535"),
    },
    MacroSource {
        function: "macro_china_construction_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00662541"),
    },
    MacroSource {
        function: "macro_china_construction_price_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00237146"),
    },
    MacroSource {
        function: "macro_china_consumer_confidence",
        report_name: "RPT_ECONOMY_FAITH_INDEX",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_consumer_goods_retail",
        report_name: "RPT_ECONOMY_TOTAL_RETAIL",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_cpi",
        report_name: "RPT_ECONOMY_CPI",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_customs_trade",
        report_name: "RPT_ECONOMY_CUSTOMS",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_deposit",
        report_name: "RPT_ECONOMY_FOREX_DEPOSIT",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_energy_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00662539"),
    },
    MacroSource {
        function: "macro_china_enterprise_boom_index",
        report_name: "RPT_ECONOMY_BOOM_INDEX",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_fdi",
        report_name: "RPT_ECONOMY_FDI",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_fiscal_revenue",
        report_name: "RPT_ECONOMY_INCOME",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_fixed_asset_investment",
        report_name: "RPT_ECONOMY_ASSET_INVEST",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_fx_gold_em",
        report_name: "RPT_ECONOMY_GOLD_CURRENCY",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_fx_loan",
        report_name: "RPT_ECONOMY_FOREX_LOAN",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_gdp",
        report_name: "RPT_ECONOMY_GDP",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_industrial_value_added",
        report_name: "RPT_ECONOMY_INDUS_GROW",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_insurance_income",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMM00088870"),
    },
    MacroSource {
        function: "macro_china_lpi_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00352262"),
    },
    MacroSource {
        function: "macro_china_mobile_number",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00225823"),
    },
    MacroSource {
        function: "macro_china_money_supply_em",
        report_name: "RPT_ECONOMY_CURRENCY_SUPPLY",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_national_tax_receipts",
        report_name: "RPT_ECONOMY_TAX",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_new_financial_credit",
        report_name: "RPT_ECONOMY_RMB_LOAN",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_new_house_price",
        report_name: "RPT_ECONOMY_HOUSE_PRICE",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_pmi",
        report_name: "RPT_ECONOMY_PMI",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_ppi",
        report_name: "RPT_ECONOMY_PPI",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_real_estate",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMM00121987"),
    },
    MacroSource {
        function: "macro_china_reserve_requirement_ratio",
        report_name: "RPT_ECONOMY_DEPOSIT_RESERVE",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_stock_market_cap",
        report_name: "RPT_ECONOMY_STOCK_STATISTICS",
        indicator_id: None,
    },
    MacroSource {
        function: "macro_china_vegetable_basket",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00009275"),
    },
    MacroSource {
        function: "macro_china_yw_electronic_index",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00055551"),
    },
    MacroSource {
        function: "macro_usa_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00000733"),
    },
    MacroSource {
        function: "macro_usa_pending_home_sales_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00342249"),
    },
    MacroSource {
        function: "macro_uk_halifax_mom",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00342256"),
    },
    MacroSource {
        function: "macro_uk_halifax_yoy",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00010370"),
    },
    MacroSource {
        function: "macro_uk_trade",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00158309"),
    },
    MacroSource {
        function: "macro_uk_bank_rate",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00342253"),
    },
    MacroSource {
        function: "macro_uk_core_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00010279"),
    },
    MacroSource {
        function: "macro_uk_core_cpi_mom",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00010291"),
    },
    MacroSource {
        function: "macro_uk_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00010267"),
    },
    MacroSource {
        function: "macro_uk_cpi_mom",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00010291"),
    },
    MacroSource {
        function: "macro_uk_retail_sales_mom",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00158298"),
    },
    MacroSource {
        function: "macro_uk_retail_sales_yoy",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00158297"),
    },
    MacroSource {
        function: "macro_uk_rightmove_yoy",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00341608"),
    },
    MacroSource {
        function: "macro_uk_rightmove_mom",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00341607"),
    },
    MacroSource {
        function: "macro_uk_gdp_qoq",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00158277"),
    },
    MacroSource {
        function: "macro_uk_gdp_yoy",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00158276"),
    },
    MacroSource {
        function: "macro_uk_unemployment_rate",
        report_name: "RPT_ECONOMICVALUE_BRITAIN",
        indicator_id: Some("EMG00010348"),
    },
    MacroSource {
        function: "macro_china_hk_cpi",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG01336996"),
    },
    MacroSource {
        function: "macro_china_hk_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG00059282"),
    },
    MacroSource {
        function: "macro_china_hk_unemployment_rate",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG00059647"),
    },
    MacroSource {
        function: "macro_china_hk_gdp",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG01337008"),
    },
    MacroSource {
        function: "macro_china_hk_gdp_yoy",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG01337009"),
    },
    MacroSource {
        function: "macro_china_hk_building_volume",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG00158055"),
    },
    MacroSource {
        function: "macro_china_hk_building_amount",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG00158066"),
    },
    MacroSource {
        function: "macro_china_hk_trade_balance_yoy",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG00157898"),
    },
    MacroSource {
        function: "macro_china_hk_ppi_yoy",
        report_name: "RPT_ECONOMICVALUE_HK",
        indicator_id: Some("EMG00157818"),
    },
    MacroSource {
        function: "macro_japan_bank_rate",
        report_name: "RPT_ECONOMICVALUE_JPAN",
        indicator_id: Some("EMG00342252"),
    },
    MacroSource {
        function: "macro_japan_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_JPAN",
        indicator_id: Some("EMG00005004"),
    },
    MacroSource {
        function: "macro_japan_core_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_JPAN",
        indicator_id: Some("EMG00158099"),
    },
    MacroSource {
        function: "macro_japan_unemployment_rate",
        report_name: "RPT_ECONOMICVALUE_JPAN",
        indicator_id: Some("EMG00005047"),
    },
    MacroSource {
        function: "macro_japan_leading_indicator",
        report_name: "RPT_ECONOMICVALUE_JPAN",
        indicator_id: Some("EMG00005117"),
    },
    MacroSource {
        function: "macro_swiss_svme",
        report_name: "RPT_ECONOMICVALUE_CH",
        indicator_id: Some("EMG00341602"),
    },
    MacroSource {
        function: "macro_swiss_trade",
        report_name: "RPT_ECONOMICVALUE_CH",
        indicator_id: Some("EMG00341603"),
    },
    MacroSource {
        function: "macro_swiss_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_CH",
        indicator_id: Some("EMG00341604"),
    },
    MacroSource {
        function: "macro_swiss_gdp_qoq",
        report_name: "RPT_ECONOMICVALUE_CH",
        indicator_id: Some("EMG00341600"),
    },
    MacroSource {
        function: "macro_swiss_gdp_yoy",
        report_name: "RPT_ECONOMICVALUE_CH",
        indicator_id: Some("EMG00341601"),
    },
    MacroSource {
        function: "macro_swiss_bank_rate",
        report_name: "RPT_ECONOMICVALUE_CH",
        indicator_id: Some("EMG00341606"),
    },
    MacroSource {
        function: "macro_germany_ifo",
        report_name: "RPT_ECONOMICVALUE_GER",
        indicator_id: Some("EMG00179154"),
    },
    MacroSource {
        function: "macro_germany_cpi_mom",
        report_name: "RPT_ECONOMICVALUE_GER",
        indicator_id: Some("EMG00009758"),
    },
    MacroSource {
        function: "macro_germany_cpi_yoy",
        report_name: "RPT_ECONOMICVALUE_GER",
        indicator_id: Some("EMG00009756"),
    },
    MacroSource {
        function: "macro_germany_trade_adjusted",
        report_name: "RPT_ECONOMICVALUE_GER",
        indicator_id: Some("EMG00009753"),
    },
    MacroSource {
        function: "macro_germany_gdp",
        report_name: "RPT_ECONOMICVALUE_GER",
        indicator_id: Some("EMG00009720"),
    },
    MacroSource {
        function: "macro_germany_retail_sales_mom",
        report_name: "RPT_ECONOMICVALUE_GER",
        indicator_id: Some("EMG01333186"),
    },
    MacroSource {
        function: "macro_germany_retail_sales_yoy",
        report_name: "RPT_ECONOMICVALUE_GER",
        indicator_id: Some("EMG01333192"),
    },
    MacroSource {
        function: "macro_germany_zew",
        report_name: "RPT_ECONOMICVALUE_GER",
        indicator_id: Some("EMG00172577"),
    },
    MacroSource {
        function: "macro_usa_ism_pmi_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00002790"),
    },
    MacroSource {
        function: "macro_usa_ism_services_pmi_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00002791"),
    },
    MacroSource {
        function: "macro_usa_non_farm_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00152118"),
    },
    MacroSource {
        function: "macro_usa_trade_balance_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00000700"),
    },
    MacroSource {
        function: "macro_usa_unemployment_rate_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00001039"),
    },
    MacroSource {
        function: "macro_usa_ppi_mom_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00177897"),
    },
    MacroSource {
        function: "macro_usa_core_ppi_mom_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00177909"),
    },
    MacroSource {
        function: "macro_usa_core_ppi_yoy_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00177799"),
    },
    MacroSource {
        function: "macro_usa_retail_sales_ex_auto_mom_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00003722"),
    },
    MacroSource {
        function: "macro_usa_retail_sales_mom_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00003721"),
    },
    MacroSource {
        function: "macro_usa_cpi_mom_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00000770"),
    },
    MacroSource {
        function: "macro_usa_core_cpi_mom_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00000771"),
    },
    MacroSource {
        function: "macro_usa_core_cpi_yoy_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00000746"),
    },
    MacroSource {
        function: "macro_usa_housing_starts_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00003224"),
    },
    MacroSource {
        function: "macro_usa_michigan_consumer_sentiment_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00002846"),
    },
    MacroSource {
        function: "macro_usa_existing_home_sales_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00003078"),
    },
    MacroSource {
        function: "macro_usa_durable_goods_orders_mom_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00342254"),
    },
    MacroSource {
        function: "macro_usa_cb_consumer_confidence_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00002847"),
    },
    MacroSource {
        function: "macro_usa_gdp_mom_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00159633"),
    },
    MacroSource {
        function: "macro_usa_fed_funds_target_upper_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00342250"),
    },
    MacroSource {
        function: "macro_usa_fed_funds_target_lower_em",
        report_name: "RPT_ECONOMICVALUE_USA",
        indicator_id: Some("EMG00358536"),
    },
    MacroSource {
        function: "macro_euro_core_hicp_mom_em",
        report_name: "RPT_ECONOMICVALUE_EURO",
        indicator_id: Some("EMG00008252"),
    },
    MacroSource {
        function: "macro_euro_ecb_rate_em",
        report_name: "RPT_ECONOMICVALUE_EURO",
        indicator_id: Some("EMG00342251"),
    },
    MacroSource {
        function: "macro_euro_trade_balance_em",
        report_name: "RPT_ECONOMICVALUE_EURO",
        indicator_id: Some("EMG01340964"),
    },
    MacroSource {
        function: "macro_euro_gdp_yoy_em",
        report_name: "RPT_ECONOMICVALUE_EURO",
        indicator_id: Some("EMG00007355"),
    },
    MacroSource {
        function: "macro_shipping_bci",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00107666"),
    },
    MacroSource {
        function: "macro_shipping_bdi",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00107664"),
    },
    MacroSource {
        function: "macro_shipping_bpi",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00107665"),
    },
    MacroSource {
        function: "macro_shipping_bcti",
        report_name: "RPT_INDUSTRY_INDEX",
        indicator_id: Some("EMI00107669"),
    },
];

pub const AKSHARE_MACRO_FUNCTIONS: &[&str] = &[
    "macro_australia_bank_rate",
    "macro_australia_cpi_qoq",
    "macro_australia_cpi_yoy",
    "macro_australia_ppi_qoq",
    "macro_australia_retail_sales_mom",
    "macro_australia_trade",
    "macro_australia_unemployment_rate",
    "macro_canada_bank_rate",
    "macro_canada_core_cpi_mom",
    "macro_canada_core_cpi_yoy",
    "macro_canada_cpi_mom",
    "macro_canada_cpi_yoy",
    "macro_canada_gdp_mom",
    "macro_canada_house_starts",
    "macro_canada_retail_sales_mom",
    "macro_canada_trade",
    "macro_canada_unemployment_rate",
    "macro_china_agricultural_index",
    "macro_china_agricultural_product",
    "macro_china_bank_financing",
    "macro_china_bdti_index",
    "macro_china_bsi_index",
    "macro_china_cgpi",
    "macro_china_commodity_price_index",
    "macro_china_construction_index",
    "macro_china_construction_price_index",
    "macro_china_consumer_confidence",
    "macro_china_consumer_goods_retail",
    "macro_china_cpi",
    "macro_china_customs_trade",
    "macro_china_deposit",
    "macro_china_energy_index",
    "macro_china_enterprise_boom_index",
    "macro_china_fdi",
    "macro_china_fiscal_revenue",
    "macro_china_fixed_asset_investment",
    "macro_china_fx_gold_em",
    "macro_china_fx_loan",
    "macro_china_gdp",
    "macro_china_industrial_value_added",
    "macro_china_insurance_income",
    "macro_china_lpi_index",
    "macro_china_mobile_number",
    "macro_china_money_supply_em",
    "macro_china_national_tax_receipts",
    "macro_china_new_financial_credit",
    "macro_china_new_house_price",
    "macro_china_pmi",
    "macro_china_ppi",
    "macro_china_real_estate",
    "macro_china_reserve_requirement_ratio",
    "macro_china_stock_market_cap",
    "macro_china_vegetable_basket",
    "macro_china_yw_electronic_index",
    "macro_usa_cpi_yoy",
    "macro_usa_pending_home_sales_em",
    "macro_uk_halifax_mom",
    "macro_uk_halifax_yoy",
    "macro_uk_trade",
    "macro_uk_bank_rate",
    "macro_uk_core_cpi_yoy",
    "macro_uk_core_cpi_mom",
    "macro_uk_cpi_yoy",
    "macro_uk_cpi_mom",
    "macro_uk_retail_sales_mom",
    "macro_uk_retail_sales_yoy",
    "macro_uk_rightmove_yoy",
    "macro_uk_rightmove_mom",
    "macro_uk_gdp_qoq",
    "macro_uk_gdp_yoy",
    "macro_uk_unemployment_rate",
    "macro_china_hk_cpi",
    "macro_china_hk_cpi_yoy",
    "macro_china_hk_unemployment_rate",
    "macro_china_hk_gdp",
    "macro_china_hk_gdp_yoy",
    "macro_china_hk_building_volume",
    "macro_china_hk_building_amount",
    "macro_china_hk_trade_balance_yoy",
    "macro_china_hk_ppi_yoy",
    "macro_japan_bank_rate",
    "macro_japan_cpi_yoy",
    "macro_japan_core_cpi_yoy",
    "macro_japan_unemployment_rate",
    "macro_japan_leading_indicator",
    "macro_swiss_svme",
    "macro_swiss_trade",
    "macro_swiss_cpi_yoy",
    "macro_swiss_gdp_qoq",
    "macro_swiss_gdp_yoy",
    "macro_swiss_bank_rate",
    "macro_germany_ifo",
    "macro_germany_cpi_mom",
    "macro_germany_cpi_yoy",
    "macro_germany_trade_adjusted",
    "macro_germany_gdp",
    "macro_germany_retail_sales_mom",
    "macro_germany_retail_sales_yoy",
    "macro_germany_zew",
    "macro_usa_ism_pmi_em",
    "macro_usa_ism_services_pmi_em",
    "macro_usa_non_farm_em",
    "macro_usa_trade_balance_em",
    "macro_usa_unemployment_rate_em",
    "macro_usa_ppi_mom_em",
    "macro_usa_core_ppi_mom_em",
    "macro_usa_core_ppi_yoy_em",
    "macro_usa_retail_sales_ex_auto_mom_em",
    "macro_usa_retail_sales_mom_em",
    "macro_usa_cpi_mom_em",
    "macro_usa_core_cpi_mom_em",
    "macro_usa_core_cpi_yoy_em",
    "macro_usa_housing_starts_em",
    "macro_usa_michigan_consumer_sentiment_em",
    "macro_usa_existing_home_sales_em",
    "macro_usa_durable_goods_orders_mom_em",
    "macro_usa_cb_consumer_confidence_em",
    "macro_usa_gdp_mom_em",
    "macro_usa_fed_funds_target_upper_em",
    "macro_usa_fed_funds_target_lower_em",
    "macro_euro_core_hicp_mom_em",
    "macro_euro_ecb_rate_em",
    "macro_euro_trade_balance_em",
    "macro_euro_gdp_yoy_em",
    "macro_shipping_bci",
    "macro_shipping_bdi",
    "macro_shipping_bpi",
    "macro_shipping_bcti",
];

pub fn is_supported_akshare_macro_source(function: &str) -> bool {
    AKSHARE_MACRO_FUNCTIONS.contains(&function)
}

pub async fn fetch_akshare_macro_source(function: &str) -> Result<Vec<MacroItem>, String> {
    let source = SOURCES
        .iter()
        .find(|source| source.function == function)
        .ok_or_else(|| format!("不支持的 AkShare 宏观接口: {function}"))?;

    let mut params = vec![
        ("reportName".to_string(), source.report_name.to_string()),
        ("columns".to_string(), "ALL".to_string()),
        ("pageNumber".to_string(), "1".to_string()),
        ("pageSize".to_string(), "5000".to_string()),
        ("sortColumns".to_string(), "REPORT_DATE".to_string()),
        ("sortTypes".to_string(), "-1".to_string()),
        ("source".to_string(), "WEB".to_string()),
        ("client".to_string(), "WEB".to_string()),
    ];
    if let Some(indicator_id) = source.indicator_id {
        params.push((
            "filter".to_string(),
            format!("(INDICATOR_ID=\"{indicator_id}\")"),
        ));
    }

    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()
        .map_err(|error| format!("构建东方财富 HTTP 客户端失败: {error}"))?
        .get("https://datacenter-web.eastmoney.com/api/data/v1/get")
        .query(&params)
        .send()
        .await
        .map_err(|error| format!("请求东方财富宏观接口失败: {error}"))?;

    if !response.status().is_success() {
        return Err(format!("东方财富宏观接口状态码: {}", response.status()));
    }

    let value: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("解析东方财富宏观接口 JSON 失败: {error}"))?;
    let rows = value
        .get("result")
        .and_then(|result| result.get("data"))
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "东方财富宏观接口缺失 result.data 数组".to_string())?;

    rows.iter()
        .map(|row| {
            let object = row
                .as_object()
                .ok_or_else(|| "东方财富宏观接口返回了非对象数据行".to_string())?;
            Ok(MacroItem {
                data: object
                    .iter()
                    .map(|(key, value)| (key.clone(), value.clone()))
                    .collect::<HashMap<_, _>>(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_functions_match_source_entries() {
        assert_eq!(AKSHARE_MACRO_FUNCTIONS.len(), SOURCES.len());
        for function in AKSHARE_MACRO_FUNCTIONS {
            assert!(SOURCES.iter().any(|source| source.function == *function));
        }
    }

    #[test]
    fn unknown_function_is_not_mapped_to_a_source() {
        assert!(!is_supported_akshare_macro_source("macro_unknown"));
    }
}
