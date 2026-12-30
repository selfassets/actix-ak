//! 美国宏观经济数据服务

use super::*;

/// 8. 美国非农就业人口变动
pub async fn get_macro_usa_non_farm() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("1").await
}

/// 9. 美国失业率
pub async fn get_macro_usa_unemployment() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("2").await
}

/// 10. 美国 CPI 年率/月率
pub async fn get_macro_usa_cpi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("3").await
}

/// 11. 美国 GDP 年化季率
pub async fn get_macro_usa_gdp() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("4").await
}

/// 13. 美联储基准利率决议
pub async fn get_macro_bank_usa_interest_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_macro_report("13").await
}

/// 31. 美国 ADP 就业人数报告
pub async fn get_macro_usa_adp_employment() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("12", "美国ADP就业人数报告").await
}

/// 32. 美国初请失业金人数报告
pub async fn get_macro_usa_initial_jobless() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("19", "美国初请失业金人数报告").await
}

/// 33. 美国 PPI 生产者物价指数报告
pub async fn get_macro_usa_ppi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("37", "美国生产者物价指数报告").await
}

/// 34. 美国 ISM 制造业 PMI 报告
pub async fn get_macro_usa_ism_pmi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("28", "美国ISM制造业PMI报告").await
}

/// 35. 美国零售销售月率报告
pub async fn get_macro_usa_retail_sales() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("39", "美国零售销售月率报告").await
}

/// 36. 美国工业产出月率报告
pub async fn get_macro_usa_industrial_production() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("20", "美国工业产出月率报告").await
}

/// 45. 美国 CPI 月率报告
pub async fn get_macro_usa_cpi_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("9", "美国CPI月率报告").await
}

/// 46. 美国核心 CPI 月率报告
pub async fn get_macro_usa_core_cpi_monthly() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("10", "美国核心CPI月率报告").await
}

/// 47. 美国核心 PCE 物价指数年率报告
pub async fn get_macro_usa_core_pce_price() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("80", "美国核心PCE物价指数年率报告").await
}

/// 48. 美国贸易帐报告
pub async fn get_macro_usa_trade_balance() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("29", "美国贸易帐报告").await
}

/// 49. 美国 API 原油库存报告
pub async fn get_macro_usa_api_crude_stock() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("69", "美国API原油库存报告").await
}

/// 50. 美国 Markit 制造业 PMI 初值报告
pub async fn get_macro_usa_pmi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("74", "美国Markit制造业PMI报告").await
}

/// 51. 美国 ISM 非制造业 PMI 报告
pub async fn get_macro_usa_ism_non_pmi() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("29", "美国ISM非制造业PMI报告").await
}

/// 52. 美国新屋开工总数年化报告
pub async fn get_macro_usa_house_starts() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("17", "美国新屋开工总数年化报告").await
}

/// 53. 美国新屋销售总数年化报告
pub async fn get_macro_usa_new_home_sales() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("32", "美国新屋销售总数年化报告").await
}

/// 54. 美国营建许可总数报告
pub async fn get_macro_usa_building_permits() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("3", "美国营建许可总数报告").await
}

/// 55. 美国谘商会消费者信心指数报告
pub async fn get_macro_usa_cb_consumer_confidence() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("5", "美国谘商会消费者信心指数").await
}

/// 56. 美国密歇根大学消费者信心指数初值报告
pub async fn get_macro_usa_michigan_consumer_sentiment() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("50", "美国密歇根大学消费者信心指数初值报告").await
}

/// 77. 美国成屋签约销售指数报告
pub async fn get_macro_usa_pending_home_sales() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("38", "美国成屋签约销售指数报告").await
}

/// 78. 美国成屋销售总数年化报告
pub async fn get_macro_usa_exist_home_sales() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("14", "美国成屋销售总数年化报告").await
}

/// 79. 美国商业库存月率报告
pub async fn get_macro_usa_business_inventories() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("4", "美国商业库存月率报告").await
}

/// 80. 美国工厂订单月率报告
pub async fn get_macro_usa_factory_orders() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("15", "美国工厂订单月率报告").await
}

/// 93. 美国耐用品订单月率
pub async fn get_macro_usa_durable_goods_orders() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("22", "美国耐用品订单月率报告").await
}

/// 94. 美国个人支出月率
pub async fn get_macro_usa_personal_spending() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("11", "美国个人支出月率报告").await
}

/// 124. 贝克休斯美国钻井总数报告
pub async fn get_macro_usa_rig_count() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("82", "贝克休斯美国钻井总数报告").await
}

/// 125. EIA原油库存油价变动幅报告
pub async fn get_macro_usa_eia_crude_rate() -> Result<Vec<MacroItem>, String> {
    fetch_jin10_interest_rate("71", "EIA原油库存变化报告").await
}
