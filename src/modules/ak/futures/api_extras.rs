use crate::modules::ak::futures::dto::FuturesExtraQuery;
use crate::modules::ak::futures::service::{
    self, futures_cftc_commodity_commercial_holding_js,
    futures_cftc_commodity_noncommercial_holding_js, futures_cftc_currency_commercial_holding_js,
    futures_cftc_currency_noncommercial_holding_js, futures_cme_metal_volume_js, futures_hog_core,
    futures_hog_cost, futures_hog_supply,
};
use crate::modules::ak::macro_data::dto::MacroItem;
use crate::shared::dto::ApiResponse;
use actix_web::{web, HttpResponse, Result};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

fn rows_as_macro<T: Serialize>(rows: Vec<T>) -> std::result::Result<Vec<MacroItem>, String> {
    rows.into_iter()
        .map(|row| {
            let value = serde_json::to_value(row)
                .map_err(|error| format!("序列化期货数据失败: {error}"))?;
            let Value::Object(data) = value else {
                return Err("期货数据行不是对象".to_string());
            };
            Ok(MacroItem {
                data: data.into_iter().collect::<HashMap<_, _>>(),
            })
        })
        .collect()
}

fn date8<'a>(
    query: &'a FuturesExtraQuery,
    default: &'a str,
) -> std::result::Result<&'a str, String> {
    let date = query.date.as_deref().unwrap_or(default);
    if date.len() != 8 || !date.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("date 格式应为 YYYYMMDD".to_string());
    }
    chrono::NaiveDate::parse_from_str(date, "%Y%m%d")
        .map_err(|_| "date 必须为有效日期".to_string())?;
    Ok(date)
}

fn date6<'a>(
    query: &'a FuturesExtraQuery,
    default: &'a str,
) -> std::result::Result<&'a str, String> {
    let date = query.date.as_deref().unwrap_or(default);
    if date.len() != 6 || !date.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("date 格式应为 YYYYMM".to_string());
    }
    chrono::NaiveDate::parse_from_str(&format!("{date}01"), "%Y%m%d")
        .map_err(|_| "date 必须为有效年月".to_string())?;
    Ok(date)
}

