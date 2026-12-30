# 现货数据接口

提供上海黄金交易所、99 期货与搜猪的现货行情、基准价和价格走势数据。

## 基础路径

`/api/v1/ak/spot`

使用 AkShare 函数名作为路径参数，所有接口均为 GET，并需要 Bearer Token。

## 接口列表

| AkShare 函数 | 参数 | 数据 |
| :--- | :--- | :--- |
| `spot_sge_report_js` | 无 | 金十上海黄金交易所日报 |
| `spot_price_table_qh` | 无 | 99 期货交易所和品种列表 |
| `spot_price_qh` | `symbol`，默认 `螺纹钢` | 99 期货期现走势 |
| `spot_symbol_table_sge` | 无 | 上金所品种代码列表 |
| `spot_realtime_sge` | `symbol`，默认 `Au99.99` | 上金所实时行情 |
| `spot_hist_sge` | `symbol`，默认 `Au99.99` | 上金所历史行情 |
| `spot_golden_benchmark_sge` | 无 | 上海金早盘/晚盘基准价 |
| `spot_silver_benchmark_sge` | 无 | 上海银早盘/晚盘基准价 |
| `spot_hog_soozhu` | 无 | 搜猪省份生猪价格排名 |
| `spot_hog_year_trend_soozhu` | 无 | 全国生猪年度价格走势 |
| `spot_hog_lean_price_soozhu` | 无 | 全国瘦肉型肉猪价格 |
| `spot_hog_three_way_soozhu` | 无 | 全国三元仔猪价格 |
| `spot_hog_crossbred_soozhu` | 无 | 全国后备二元母猪价格 |
| `spot_corn_price_soozhu` | 无 | 全国玉米价格走势 |
| `spot_soybean_price_soozhu` | 无 | 全国豆粕价格走势 |
| `spot_mixed_feed_soozhu` | 无 | 全国育肥猪混合饲料价格走势 |

### 查询参数

| 参数 | 适用接口 | 说明 |
| :--- | :--- | :--- |
| `symbol` | `spot_price_qh` | 99 期货品种名称，可先调用 `spot_price_table_qh` 查看 |
| `symbol` | `spot_realtime_sge`, `spot_hist_sge` | 上金所合约代码，可先调用 `spot_symbol_table_sge` 查看 |

通过动态路径访问，例如：

```http
GET /api/v1/ak/spot/spot_realtime_sge?symbol=Au99.99
Authorization: Bearer <token>
```

所有响应使用统一 `ApiResponse` 格式。搜猪历史走势返回 `日期/价格`，地区排行返回 `省份/价格/涨跌幅`；上金所和 99 期货数据保留对应数据源的中文或英文列名。

## HTTP 示例

本分类全部 16 个接口的可执行请求示例见 [01-spot.http](../../../api-http/ak/spot/01-spot.http)。
