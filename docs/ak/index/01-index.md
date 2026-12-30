# 指数数据接口

## 基础路径

`/api/v1/ak/index/{function}`

所有 `akshare/index` 中公开的 `index_*` 函数统一通过函数名作为路径参数调用。需要参数的函数可传 `symbol`、`start_date`、`end_date`、`period`、`date`、`year` 或 `indicator`；具体含义与可选值由对应数据源决定。响应使用统一的 `ApiResponse` JSON 格式。内部 `_` 开头的解析辅助函数不单独暴露。

| 数据类别 | `function` 可选值 |
| :--- | :--- |
| A 股指数 | `index_zh_spot_sina`, `index_zh_spot_em`, `index_zh_daily_sina`, `index_zh_daily_tx`, `index_zh_daily_em`, `index_code_id_map_em`, `index_zh_hist_em`, `index_zh_hist_min_em` |
| 港股指数 | `index_hk_spot_sina`, `index_hk_daily_sina`, `index_hk_spot_em`, `index_hk_daily_em` |
| 美股与全球指数 | `index_us_daily_sina`, `index_us_sp500_min`, `index_us_sox_em`, `index_global_spot_em`, `index_global_hist_em`, `index_global_name_table`, `index_global_hist_sina` |
| 中证与国证指数 | `index_all_csindex`, `index_hist_csindex`, `index_value_csindex`, `index_all_cni`, `index_hist_cni`, `index_detail_cni`, `index_detail_hist_cni` |
| 指数成分与权重 | `index_stock_cons_sina`, `index_stock_info`, `index_stock_cons`, `index_stock_cons_csindex`, `index_stock_cons_weight_csindex` |
| 申万指数 | `index_first_info_sw`, `index_second_info_sw`, `index_third_info_sw`, `index_third_cons_sw`, `index_hist_sw`, `index_min_sw`, `index_component_sw`, `index_spot_sw`, `index_analysis_daily_sw`, `index_analysis_week_month_sw`, `index_analysis_weekly_sw`, `index_analysis_monthly_sw`, `index_spot_fund_sw`, `index_hist_fund_sw` |
| 波动率指数 | `index_option_50etf_qvix`, `index_option_50etf_min_qvix`, `index_option_300etf_qvix`, `index_option_300etf_min_qvix`, `index_option_500etf_qvix`, `index_option_500etf_min_qvix`, `index_option_cyb_qvix`, `index_option_cyb_min_qvix`, `index_option_kcb_qvix`, `index_option_kcb_min_qvix`, `index_option_100etf_qvix`, `index_option_100etf_min_qvix`, `index_option_300index_qvix`, `index_option_1000index_qvix`, `index_option_50index_qvix` |
| 其他行业与商品指数 | `index_price_cflp`, `index_volume_cflp`, `index_commodity_price_sina`, `index_wci_drewry`, `index_kq_fashion`, `index_sugar_msweet`, `index_inner_quota_sugar_msweet`, `index_outer_quota_sugar_msweet` |

### 请求示例

```bash
# A股指数日线
curl -G "{{baseUrl}}/ak/index/index_zh_hist_em" \
  -H "Authorization: Bearer {{token}}" \
  --data-urlencode "symbol=000001" \
  --data-urlencode "period=daily" \
  --data-urlencode "start_date=20260101" \
  --data-urlencode "end_date=20261230"

# 波动率指数
curl -X GET "{{baseUrl}}/ak/index/index_option_50etf_qvix" \
  -H "Authorization: Bearer {{token}}"
```

```json
{
  "success": true,
  "data": [],
  "error": null
}
```

上游数据源可能有访问频率、历史区间或令牌限制；上游错误会通过错误响应返回，不保证所有来源始终可用。

### 已知数据源限制

- `index_zh_daily_sina`、`index_hk_daily_sina` 与 `index_us_daily_sina` 使用新浪的 JavaScript 混淆编码；当前 Rust 实现会显式返回错误，未提供错误或空数据伪装成成功响应。
- `index_us_sp500_min` 的上游仅提供 2012–2018 年数据，超出范围会返回错误。