async fn dispatch(
    key: &str,
    query: &FuturesExtraQuery,
) -> std::result::Result<Vec<MacroItem>, String> {
    let symbol = query.symbol.as_deref().unwrap_or_default();
    match key {
        "comex_inventory" => {
            service::futures_comex_inventory(if symbol.is_empty() { "黄金" } else { symbol }).await
        }
        "inventory_em" => service::futures_inventory_em(symbol).await,
        "news_shmet" => {
            service::futures_news_shmet(if symbol.is_empty() { "全部" } else { symbol }).await
        }
        "index_ccidx" => {
            service::futures_index_ccidx(if symbol.is_empty() {
                "中证商品期货指数"
            } else {
                symbol
            })
            .await
        }
        "rule_em" => service::futures_rule_em().await,
        "spot_stock" => {
            service::futures_spot_stock(if symbol.is_empty() { "能源" } else { symbol }).await
        }
        "settlement_price_sgx" => {
            let date = date8(query, "20231107")?;
            service::futures_settlement_price_sgx(date).await
        }
        "global_realtime_em" => service::futures_global_spot_em().await,
        "cftc_currency_noncommercial_holding_js" => {
            futures_cftc_currency_noncommercial_holding_js().await
        }
        "cftc_commodity_noncommercial_holding_js" => {
            futures_cftc_commodity_noncommercial_holding_js().await
        }
        "cftc_currency_commercial_holding_js" => {
            futures_cftc_currency_commercial_holding_js().await
        }
        "cftc_commodity_commercial_holding_js" => {
            futures_cftc_commodity_commercial_holding_js().await
        }
        "cme_metal_volume_js" => futures_cme_metal_volume_js().await,
        "hog_core" => {
            futures_hog_core(if symbol.is_empty() {
                "外三元"
            } else {
                symbol
            })
            .await
        }
        "hog_cost" => futures_hog_cost(if symbol.is_empty() { "玉米" } else { symbol }).await,
        "hog_supply" => {
            futures_hog_supply(if symbol.is_empty() {
                "猪肉批发价"
            } else {
                symbol
            })
            .await
        }
        "hog_spot_price" => service::futures_hog_spot_price().await,
        "global_hist_em" => {
            service::futures_global_hist_em(if symbol.is_empty() { "HG00Y" } else { symbol }).await
        }
        "hist_table_em" => service::futures_hist_table_em().await,
        "hist_em" => {
            service::futures_hist_em(
                if symbol.is_empty() {
                    "热卷主连"
                } else {
                    symbol
                },
                query.period.as_deref().unwrap_or("daily"),
                query.start_date.as_deref().unwrap_or("19900101"),
                query.end_date.as_deref().unwrap_or("20500101"),
            )
            .await
        }
        "fee_js" => service::futures_fee_js(date8(query, "20260213")?).await,
        "rule_change_cec" => {
            service::futures_rule_change_cec(if symbol.is_empty() { "全部" } else { symbol }).await
        }
        "contract_detail_em" => {
            service::futures_contract_detail_em(if symbol.is_empty() { "v2701F" } else { symbol })
                .await
        }
        "spot_sys" => {
            service::futures_spot_sys(
                if symbol.is_empty() { "铜" } else { symbol },
                query.indicator.as_deref().unwrap_or("市场价格"),
            )
            .await
        }
        "contract_info_cffex" => {
            service::futures_contract_info("CFFEX", date8(query, "20240228")?).await
        }
        "contract_info_czce" => {
            service::futures_contract_info("CZCE", date8(query, "20240228")?).await
        }
        "contract_info_dce" => service::futures_contract_info("DCE", "").await,
        "contract_info_gfex" => service::futures_contract_info("GFEX", "").await,
        "contract_info_ine" => {
            service::futures_contract_info("INE", date8(query, "20241129")?).await
        }
        "contract_info_shfe" => {
            service::futures_contract_info("SHFE", date8(query, "20240513")?).await
        }
        "settle_cffex" => service::settle::futures_settle_cffex(date8(query, "20260119")?).await,
        "settle_czce" => service::settle::futures_settle_czce(date8(query, "20260119")?).await,
        "settle_dce" => service::settle::futures_settle_dce(date8(query, "20260119")?).await,
        "settle_gfex" => service::settle::futures_settle_gfex(date8(query, "20260119")?).await,
        "settle_shfe" => service::settle::futures_settle_shfe(date8(query, "20260119")?).await,
        "settle_ine" => service::settle::futures_settle_ine(date8(query, "20260119")?).await,
        "to_spot_shfe" => service::settle::futures_to_spot_shfe(date6(query, "202610")?).await,
        "to_spot_dce" => service::settle::futures_to_spot_dce(date6(query, "202610")?).await,
        "to_spot_czce" => service::settle::futures_to_spot_czce(date8(query, "20231228")?).await,
        "position_rank_dce_other" => {
            let rows = service::futures_dce_position_rank_other(date8(query, "20160104")?)
                .await
                .map_err(|error| error.to_string())?;
            rows_as_macro(rows)
        }
        "position_rank_dce" | "position_rank_gfex" => {
            let date = date8(query, "20260119")?;
            let vars = query.vars.as_deref().map(|value| {
                value
                    .split(',')
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .collect::<Vec<_>>()
            });
            let rows = if key == "position_rank_dce" {
                service::futures_dce_position_rank(date, vars).await
            } else {
                service::futures_gfex_position_rank(date, vars).await
            }
            .map_err(|error| error.to_string())?;
            rows_as_macro(rows)
        }
        "settle" => {
            let date = date8(query, "20260119")?;
            let market = query.market.as_deref().unwrap_or("CFFEX");
            let rows = match market {
                "CFFEX" => service::settle::futures_settle_cffex(date).await,
                "CZCE" => service::settle::futures_settle_czce(date).await,
                "DCE" => service::settle::futures_settle_dce(date).await,
                "GFEX" => service::settle::futures_settle_gfex(date).await,
                "SHFE" => service::settle::futures_settle_shfe(date).await,
                "INE" => service::settle::futures_settle_ine(date).await,
                _ => return Err("market 应为 CFFEX、CZCE、DCE、GFEX、SHFE 或 INE".into()),
            }?;
            Ok(rows)
        }
        "futures_foreign_commodity_subscribe_exchange_symbol" => {
            let rows = service::get_foreign_futures_symbols();
            rows_as_macro(rows)
        }
        "foreign_realtime_sina" => {
            let codes = symbol
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>();
            if codes.is_empty() {
                return Err("symbol 至少需要一个外盘品种代码".into());
            }
            let rows = service::get_foreign_futures_realtime(&codes)
                .await
                .map_err(|error| error.to_string())?;
            rows_as_macro(rows)
        }
        _ => Err(format!("未注册的期货扩展接口: {key}")),
    }
}

