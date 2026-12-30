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
| `/open_fund_daily_em` | 开放式基金每日净值 |
| `/money_fund_daily_em` | 货币型基金每日收益 |
| `/value_estimation_em` | 基金净值估算 |
| `/info_index_em` | 基金指数信息 |
| `/overview_em` | 基金市场概况 |
| `/info_ths` | 同花顺基金信息 |
| `/individual_basic_info_xq` | 雪球基金基本信息 |
| `/individual_achievement_xq` | 雪球基金业绩表现 |
| `/individual_profit_probability_xq` | 雪球基金盈利概率 |
| `/individual_detail_hold_xq` | 雪球基金持仓明细 |
| `/individual_analysis_xq` | 雪球基金综合分析 |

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

## 规模、分红与费率

| 接口 | 说明 |
| :--- | :--- |
| `/aum_em` | 基金规模 |
| `/aum_trend_em` | 基金规模变化趋势 |
| `/aum_hist_em` | 基金规模历史数据 |
| `/scale_change_em` | 基金规模变动 |
| `/scale_open_sina` | 新浪开放式基金规模 |
| `/scale_close_sina` | 新浪封闭式基金规模 |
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

以上列表覆盖当前基金模块全部路由。调用示例：

```bash
curl "http://localhost:8080/api/v1/ak/fund/etf_spot_em" \
  -H "Authorization: Bearer <token>"
```
