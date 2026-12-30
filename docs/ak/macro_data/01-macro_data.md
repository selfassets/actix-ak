# 宏观经济数据接口

提供中国核心宏观经济指标（GDP、CPI、PPI、PMI、LPR、社会融资规模、M2 货币供应量等）数据。

## 基础路径

`/api/v1/ak/macro`

---

## 1. 中国 GDP 增长数据

- **URL**: `/api/v1/ak/macro/china_gdp`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 2. 中国 CPI 居民消费价格指数

- **URL**: `/api/v1/ak/macro/china_cpi`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 3. 中国 PPI 工业生产者出厂价格指数

- **URL**: `/api/v1/ak/macro/china_ppi`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 4. 中国官方 PMI 采购经理人指数

- **URL**: `/api/v1/ak/macro/china_pmi`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 5. 中国社会融资规模

- **URL**: `/api/v1/ak/macro/china_shrzgm`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 6. 中国 M2 货币供应量

- **URL**: `/api/v1/ak/macro/china_m2`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 7. 中国 LPR 贷款市场报价利率

- **URL**: `/api/v1/ak/macro/china_lpr`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 8. 美国非农就业人口变动数据

- **URL**: `/api/v1/ak/macro/usa_non_farm`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 9. 美国失业率数据

- **URL**: `/api/v1/ak/macro/usa_unemployment`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 10. 美国 CPI 消费者物价指数数据

- **URL**: `/api/v1/ak/macro/usa_cpi`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 11. 美国 GDP 增长数据

- **URL**: `/api/v1/ak/macro/usa_gdp`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 12. 中国央行基准利率决议数据

- **URL**: `/api/v1/ak/macro/bank_china_interest_rate`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 13. 美联储基准利率决议数据

- **URL**: `/api/v1/ak/macro/bank_usa_interest_rate`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 14. 欧洲央行基准利率决议数据

- **URL**: `/api/v1/ak/macro/bank_euro_interest_rate`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

---

## 15. 日本央行基准利率决议数据

- **URL**: `/api/v1/ak/macro/bank_japan_interest_rate`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

## 完整接口目录

