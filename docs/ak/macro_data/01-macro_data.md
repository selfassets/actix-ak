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

## AkShare `macro` 包中的东方财富数据集

以下接口按 AkShare 函数名提供宏观数据。支持函数名见下表；返回字段按数据源结构或对应接口列名组织，分页行为按各数据源处理。

**URL**：`/api/v1/ak/macro/akshare/{function}`
**Method**：`GET`

| `function` | 数据集 |
|---|---|
| `macro_australia_bank_rate` | 澳大利亚央行利率 |
| `macro_australia_cpi_qoq` | 澳大利亚 CPI 季率 |
| `macro_australia_cpi_yoy` | 澳大利亚 CPI 年率 |
| `macro_australia_ppi_qoq` | 澳大利亚 PPI 季率 |
| `macro_australia_retail_sales_mom` | 澳大利亚零售销售月率 |
| `macro_australia_trade` | 澳大利亚贸易帐 |
| `macro_australia_unemployment_rate` | 澳大利亚失业率 |
| `macro_canada_bank_rate` | 加拿大央行利率 |
| `macro_canada_core_cpi_mom` | 加拿大核心 CPI 月率 |
| `macro_canada_core_cpi_yoy` | 加拿大核心 CPI 年率 |
| `macro_canada_cpi_mom` | 加拿大 CPI 月率 |
| `macro_canada_cpi_yoy` | 加拿大 CPI 年率 |
| `macro_canada_gdp_mom` | 加拿大 GDP 月率 |
| `macro_canada_house_starts` | 加拿大新屋开工 |
| `macro_canada_retail_sales_mom` | 加拿大零售销售月率 |
| `macro_canada_trade` | 加拿大贸易帐 |
| `macro_canada_unemployment_rate` | 加拿大失业率 |
| `macro_china_agricultural_index` | 中国农产品指数 |
| `macro_china_agricultural_product` | 中国农产品批发价格 |
| `macro_china_bank_financing` | 中国银行融资数据 |
| `macro_china_bdti_index` | BDTI 指数 |
| `macro_china_bsi_index` | BSI 指数 |
| `macro_china_cgpi` | 中国企业商品价格指数 |
| `macro_china_commodity_price_index` | 中国大宗商品价格指数 |
| `macro_china_construction_index` | 中国建筑业景气指数 |
| `macro_china_construction_price_index` | 中国建材价格指数 |
| `macro_china_consumer_confidence` | 中国消费者信心指数 |
| `macro_china_consumer_goods_retail` | 中国社会消费品零售总额 |
| `macro_china_cpi` | 中国 CPI |
| `macro_china_customs_trade` | 中国海关进出口数据 |
| `macro_china_deposit` | 中国外汇存款 |
| `macro_china_energy_index` | 中国能源指数 |
| `macro_china_enterprise_boom_index` | 中国企业景气指数 |
| `macro_china_fdi` | 中国外商直接投资 |
| `macro_china_fiscal_revenue` | 中国财政收入 |
| `macro_china_fixed_asset_investment` | 中国固定资产投资 |
| `macro_china_fx_gold_em` | 中国黄金及外汇储备 |
| `macro_china_fx_loan` | 中国外汇贷款 |
| `macro_china_gdp` | 中国 GDP |
| `macro_china_industrial_value_added` | 中国规模以上工业增加值 |
| `macro_china_insurance_income` | 中国保险业收入 |
| `macro_china_lpi_index` | 中国物流业景气指数 |
| `macro_china_mobile_number` | 中国移动通信用户数据 |
| `macro_china_money_supply_em` | 中国货币供应量 |
| `macro_china_national_tax_receipts` | 中国税收收入 |
| `macro_china_new_financial_credit` | 中国新增信贷 |
| `macro_china_new_house_price` | 中国新建住宅价格 |
| `macro_china_pmi` | 中国 PMI |
| `macro_china_ppi` | 中国 PPI |
| `macro_china_real_estate` | 中国房地产指数 |
| `macro_china_reserve_requirement_ratio` | 中国存款准备金率 |
| `macro_china_stock_market_cap` | 中国股票市场统计 |
| `macro_china_vegetable_basket` | 中国菜篮子产品批发价格 |
| `macro_china_yw_electronic_index` | 义乌小商品电子指数 |
| `macro_usa_cpi_yoy` | 美国 CPI 年率 |
| `macro_usa_pending_home_sales_em` | 美国成屋签约销售指数 |
| `macro_uk_halifax_mom` | 英国 Halifax 房价月率 |
| `macro_uk_halifax_yoy` | 英国 Halifax 房价年率 |
| `macro_uk_trade` | 英国贸易帐 |
| `macro_uk_bank_rate` | 英国央行利率 |
| `macro_uk_core_cpi_yoy` | 英国核心 CPI 年率 |
| `macro_uk_core_cpi_mom` | 英国核心 CPI 月率 |
| `macro_uk_cpi_yoy` | 英国 CPI 年率 |
| `macro_uk_cpi_mom` | 英国 CPI 月率 |
| `macro_uk_retail_sales_mom` | 英国零售销售月率 |
| `macro_uk_retail_sales_yoy` | 英国零售销售年率 |
| `macro_uk_rightmove_yoy` | 英国 Rightmove 房价年率 |
| `macro_uk_rightmove_mom` | 英国 Rightmove 房价月率 |
| `macro_uk_gdp_qoq` | 英国 GDP 季率 |
| `macro_uk_gdp_yoy` | 英国 GDP 年率 |
| `macro_uk_unemployment_rate` | 英国失业率 |
| `macro_china_hk_cpi` | 香港 CPI |
| `macro_china_hk_cpi_yoy` | 香港 CPI 年率 |
| `macro_china_hk_unemployment_rate` | 香港失业率 |
| `macro_china_hk_gdp` | 香港 GDP |
| `macro_china_hk_gdp_yoy` | 香港 GDP 年率 |
| `macro_china_hk_building_volume` | 香港楼宇买卖合约数量 |
| `macro_china_hk_building_amount` | 香港楼宇买卖合约成交金额 |
| `macro_china_hk_trade_balance_yoy` | 香港贸易差额年率 |
| `macro_china_hk_ppi_yoy` | 香港 PPI 年率 |
| `macro_japan_bank_rate` | 日本央行利率 |
| `macro_japan_cpi_yoy` | 日本 CPI 年率 |
| `macro_japan_core_cpi_yoy` | 日本核心 CPI 年率 |
| `macro_japan_unemployment_rate` | 日本失业率 |
| `macro_japan_leading_indicator` | 日本领先指标 |
| `macro_swiss_svme` | 瑞士 SVME PMI |
| `macro_swiss_trade` | 瑞士贸易帐 |
| `macro_swiss_cpi_yoy` | 瑞士 CPI 年率 |
| `macro_swiss_gdp_qoq` | 瑞士 GDP 季率 |
| `macro_swiss_gdp_yoy` | 瑞士 GDP 年率 |
| `macro_swiss_bank_rate` | 瑞士央行利率 |
| `macro_germany_ifo` | 德国 IFO 景气指数 |
| `macro_germany_cpi_mom` | 德国 CPI 月率 |
| `macro_germany_cpi_yoy` | 德国 CPI 年率 |
| `macro_germany_trade_adjusted` | 德国贸易帐（季调） |
| `macro_germany_gdp` | 德国 GDP |
| `macro_germany_retail_sales_mom` | 德国零售销售月率 |
| `macro_germany_retail_sales_yoy` | 德国零售销售年率 |
| `macro_germany_zew` | 德国 ZEW 经济景气指数 |
| `macro_usa_ism_pmi_em` | 美国 ISM 制造业 PMI |
| `macro_usa_ism_services_pmi_em` | 美国 ISM 服务业 PMI |
| `macro_usa_non_farm_em` | 美国新增非农就业人数 |
| `macro_usa_trade_balance_em` | 美国贸易差额 |
| `macro_usa_unemployment_rate_em` | 美国失业率 |
| `macro_usa_ppi_mom_em` | 美国 PPI 月率 |
| `macro_usa_core_ppi_mom_em` | 美国核心 PPI 月率 |
| `macro_usa_core_ppi_yoy_em` | 美国核心 PPI 年率 |
| `macro_usa_retail_sales_ex_auto_mom_em` | 美国除汽车外零售销售月率 |
| `macro_usa_retail_sales_mom_em` | 美国零售销售月率 |
| `macro_usa_cpi_mom_em` | 美国 CPI 月率 |
| `macro_usa_core_cpi_mom_em` | 美国核心 CPI 月率 |
| `macro_usa_core_cpi_yoy_em` | 美国核心 CPI 年率 |
| `macro_usa_housing_starts_em` | 美国新屋开工 |
| `macro_usa_michigan_consumer_sentiment_em` | 美国密歇根消费者信心 |
| `macro_usa_existing_home_sales_em` | 美国成屋销售 |
| `macro_usa_durable_goods_orders_mom_em` | 美国耐用品订单月率 |
| `macro_usa_cb_consumer_confidence_em` | 美国消费者信心指数 |
| `macro_usa_gdp_mom_em` | 美国 GDP 月率 |
| `macro_usa_fed_funds_target_upper_em` | 美联储基金利率目标区间上限 |
| `macro_usa_fed_funds_target_lower_em` | 美联储基金利率目标区间下限 |
| `macro_euro_core_hicp_mom_em` | 欧元区核心 HICP 月率 |
| `macro_euro_ecb_rate_em` | 欧洲央行利率 |
| `macro_euro_trade_balance_em` | 欧元区贸易差额 |
| `macro_euro_gdp_yoy_em` | 欧元区 GDP 年率 |
| `macro_china_ai_cx` | 财新 AI 策略指数 |
| `macro_china_awpr_cx` | 财新新经济入职工资溢价 |
| `macro_china_bei_cx` | 财新基石经济指数 |
| `macro_china_cci_cx` | 财新大宗商品指数 |
| `macro_china_ci_cx` | 财新资本投入指数 |
| `macro_china_li_cx` | 财新劳动力投入指数 |
| `macro_china_neaw_cx` | 财新新经济行业入职平均工资 |
| `macro_china_neei_cx` | 财新新动能指数 |
| `macro_china_nei_cx` | 财新中国新经济指数 |
| `macro_china_pmi_composite_cx` | 财新综合 PMI |
| `macro_china_pmi_manufacturing_cx` | 财新制造业 PMI |
| `macro_china_pmi_services_cx` | 财新服务业 PMI |
| `macro_china_qli_cx` | 财新高质量因子指数 |
| `macro_china_ti_cx` | 财新科技投入指数 |
| `macro_calendar_baidu` | 百度经济日历 |
| `macro_calendar_ws` | 华尔街见闻宏观日历 |
| `macro_china_central_bank_balance` | 中国央行货币当局资产负债 |
| `macro_china_freight_index` | 中国航贸运价指数 |
| `macro_china_fx_gold_sina` | 中国央行黄金和外汇储备（新浪） |
| `macro_china_insurance` | 中国保险业经营情况 |
| `macro_china_international_tourism_fx` | 中国国际旅游外汇收入 |
| `macro_china_leverage_nifd` | 中国宏观杠杆率 |
| `macro_china_money_supply_sina` | 中国货币供应量（新浪） |
| `macro_china_passenger_load_factor` | 中国民航客座率及载运率 |
| `macro_china_postal_telecommunicational` | 中国邮电业务基本情况 |
| `macro_china_retail_price_index` | 中国商品零售价格指数 |
| `macro_china_rmb_deposit_ths` | 同花顺人民币存款数据 |
| `macro_china_rmb_loan_ths` | 同花顺人民币贷款数据 |
| `macro_china_social_financing` | 商务部社会融资规模增量 |
| `macro_china_society_electricity` | 中国全社会用电分类情况 |
| `macro_china_society_traffic_volume` | 中国全社会客货运输量 |
| `macro_china_stock_financing_ths` | 同花顺股票筹资 |
| `macro_shipping_bci` | 海岬型运费指数 |
| `macro_shipping_bcti` | 成品油运输指数 |
| `macro_shipping_bdi` | 波罗的海干散货指数 |
| `macro_shipping_bpi` | 巴拿马型运费指数 |
| `macro_usa_crude_production` | 美国原油产量 |
| `macro_china_nbs_nation` | 中国国家统计局全国指标（`kind`、`path` 可选） |
| `macro_china_nbs_region` | 中国国家统计局地区指标（`kind`、`path`、`region` 可选） |
| `macro_china_urban_unemployment` | 中国城镇调查失业率 |

示例：`GET /api/v1/ak/macro/akshare/macro_china_cgpi`

经济日历可附带 `date=YYYYMMDD`，例如 `/api/v1/ak/macro/akshare/macro_calendar_ws?date=20250101`。百度日历会尝试获取所需会话 Cookie；如果上游风控拒绝自动获取，接口返回明确错误。
