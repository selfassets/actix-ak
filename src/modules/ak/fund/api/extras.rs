use super::*;
use crate::modules::ak::fund::dto::FundExtraQuery;

macro_rules! define_fund_extra_handler {
    ($handler:ident, $api:literal, $key:literal, $description:literal) => {
        #[cfg_attr(
            feature = "swagger",
            utoipa::path(
                get,
                path = $api,
                tag = "fund",
                params(FundExtraQuery),
                responses(
                    (status = 200, description = $description, body = ApiResponse<Vec<crate::modules::ak::macro_data::dto::MacroItem>>)
                )
            )
        )]
        pub async fn $handler(
            request: actix_web::HttpRequest,
            query: web::Query<FundExtraQuery>,
        ) -> Result<HttpResponse> {
            let cookie = match request.headers().get(actix_web::http::header::COOKIE) {
                Some(value) => match value.to_str() {
                    Ok(value) => Some(value),
                    Err(error) => {
                        return Ok(HttpResponse::BadRequest()
                            .json(ApiResponse::<()>::error(format!("Cookie 请求头无效: {error}"))))
                    }
                },
                None => None,
            };
            match dispatch_fund_extra($key, &query.into_inner(), cookie).await {
                Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
                Err(err) => {
                    Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(err)))
                }
            }
        }
    };
}

async fn dispatch_fund_extra(
    key: &str,
    query: &FundExtraQuery,
    cookie: Option<&str>,
) -> std::result::Result<Vec<crate::modules::ak::macro_data::dto::MacroItem>, String> {
    let symbol = query.symbol.as_deref();
    match key {
        "abs_amac" => fund::fund_abs_amac().await,
        "account_info_amac" => fund::fund_account_info_amac().await,
        "aoin_info_amac" => fund::fund_aoin_info_amac().await,
        "etf_dividend_sina" => fund::fund_etf_dividend_sina(symbol.unwrap_or("sh510050")).await,
        "etf_hist_min_em" => {
            fund::fund_etf_hist_min_em(
                symbol.unwrap_or("159707"),
                query.start_date.as_deref().unwrap_or("1979-09-01 09:32:00"),
                query.end_date.as_deref().unwrap_or("2222-01-01 09:32:00"),
                query.period.as_deref().unwrap_or("5"),
                query.adjust.as_deref().unwrap_or(""),
            )
            .await
        }
        "etf_hist_sina" => fund::fund_etf_hist_sina(symbol.unwrap_or("sh510050")).await,
        "etf_holdings_tx" => fund::fund_etf_holdings_tx(symbol.unwrap_or("510300")).await,
        "etf_pcf" => fund::fund_etf_pcf(symbol.unwrap_or("510300")).await,
        "etf_spot_ths" => fund::fund_etf_spot_ths(query.date.as_deref().unwrap_or("")).await,
        "exchange_nav_em" => fund::fund_exchange_nav_em().await,
        "exchange_nav_hist_em" => {
            fund::fund_exchange_nav_hist_em(
                query.fund.as_deref().unwrap_or("511280"),
                query.start_date.as_deref().unwrap_or("20000101"),
                query.end_date.as_deref().unwrap_or("20500101"),
            )
            .await
        }
        "financial_nav_hist_em" => {
            fund::fund_financial_nav_hist_em(symbol.unwrap_or("000134")).await
        }
        "futures_info_amac" => fund::fund_futures_info_amac().await,
        "gold_etf_holding_js" => fund::fund_gold_etf_holding_js().await,
        "graded_nav_hist_em" => fund::fund_graded_nav_hist_em(symbol.unwrap_or("150232")).await,
        "hk_fund_hist_em" => {
            fund::fund_hk_fund_hist_em(
                symbol.unwrap_or("1002200683"),
                query.indicator.as_deref().unwrap_or("历史净值明细"),
            )
            .await
        }
        "individual_detail_info_xq" => fund::fund_individual_detail_info_xq(symbol).await,
        "lof_hist_min_em" => {
            fund::fund_lof_hist_min_em(
                symbol.unwrap_or("166009"),
                query.start_date.as_deref().unwrap_or("1979-09-01 09:32:00"),
                query.end_date.as_deref().unwrap_or("2222-01-01 09:32:00"),
                query.period.as_deref().unwrap_or("5"),
                query.adjust.as_deref().unwrap_or(""),
            )
            .await
        }
        "manager_cancelled_info_amac" => fund::fund_manager_cancelled_info_amac().await,
        "manager_classify_info_amac" => fund::fund_manager_classify_info_amac().await,
        "member_sub_info_amac" => fund::fund_member_sub_info_amac().await,
        "money_yield_em" => fund::fund_money_yield_em().await,
        "money_yield_hist_em" => fund::fund_money_yield_hist_em(symbol.unwrap_or("000009")).await,
        "open_fund_info_em" => {
            fund::fund_open_fund_info_em(
                symbol.unwrap_or("710001"),
                query.indicator.as_deref().unwrap_or("单位净值走势"),
                query.period.as_deref().unwrap_or("成立来"),
            )
            .await
        }
        "open_nav_em" => fund::fund_open_nav_em().await,
        "person_bond_org_list_amac" => fund::fund_person_bond_org_list_amac().await,
        "person_fund_org_list_amac" => fund::fund_person_fund_org_list_amac(symbol).await,
        "private_fund_info_amac" => {
            fund::fund_private_fund_info_amac(
                query.start_page.as_deref(),
                query.end_page.as_deref(),
            )
            .await
        }
        "private_sub_fund_info_amac" => fund::fund_private_sub_fund_info_amac().await,
        "qdii_a_index_jsl" => fund::fund_qdii_a_index_jsl(cookie).await,
        "qdii_e_commodity_jsl" => fund::fund_qdii_e_commodity_jsl(cookie).await,
        "qdii_e_index_jsl" => fund::fund_qdii_e_index_jsl(cookie).await,
        "reits_hist_em" => fund::fund_reits_hist_em(symbol.unwrap_or("508097")).await,
        "reits_hist_min_em" => fund::fund_reits_hist_min_em(symbol.unwrap_or("508097")).await,
        "reits_spot_em" => fund::fund_reits_spot_em().await,
        "scale_daily_szse" => {
            fund::fund_scale_daily_szse(
                query.start_date.as_deref(),
                query.end_date.as_deref(),
                symbol,
            )
            .await
        }
        "scale_structured_sina" => fund::fund_scale_structured_sina().await,
        "securities_info_amac" => fund::fund_securities_info_amac().await,
        "silver_etf_holding_js" => fund::fund_silver_etf_holding_js().await,
        _ => Err(format!("未注册的基金接口: {key}")),
    }
}