async fn response(key: &str, query: web::Query<FuturesExtraQuery>) -> Result<HttpResponse> {
    match dispatch(key, &query).await {
        Ok(rows) => Ok(HttpResponse::Ok().json(ApiResponse::success(rows))),
        Err(error) => {
            Ok(HttpResponse::InternalServerError()
                .json(ApiResponse::<Vec<MacroItem>>::error(error)))
        }
    }
}

macro_rules! define_extra_handler {
    ($name:ident, $path:literal, $key:literal, $description:literal) => {
        #[cfg_attr(
            feature = "swagger",
            utoipa::path(
                get,
                path = $path,
                tag = "futures",
                params(FuturesExtraQuery),
                responses(
                    (status = 200, description = $description, body = ApiResponse<Vec<MacroItem>>),
                    (status = 500, description = "上游数据接口错误")
                )
            )
        )]
        pub async fn $name(query: web::Query<FuturesExtraQuery>) -> Result<HttpResponse> {
            response($key, query).await
        }
    };
}

define_extra_handler!(
    get_comex_inventory,
    "/ak/futures/comex_inventory",
    "comex_inventory",
    "获取 COMEX 库存"
);
define_extra_handler!(
    get_inventory_em,
    "/ak/futures/inventory_em",
    "inventory_em",
    "获取东方财富期货库存"
);
define_extra_handler!(
    get_news_shmet,
    "/ak/futures/news_shmet",
    "news_shmet",
    "获取上海金属网期货资讯"
);
define_extra_handler!(
    get_index_ccidx,
    "/ak/futures/index_ccidx",
    "index_ccidx",
    "获取中证商品期货指数"
);
define_extra_handler!(
    get_rule_em,
    "/ak/futures/rule_em",
    "rule_em",
    "获取东方财富期货交易规则"
);
define_extra_handler!(
    get_spot_stock,
    "/ak/futures/spot_stock",
    "spot_stock",
    "获取期货与现货股票对照"
);
define_extra_handler!(
    get_settlement_price_sgx,
    "/ak/futures/settlement_price_sgx",
    "settlement_price_sgx",
    "获取 SGX 结算价"
);
define_extra_handler!(
    get_global_realtime_em,
    "/ak/futures/global_realtime_em",
    "global_realtime_em",
    "获取国际期货实时行情"
);
define_extra_handler!(
    get_cftc_currency_noncommercial,
    "/ak/futures/cftc_currency_noncommercial_holding_js",
    "cftc_currency_noncommercial_holding_js",
    "获取 CFTC 外汇非商业持仓"
);
define_extra_handler!(
    get_cftc_commodity_noncommercial,
    "/ak/futures/cftc_commodity_noncommercial_holding_js",
    "cftc_commodity_noncommercial_holding_js",
    "获取 CFTC 商品非商业持仓"
);
define_extra_handler!(
    get_cftc_currency_commercial,
    "/ak/futures/cftc_currency_commercial_holding_js",
    "cftc_currency_commercial_holding_js",
    "获取 CFTC 外汇商业持仓"
);
define_extra_handler!(
    get_cftc_commodity_commercial,
    "/ak/futures/cftc_commodity_commercial_holding_js",
    "cftc_commodity_commercial_holding_js",
    "获取 CFTC 商品商业持仓"
);
define_extra_handler!(
    get_cme_metal_volume,
    "/ak/futures/cme_metal_volume_js",
    "cme_metal_volume_js",
    "获取 CME 贵金属成交量"
);
define_extra_handler!(
    get_hog_core,
    "/ak/futures/hog_core",
    "hog_core",
    "获取生猪核心数据"
);
define_extra_handler!(
    get_hog_cost,
    "/ak/futures/hog_cost",
    "hog_cost",
    "获取生猪成本数据"
);
define_extra_handler!(
    get_hog_supply,
    "/ak/futures/hog_supply",
    "hog_supply",
    "获取生猪供应数据"
);
define_extra_handler!(
    get_hog_spot_price,
    "/ak/futures/hog_spot_price",
    "hog_spot_price",
    "获取行情宝生猪市场价格指数"
);
define_extra_handler!(
    get_global_hist_em,
    "/ak/futures/global_hist_em",
    "global_hist_em",
    "获取国际期货历史行情"
);
define_extra_handler!(
    get_hist_table_em,
    "/ak/futures/hist_table_em",
    "hist_table_em",
    "获取东方财富期货合约代码表"
);
define_extra_handler!(
    get_hist_em,
    "/ak/futures/hist_em",
    "hist_em",
    "获取东方财富期货历史行情"
);
define_extra_handler!(
    get_fee_js,
    "/ak/futures/fee_js",
    "fee_js",
    "获取金十期货手续费数据"
);
define_extra_handler!(
    get_rule_change_cec,
    "/ak/futures/rule_change_cec",
    "rule_change_cec",
    "获取 CEC 期货交易参数变更记录"
);
define_extra_handler!(
    get_contract_detail_em,
    "/ak/futures/contract_detail_em",
    "contract_detail_em",
    "获取东方财富期货合约详情"
);
define_extra_handler!(
    get_spot_sys,
    "/ak/futures/spot_sys",
    "spot_sys",
    "获取生意社现期图数据"
);
define_extra_handler!(
    get_contract_info_cffex,
    "/ak/futures/contract_info_cffex",
    "contract_info_cffex",
    "获取中金所合约交易参数"
);
define_extra_handler!(
    get_contract_info_czce,
    "/ak/futures/contract_info_czce",
    "contract_info_czce",
    "获取郑商所合约交易参数"
);
define_extra_handler!(
    get_contract_info_dce,
    "/ak/futures/contract_info_dce",
    "contract_info_dce",
    "获取大商所合约交易参数"
);
define_extra_handler!(
    get_contract_info_gfex,
    "/ak/futures/contract_info_gfex",
    "contract_info_gfex",
    "获取广期所合约交易参数"
);
define_extra_handler!(
    get_contract_info_ine,
    "/ak/futures/contract_info_ine",
    "contract_info_ine",
    "获取能源中心合约交易参数"
);
define_extra_handler!(
    get_contract_info_shfe,
    "/ak/futures/contract_info_shfe",
    "contract_info_shfe",
    "获取上期所合约交易参数"
);
define_extra_handler!(
    get_settle_cffex,
    "/ak/futures/settle/cffex",
    "settle_cffex",
    "获取中金所结算参数"
);
define_extra_handler!(
    get_settle_czce,
    "/ak/futures/settle/czce",
    "settle_czce",
    "获取郑商所结算参数"
);
define_extra_handler!(
    get_settle_dce,
    "/ak/futures/settle/dce",
    "settle_dce",
    "获取大商所结算参数"
);
define_extra_handler!(
    get_settle_gfex,
    "/ak/futures/settle/gfex",
    "settle_gfex",
    "获取广期所结算参数"
);
define_extra_handler!(
    get_settle_shfe,
    "/ak/futures/settle/shfe",
    "settle_shfe",
    "获取上期所结算参数"
);
define_extra_handler!(
    get_settle_ine,
    "/ak/futures/settle/ine",
    "settle_ine",
    "获取能源中心结算参数"
);
define_extra_handler!(
    get_settle,
    "/ak/futures/settle",
    "settle",
    "获取指定交易所结算参数"
);
define_extra_handler!(
    get_to_spot_shfe,
    "/ak/futures/to_spot/shfe",
    "to_spot_shfe",
    "获取上期所期转现数据"
);
define_extra_handler!(
    get_to_spot_dce,
    "/ak/futures/to_spot/dce",
    "to_spot_dce",
    "获取大商所期转现数据"
);
define_extra_handler!(
    get_to_spot_czce,
    "/ak/futures/to_spot/czce",
    "to_spot_czce",
    "获取郑商所期转现数据"
);
define_extra_handler!(
    get_position_rank_dce,
    "/ak/futures/position_rank/dce",
    "position_rank_dce",
    "获取大商所每日持仓排名"
);
define_extra_handler!(
    get_position_rank_dce_other,
    "/ak/futures/position_rank/dce_other",
    "position_rank_dce_other",
    "获取大商所补充持仓排名"
);
define_extra_handler!(
    get_position_rank_gfex,
    "/ak/futures/position_rank/gfex",
    "position_rank_gfex",
    "获取广期所每日持仓排名"
);
define_extra_handler!(
    get_foreign_commodity_symbols,
    "/ak/futures/foreign_commodity_subscribe_exchange_symbol",
    "futures_foreign_commodity_subscribe_exchange_symbol",
    "获取可订阅的外盘期货品种"
);
define_extra_handler!(
    get_foreign_realtime_sina,
    "/ak/futures/foreign_realtime_sina",
    "foreign_realtime_sina",
    "获取新浪外盘期货实时行情"
);

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.route("/comex_inventory", web::get().to(get_comex_inventory))
        .route("/inventory_em", web::get().to(get_inventory_em))
        .route("/news_shmet", web::get().to(get_news_shmet))
        .route("/index_ccidx", web::get().to(get_index_ccidx))
        .route("/rule_em", web::get().to(get_rule_em))
        .route("/spot_stock", web::get().to(get_spot_stock))
        .route(
            "/settlement_price_sgx",
            web::get().to(get_settlement_price_sgx),
        )
        .route("/global_realtime_em", web::get().to(get_global_realtime_em))
        .route(
            "/cftc_currency_noncommercial_holding_js",
            web::get().to(get_cftc_currency_noncommercial),
        )
        .route(
            "/cftc_commodity_noncommercial_holding_js",
            web::get().to(get_cftc_commodity_noncommercial),
        )
        .route(
            "/cftc_currency_commercial_holding_js",
            web::get().to(get_cftc_currency_commercial),
        )
        .route(
            "/cftc_commodity_commercial_holding_js",
            web::get().to(get_cftc_commodity_commercial),
        )
        .route("/cme_metal_volume_js", web::get().to(get_cme_metal_volume))
        .route("/hog_core", web::get().to(get_hog_core))
        .route("/hog_cost", web::get().to(get_hog_cost))
        .route("/hog_supply", web::get().to(get_hog_supply))
        .route("/hog_spot_price", web::get().to(get_hog_spot_price))
        .route("/global_hist_em", web::get().to(get_global_hist_em))
        .route("/hist_table_em", web::get().to(get_hist_table_em))
        .route("/hist_em", web::get().to(get_hist_em))
        .route("/fee_js", web::get().to(get_fee_js))
        .route("/rule_change_cec", web::get().to(get_rule_change_cec))
        .route("/contract_detail_em", web::get().to(get_contract_detail_em))
        .route("/spot_sys", web::get().to(get_spot_sys))
        .route(
            "/contract_info_cffex",
            web::get().to(get_contract_info_cffex),
        )
        .route("/contract_info_czce", web::get().to(get_contract_info_czce))
        .route("/contract_info_dce", web::get().to(get_contract_info_dce))
        .route("/contract_info_gfex", web::get().to(get_contract_info_gfex))
        .route("/contract_info_ine", web::get().to(get_contract_info_ine))
        .route("/contract_info_shfe", web::get().to(get_contract_info_shfe))
        .route("/settle/cffex", web::get().to(get_settle_cffex))
        .route("/settle/czce", web::get().to(get_settle_czce))
        .route("/settle/dce", web::get().to(get_settle_dce))
        .route("/settle/gfex", web::get().to(get_settle_gfex))
        .route("/settle/shfe", web::get().to(get_settle_shfe))
        .route("/settle/ine", web::get().to(get_settle_ine))
        .route("/settle", web::get().to(get_settle))
        .route("/to_spot/shfe", web::get().to(get_to_spot_shfe))
        .route("/to_spot/dce", web::get().to(get_to_spot_dce))
        .route("/to_spot/czce", web::get().to(get_to_spot_czce))
        .route("/position_rank/dce", web::get().to(get_position_rank_dce))
        .route(
            "/position_rank/dce_other",
            web::get().to(get_position_rank_dce_other),
        )
        .route("/position_rank/gfex", web::get().to(get_position_rank_gfex))
        .route(
            "/foreign_commodity_subscribe_exchange_symbol",
            web::get().to(get_foreign_commodity_symbols),
        )
        .route(
            "/foreign_realtime_sina",
            web::get().to(get_foreign_realtime_sina),
        );
}