以下补充列出本模块其余已注册路由。接口均为 `GET` 请求；宏观数据查询参数为可选项，完整参数和响应定义见 [Swagger UI](http://localhost:8080/swagger-ui/)。

```text
GET /api/v1/ak/macro/bank_newzealand_interest_rate
GET /api/v1/ak/macro/bank_switzerland_interest_rate
GET /api/v1/ak/macro/bank_english_interest_rate
GET /api/v1/ak/macro/bank_australia_interest_rate
GET /api/v1/ak/macro/bank_russia_interest_rate
GET /api/v1/ak/macro/bank_india_interest_rate
GET /api/v1/ak/macro/bank_brazil_interest_rate
GET /api/v1/ak/macro/china_exports_yoy
GET /api/v1/ak/macro/china_imports_yoy
GET /api/v1/ak/macro/china_trade_balance
GET /api/v1/ak/macro/china_industrial_production_yoy
GET /api/v1/ak/macro/usa_adp_employment
GET /api/v1/ak/macro/usa_initial_jobless
GET /api/v1/ak/macro/usa_ppi
GET /api/v1/ak/macro/euro_gdp_yoy
GET /api/v1/ak/macro/cons_gold
GET /api/v1/ak/macro/china_cx_pmi_yearly
GET /api/v1/ak/macro/china_cx_services_pmi_yearly
GET /api/v1/ak/macro/china_non_man_pmi
GET /api/v1/ak/macro/china_fx_reserves_yearly
GET /api/v1/ak/macro/usa_ism_pmi
GET /api/v1/ak/macro/usa_retail_sales
GET /api/v1/ak/macro/usa_industrial_production
GET /api/v1/ak/macro/euro_cpi_yoy
GET /api/v1/ak/macro/germany_ifo
GET /api/v1/ak/macro/uk_gdp_quarterly
GET /api/v1/ak/macro/australia_unemployment_rate
GET /api/v1/ak/macro/cons_silver
GET /api/v1/ak/macro/cons_opec_month
GET /api/v1/ak/macro/usa_cpi_monthly
GET /api/v1/ak/macro/usa_core_cpi_monthly
GET /api/v1/ak/macro/usa_core_pce_price
GET /api/v1/ak/macro/usa_trade_balance
GET /api/v1/ak/macro/usa_api_crude_stock
GET /api/v1/ak/macro/usa_pmi
GET /api/v1/ak/macro/usa_ism_non_pmi
GET /api/v1/ak/macro/usa_house_starts
GET /api/v1/ak/macro/usa_new_home_sales
GET /api/v1/ak/macro/usa_building_permits
GET /api/v1/ak/macro/usa_cb_consumer_confidence
GET /api/v1/ak/macro/usa_michigan_consumer_sentiment
GET /api/v1/ak/macro/euro_industrial_production_mom
GET /api/v1/ak/macro/euro_manufacturing_pmi
GET /api/v1/ak/macro/euro_services_pmi
GET /api/v1/ak/macro/euro_zew_economic_sentiment
GET /api/v1/ak/macro/germany_cpi_monthly
GET /api/v1/ak/macro/germany_gdp
GET /api/v1/ak/macro/uk_cpi_monthly
GET /api/v1/ak/macro/uk_unemployment_rate
GET /api/v1/ak/macro/australia_retail_rate_monthly
GET /api/v1/ak/macro/australia_ppi_quarterly
GET /api/v1/ak/macro/canada_unemployment_rate
GET /api/v1/ak/macro/japan_cpi_yearly
GET /api/v1/ak/macro/swiss_cpi_yearly
GET /api/v1/ak/macro/swiss_svme
GET /api/v1/ak/macro/china_urban_unemployment
GET /api/v1/ak/macro/china_consumer_goods_retail
GET /api/v1/ak/macro/china_cpi_monthly
GET /api/v1/ak/macro/china_ppi_yearly
GET /api/v1/ak/macro/china_pmi_yearly
GET /api/v1/ak/macro/china_m2_yearly
GET /api/v1/ak/macro/usa_pending_home_sales
GET /api/v1/ak/macro/usa_exist_home_sales
GET /api/v1/ak/macro/usa_business_inventories
GET /api/v1/ak/macro/usa_factory_orders
GET /api/v1/ak/macro/canada_cpi_yearly
GET /api/v1/ak/macro/australia_cpi_quarterly
GET /api/v1/ak/macro/uk_trade
GET /api/v1/ak/macro/japan_core_cpi_yearly
GET /api/v1/ak/macro/stock_finance
GET /api/v1/ak/macro/china_hk_cpi
GET /api/v1/ak/macro/china_hk_rate_of_unemployment
GET /api/v1/ak/macro/china_hk_gbp
GET /api/v1/ak/macro/china_hk_trade_diff_ratio
GET /api/v1/ak/macro/euro_deposit_rate
GET /api/v1/ak/macro/euro_marginal_lending_rate
GET /api/v1/ak/macro/bank_canada_interest_rate
GET /api/v1/ak/macro/usa_durable_goods_orders
GET /api/v1/ak/macro/usa_personal_spending
GET /api/v1/ak/macro/china_gdzctz
GET /api/v1/ak/macro/china_hgjck
GET /api/v1/ak/macro/china_czsr
GET /api/v1/ak/macro/china_whxd
GET /api/v1/ak/macro/china_xfzxx
GET /api/v1/ak/macro/china_reserve_requirement_ratio
GET /api/v1/ak/macro/canada_retail_rate_monthly
GET /api/v1/ak/macro/germany_retail_sale_monthly
GET /api/v1/ak/macro/uk_retail_monthly
GET /api/v1/ak/macro/swiss_trade
GET /api/v1/ak/macro/germany_trade_adjusted
GET /api/v1/ak/macro/canada_trade
GET /api/v1/ak/macro/swiss_gbd_yearly
GET /api/v1/ak/macro/uk_halifax_monthly
GET /api/v1/ak/macro/uk_halifax_yearly
GET /api/v1/ak/macro/uk_rightmove_monthly
GET /api/v1/ak/macro/uk_rightmove_yearly
GET /api/v1/ak/macro/germany_retail_sale_yearly
GET /api/v1/ak/macro/canada_new_house_rate
GET /api/v1/ak/macro/canada_bank_rate
GET /api/v1/ak/macro/china_hk_building_volume
GET /api/v1/ak/macro/china_hk_building_amount
GET /api/v1/ak/macro/canada_core_cpi_yearly
GET /api/v1/ak/macro/canada_core_cpi_monthly
GET /api/v1/ak/macro/canada_cpi_monthly
GET /api/v1/ak/macro/uk_core_cpi_yearly
GET /api/v1/ak/macro/uk_core_cpi_monthly
GET /api/v1/ak/macro/uk_cpi_yearly
GET /api/v1/ak/macro/germany_gdp_yearly
GET /api/v1/ak/macro/usa_rig_count
GET /api/v1/ak/macro/usa_eia_crude_rate
GET /api/v1/ak/macro/rmb_loan
GET /api/v1/ak/macro/rmb_deposit
GET /api/v1/ak/macro/info_ws
```