define_fund_extra_handler!(
    get_fund_abs_amac,
    "/ak/fund/abs_amac",
    "abs_amac",
    "获取基金业协会资产支持专项计划管理人信息"
);
define_fund_extra_handler!(
    get_fund_account_info_amac,
    "/ak/fund/account_info_amac",
    "account_info_amac",
    "获取基金业协会基金公司及子公司集合资管产品公示"
);
define_fund_extra_handler!(
    get_fund_aoin_info_amac,
    "/ak/fund/aoin_info_amac",
    "aoin_info_amac",
    "获取基金业协会证券公司直投基金公示"
);
define_fund_extra_handler!(
    get_fund_etf_dividend_sina,
    "/ak/fund/etf_dividend_sina",
    "etf_dividend_sina",
    "获取新浪 ETF 分红数据"
);
define_fund_extra_handler!(
    get_fund_etf_hist_min_em,
    "/ak/fund/etf_hist_min_em",
    "etf_hist_min_em",
    "获取东方财富 ETF 分钟行情"
);
define_fund_extra_handler!(
    get_fund_etf_hist_sina,
    "/ak/fund/etf_hist_sina",
    "etf_hist_sina",
    "获取新浪 ETF 历史行情"
);
define_fund_extra_handler!(
    get_fund_etf_holdings_tx,
    "/ak/fund/etf_holdings_tx",
    "etf_holdings_tx",
    "获取 ETF 成分证券及持仓估值"
);
define_fund_extra_handler!(
    get_fund_etf_pcf,
    "/ak/fund/etf_pcf",
    "etf_pcf",
    "获取 ETF 申购赎回清单"
);
define_fund_extra_handler!(
    get_fund_etf_spot_ths,
    "/ak/fund/etf_spot_ths",
    "etf_spot_ths",
    "获取同花顺 ETF 实时行情"
);
define_fund_extra_handler!(
    get_fund_exchange_nav_em,
    "/ak/fund/exchange_nav_em",
    "exchange_nav_em",
    "获取东方财富场内基金净值列表"
);
define_fund_extra_handler!(
    get_fund_exchange_nav_hist_em,
    "/ak/fund/exchange_nav_hist_em",
    "exchange_nav_hist_em",
    "获取东方财富场内基金历史净值"
);
define_fund_extra_handler!(
    get_fund_financial_nav_hist_em,
    "/ak/fund/financial_nav_hist_em",
    "financial_nav_hist_em",
    "获取东方财富理财型基金历史净值"
);
define_fund_extra_handler!(
    get_fund_futures_info_amac,
    "/ak/fund/futures_info_amac",
    "futures_info_amac",
    "获取基金业协会期货公司集合资管产品公示"
);
define_fund_extra_handler!(
    get_fund_gold_etf_holding_js,
    "/ak/fund/gold_etf_holding_js",
    "gold_etf_holding_js",
    "获取金十数据黄金 ETF 持仓"
);
define_fund_extra_handler!(
    get_fund_graded_nav_hist_em,
    "/ak/fund/graded_nav_hist_em",
    "graded_nav_hist_em",
    "获取东方财富分级基金历史净值"
);
define_fund_extra_handler!(
    get_fund_hk_fund_hist_em,
    "/ak/fund/hk_fund_hist_em",
    "hk_fund_hist_em",
    "获取东方财富香港基金历史净值或分红"
);
define_fund_extra_handler!(
    get_fund_individual_detail_info_xq,
    "/ak/fund/individual_detail_info_xq",
    "individual_detail_info_xq",
    "获取雪球基金详细信息"
);
define_fund_extra_handler!(
    get_fund_lof_hist_min_em,
    "/ak/fund/lof_hist_min_em",
    "lof_hist_min_em",
    "获取东方财富 LOF 分钟行情"
);
define_fund_extra_handler!(
    get_fund_manager_cancelled_info_amac,
    "/ak/fund/manager_cancelled_info_amac",
    "manager_cancelled_info_amac",
    "获取基金业协会注销管理人公示信息"
);
define_fund_extra_handler!(
    get_fund_manager_classify_info_amac,
    "/ak/fund/manager_classify_info_amac",
    "manager_classify_info_amac",
    "获取基金业协会管理人分类公示信息"
);
define_fund_extra_handler!(
    get_fund_member_sub_info_amac,
    "/ak/fund/member_sub_info_amac",
    "member_sub_info_amac",
    "获取基金业协会会员机构公示信息"
);
define_fund_extra_handler!(
    get_fund_money_yield_em,
    "/ak/fund/money_yield_em",
    "money_yield_em",
    "获取东方财富货币基金收益排行"
);
define_fund_extra_handler!(
    get_fund_money_yield_hist_em,
    "/ak/fund/money_yield_hist_em",
    "money_yield_hist_em",
    "获取东方财富货币基金历史收益"
);
define_fund_extra_handler!(
    get_fund_open_fund_info_em,
    "/ak/fund/open_fund_info_em",
    "open_fund_info_em",
    "获取东方财富开放式基金净值或收益走势"
);
define_fund_extra_handler!(
    get_fund_open_nav_em,
    "/ak/fund/open_nav_em",
    "open_nav_em",
    "获取东方财富开放式基金净值列表"
);
define_fund_extra_handler!(
    get_fund_person_bond_org_list_amac,
    "/ak/fund/person_bond_org_list_amac",
    "person_bond_org_list_amac",
    "获取基金业协会债券投资交易相关人员公示"
);
define_fund_extra_handler!(
    get_fund_person_fund_org_list_amac,
    "/ak/fund/person_fund_org_list_amac",
    "person_fund_org_list_amac",
    "获取基金业协会私募基金管理人名录"
);
define_fund_extra_handler!(
    get_fund_private_fund_info_amac,
    "/ak/fund/private_fund_info_amac",
    "private_fund_info_amac",
    "获取基金业协会私募基金备案信息"
);
define_fund_extra_handler!(
    get_fund_private_sub_fund_info_amac,
    "/ak/fund/private_sub_fund_info_amac",
    "private_sub_fund_info_amac",
    "获取基金业协会证券公司私募投资基金公示"
);
define_fund_extra_handler!(
    get_fund_qdii_a_index_jsl,
    "/ak/fund/qdii_a_index_jsl",
    "qdii_a_index_jsl",
    "获取集思录 QDII 指数 A 类基金行情"
);
define_fund_extra_handler!(
    get_fund_qdii_e_commodity_jsl,
    "/ak/fund/qdii_e_commodity_jsl",
    "qdii_e_commodity_jsl",
    "获取集思录 QDII 商品型基金行情"
);
define_fund_extra_handler!(
    get_fund_qdii_e_index_jsl,
    "/ak/fund/qdii_e_index_jsl",
    "qdii_e_index_jsl",
    "获取集思录 QDII 指数型基金行情"
);
define_fund_extra_handler!(
    get_fund_reits_hist_em,
    "/ak/fund/reits_hist_em",
    "reits_hist_em",
    "获取东方财富 REITs 历史行情"
);
define_fund_extra_handler!(
    get_fund_reits_hist_min_em,
    "/ak/fund/reits_hist_min_em",
    "reits_hist_min_em",
    "获取东方财富 REITs 分钟行情"
);
define_fund_extra_handler!(
    get_fund_reits_spot_em,
    "/ak/fund/reits_spot_em",
    "reits_spot_em",
    "获取东方财富 REITs 实时行情"
);
define_fund_extra_handler!(
    get_fund_scale_daily_szse,
    "/ak/fund/scale_daily_szse",
    "scale_daily_szse",
    "获取深交所基金日频规模数据"
);
define_fund_extra_handler!(
    get_fund_scale_structured_sina,
    "/ak/fund/scale_structured_sina",
    "scale_structured_sina",
    "获取新浪分级基金规模数据"
);
define_fund_extra_handler!(
    get_fund_securities_info_amac,
    "/ak/fund/securities_info_amac",
    "securities_info_amac",
    "获取基金业协会证券公司集合资管产品公示"
);
define_fund_extra_handler!(
    get_fund_silver_etf_holding_js,
    "/ak/fund/silver_etf_holding_js",
    "silver_etf_holding_js",
    "获取金十数据白银 ETF 持仓"
);
