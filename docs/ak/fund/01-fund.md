# 基金接口

提供基金名称、行情、净值、规模、评级、持仓、公告和管理人信息等数据。

## 基础路径

`/api/v1/ak/fund`

本模块接口均为 `GET` 请求并需要 Bearer Token。部分接口接受可选的 `symbol` 或 `indicator` 查询参数；具体适用接口和取值以 [Swagger UI](http://localhost:8080/swagger-ui/) 为准。

## 基金名称、行情与净值

| 接口 | 说明 |
| :--- | :--- |
| `/name_em` | 基金名称列表 |
| `/purchase_em` | 基金申购状态 |
| `/etf_spot_em` | ETF 实时行情 |
| `/lof_spot_em` | LOF 实时行情 |
| `/etf_hist_em` | ETF 历史行情 |
| `/lof_hist_em` | LOF 历史行情 |
| `/etf_hist_sina` | 新浪 ETF 历史行情 |
| `/etf_hist_min_em` | 东方财富 ETF 分钟行情 |
| `/lof_hist_min_em` | 东方财富 LOF 分钟行情 |
| `/etf_dividend_sina` | 新浪 ETF 分红数据 |
| `/etf_spot_ths` | 同花顺 ETF 实时行情 |
| `/etf_pcf` | ETF 申购赎回清单 |
| `/etf_holdings_tx` | ETF 成分证券及持仓估值 |
| `/exchange_nav_em` | 场内基金净值列表 |
| `/exchange_nav_hist_em` | 场内基金历史净值 |
| `/financial_nav_hist_em` | 理财型基金历史净值 |
| `/graded_nav_hist_em` | 分级基金历史净值 |
| `/hk_fund_hist_em` | 香港基金历史净值或分红明细 |
| `/open_nav_em` | 开放式基金净值列表 |
| `/open_fund_info_em` | 单只开放式基金净值或收益走势 |
| `/money_yield_em` | 货币基金收益排行 |
| `/money_yield_hist_em` | 单只货币基金历史收益 |
| `/open_fund_daily_em` | 开放式基金每日净值 |
| `/money_fund_daily_em` | 货币型基金每日收益 |
| `/reits_spot_em` | REITs 实时行情 |
| `/reits_hist_em` | REITs 日线行情 |
| `/reits_hist_min_em` | REITs 分钟行情 |
| `/value_estimation_em` | 基金净值估算 |
| `/info_index_em` | 基金指数信息 |
| `/overview_em` | 基金市场概况 |
| `/info_ths` | 同花顺基金信息 |
| `/individual_basic_info_xq` | 雪球基金基本信息 |
| `/individual_achievement_xq` | 雪球基金业绩表现 |
| `/individual_profit_probability_xq` | 雪球基金盈利概率 |
| `/individual_detail_hold_xq` | 雪球基金持仓明细 |
| `/individual_analysis_xq` | 雪球基金综合分析 |
| `/individual_detail_info_xq` | 雪球基金费率及交易规则 |

## 排行、评级与基金经理

| 接口 | 说明 |
| :--- | :--- |
| `/open_fund_rank_em` | 开放式基金排行 |
| `/exchange_rank_em` | 场内基金排行 |
| `/money_rank_em` | 货币型基金排行 |
| `/lcx_rank_em` | 理财型基金排行 |
| `/hk_rank_em` | 香港基金排行 |
| `/rating_all` | 基金评级汇总 |
| `/rating_sh` | 上海证券基金评级 |
| `/rating_zs` | 招商证券基金评级 |
| `/rating_ja` | 济安金信基金评级 |
| `/manager_em` | 基金经理信息 |
| `/amac_member_info` | 基金业协会会员信息 |
| `/amac_manager_info` | 基金业协会管理人信息 |
| `/person_fund_org_list_amac` | 基金业协会私募基金管理人名录 |
| `/person_bond_org_list_amac` | 基金业协会债券投资交易相关人员公示 |
| `/member_sub_info_amac` | 基金业协会会员机构公示 |
| `/manager_classify_info_amac` | 基金业协会管理人分类公示 |
| `/manager_cancelled_info_amac` | 基金业协会注销管理人公示 |
| `/private_fund_info_amac` | 基金业协会私募基金备案信息 |
| `/private_sub_fund_info_amac` | 基金业协会证券公司私募投资基金公示 |
| `/account_info_amac` | 基金业协会基金公司及子公司集合资管产品公示 |
| `/abs_amac` | 基金业协会资产支持专项计划管理人信息 |
| `/aoin_info_amac` | 基金业协会证券公司直投基金公示 |
| `/securities_info_amac` | 基金业协会证券公司集合资管产品公示 |
| `/futures_info_amac` | 基金业协会期货公司集合资管产品公示 |

## 规模、分红与费率

| 接口 | 说明 |
| :--- | :--- |
| `/aum_em` | 基金规模 |
| `/aum_trend_em` | 基金规模变化趋势 |
| `/aum_hist_em` | 基金规模历史数据 |
| `/scale_change_em` | 基金规模变动 |
| `/scale_open_sina` | 新浪开放式基金规模 |
| `/scale_close_sina` | 新浪封闭式基金规模 |
| `/scale_structured_sina` | 新浪分级基金规模 |
| `/scale_daily_szse` | 深交所基金日频规模 |
| `/etf_scale_sse` | 上交所 ETF 规模 |
| `/etf_scale_szse` | 深交所 ETF 规模 |
| `/new_found_em` | 东方财富新发基金 |
| `/new_found_ths` | 同花顺新发基金 |
| `/fh_em` | 基金分红数据 |
| `/fh_rank_em` | 基金分红排行 |
| `/fee_em` | 基金费率 |
| `/cf_em` | 基金现金流数据 |

## 持仓、配置与公告

| 接口 | 说明 |
| :--- | :--- |
| `/portfolio_hold_em` | 基金持仓明细 |
| `/portfolio_bond_hold_em` | 基金债券持仓 |
| `/portfolio_industry_allocation_em` | 基金行业配置 |
| `/portfolio_change_em` | 基金持仓变动 |
| `/hold_structure_em` | 基金持有人结构 |
| `/report_industry_allocation_cninfo` | 巨潮资讯基金行业配置报告 |
| `/report_asset_allocation_cninfo` | 巨潮资讯基金资产配置报告 |
| `/report_stock_cninfo` | 巨潮资讯基金股票持仓报告 |
| `/announcement_dividend_em` | 基金分红公告 |
| `/announcement_report_em` | 基金定期报告公告 |
| `/announcement_personnel_em` | 基金人员变动公告 |
| `/stock_position_lg` | 基金股票持仓排行 |
| `/balance_position_lg` | 基金平衡持仓排行 |
| `/linghuo_position_lg` | 基金灵活持仓排行 |

## ETF 分类

| 接口 | 说明 |
| :--- | :--- |
| `/etf_category_sina` | 新浪 ETF 分类 |
| `/etf_category_ths` | 同花顺 ETF 分类 |
| `/qdii_e_index_jsl` | 集思录 QDII 指数型基金行情 |
| `/qdii_e_commodity_jsl` | 集思录 QDII 商品型基金行情 |
| `/qdii_a_index_jsl` | 集思录 QDII A 类指数基金行情 |
| `/gold_etf_holding_js` | 金十数据黄金 ETF 持仓 |
| `/silver_etf_holding_js` | 金十数据白银 ETF 持仓 |

`/etf_hist_sina` 保持 AkShare 接口语义，但新浪返回的历史数据依赖 JavaScript 解密；当前 Rust 实现使用东方财富日线数据作为兼容数据源。

## 补充接口参数

未列出的查询参数均为可选，并在省略时使用 AkShare 对应接口的默认值：

| 参数 | 适用接口 | 说明 |
| :--- | :--- | :--- |
| `symbol` | 单只基金、ETF、LOF、REITs、雪球及协会分类接口 | 基金代码；ETF 新浪接口使用带市场前缀代码，如 `sh510050` |
| `fund` | `/exchange_nav_hist_em` | 场内基金代码 |
| `indicator` | `/open_fund_info_em`、`/hk_fund_hist_em` | 净值/收益走势、历史净值或分红明细等指标 |
| `period` | `/open_fund_info_em`、ETF/LOF 分钟行情 | 净值区间或分钟周期 |
| `adjust` | ETF/LOF 分钟行情 | 复权方式 |
| `start_date`、`end_date` | 历史行情、场内净值及 `/scale_daily_szse` | 查询日期范围；日期格式依接口而异。`/scale_daily_szse` 不接受超过 6 个月的范围 |
| `date` | `/etf_spot_ths` | 同花顺行情日期，默认当天 |
| `start_page`、`end_page` | `/private_fund_info_amac` | 私募基金备案分页范围 |
| `Cookie` 请求头 | 集思录 QDII 接口 | 可选的集思录登录 Cookie；未登录时上游可能只返回部分数据。为避免凭据出现在 URL 中，不接受 Cookie 查询参数 |

基金业协会接口以其公开查询结果为准；深交所规模接口支持 `symbol=ETF`、`LOF` 或 `REITS`。
以上列表覆盖 Python `akshare/fund` 中公开的数据接口。调用示例：

```bash
curl "http://localhost:8080/api/v1/ak/fund/etf_spot_em" \
  -H "Authorization: Bearer <token>"
```
