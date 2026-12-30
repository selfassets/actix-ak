# 期权数据接口

## 基础路径

`/api/v1/ak/option/{function}`

Rust 服务覆盖 `akshare/option` 中的 47 个公开 `option_*` 函数。请求方法均为 `GET`，响应为统一的 `ApiResponse<Vec<Value>>` JSON 格式。函数名原样放入路径，查询参数按函数所需传入；未列出的内部解析辅助函数不对外提供。

| 数据来源 / 功能 | `function` 可选值 |
| :--- | :--- |
| 东方财富行情、分析与龙虎榜 | `option_realtime_em`, `option_current_cffex_em`, `option_min_em`, `option_lhb_em`, `option_premium_analysis_em`, `option_risk_analysis_em`, `option_value_analysis_em` |
| 新浪中金所期权 | `option_cffex_sz50_list_sina`, `option_cffex_hs300_list_sina`, `option_cffex_zz1000_list_sina`, `option_cffex_sz50_realtime_sina`, `option_cffex_hs300_realtime_sina`, `option_cffex_zz1000_realtime_sina`, `option_cffex_sz50_daily_sina`, `option_cffex_hs300_daily_sina`, `option_cffex_zz1000_daily_sina` |
| 新浪上交所期权 | `option_sse_list_sina`, `option_sse_expire_day_sina`, `option_sse_codes_sina`, `option_sse_realtime_sina`, `option_sse_underlying_realtime_sina`, `option_sse_greeks_sina`, `option_sse_min_sina`, `option_sse_daily_sina`, `option_finance_min_sina` |
| 新浪商品期权 | `option_commodity_contract_sina`, `option_commodity_contract_table_sina`, `option_commodity_hist_sina` |
| 交易所合约、日度行情与统计 | `option_contract_info_ctp`, `option_current_day_sse`, `option_current_day_szse`, `option_finance_underlying_sse`, `option_finance_board`, `option_hist_dce`, `option_hist_czce`, `option_hist_shfe`, `option_vol_shfe`, `option_hist_gfex`, `option_vol_gfex`, `option_hist_yearly_czce`, `option_daily_stats_sse`, `option_daily_stats_szse`, `option_risk_indicator_sse` |
| 手续费与保证金 | `option_fee_symbol_9qihuo`, `option_fee_9qihuo`, `option_margin_symbol`, `option_margin` |

## 查询参数

所有参数均为可选；不适用于当前函数的参数会被忽略。

| 参数 | 用途 | 默认值示例 |
| :--- | :--- | :--- |
| `symbol` | 标的、品种、合约或代码；含义随函数变化 | `option_hist_dce` 默认 `聚丙烯期权`；`option_sse_realtime_sina` 默认 `10003720` |
| `date` | 行情或统计日期，使用有效的 `YYYYMMDD` | `option_daily_stats_sse` 默认 `20240626` |
| `year` | 郑商所年度历史数据年份，格式 `YYYY` | `option_hist_yearly_czce` 默认 `2025` |
| `contract` | 新浪商品期权合约月份 | `option_commodity_contract_table_sina` 默认 `au2204` |
| `end_month` | 期权到期月份；可传 `YYMM` 或 `YYYYMM` | `option_finance_board` 默认 `2306` |
| `trade_date` | 新浪上交所期权到期月份，格式 `YYYYMM` | `option_sse_expire_day_sina` 默认 `202610` |
| `underlying` | 新浪上交所期权标的代码 | `option_sse_codes_sina` 默认 `510050` |
| `exchange` | 新浪上交所期权市场标识 | `option_sse_list_sina` 默认 `null` |
| `indicator` | 期权龙虎榜指标名称 | `option_lhb_em` 默认 `期权交易情况-认沽交易量` |

部分交易所历史数据只在交易日发布；非交易日或尚无数据的日期可能返回空数组。上游页面字段和访问策略可能变化，错误会以 `success: false` 返回，不会伪装成成功数据。

## 调用示例

```http
GET {{baseUrl}}/ak/option/option_realtime_em
Authorization: Bearer {{token}}
```

```http
GET {{baseUrl}}/ak/option/option_hist_shfe?symbol=铝期权&date=20250418
Authorization: Bearer {{token}}
```

```http
GET {{baseUrl}}/ak/option/option_sse_realtime_sina?symbol=10003720
Authorization: Bearer {{token}}
```

```json
{
  "success": true,
  "data": [],
  "error": null
}
```

九期网商品期权手续费接口的 Python 用法和返回字段另见[商品期权手续费说明](01-option-fees.md)。
