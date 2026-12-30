# Alternative 数据源接口

提供 AkShare `alternative` 数据源中的空气质量、人口迁徙、监管处罚、汽车、财富、票房及其他专题数据。

## 基础路径

`/api/v1/ak/alternative`

所有接口均为 `GET` 请求并需要 Bearer Token，响应采用统一 JSON 包装。未另行说明时，表格数据以记录数组返回。

## 空气质量

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/air_quality_hebei` | 河北省全部地区的空气质量预报及监测点 | 无 |
| `/alternative_air_city_table_zhenqi` | 真气网空气质量历史查询城市表 | 无 |
| `/alternative_air_quality_watch_point_zhenqi` | 真气网城市监测点历史数据 | `city=杭州`；`start_date=20261112`；`end_date=20261113` |
| `/alternative_air_quality_hist_zhenqi` | 真气网城市历史空气质量 | `city=杭州`；`period=day`；`start_date=20260901`；`end_date=20261028` |
| `/alternative_air_city_list_zhenqi` | 真气网城市名称、拼音和省份列表 | 无 |
| `/alternative_air_quality_point_zhenqi` | 真气网全国监测点实时空气质量 | 无 |
| `/alternative_air_quality_realtime_zhenqi` | 真气网全国城市实时空气质量 | 无 |
| `/alternative_air_quality_forecast_zhenqi` | 真气网全国城市空气质量预报 | 无 |
| `/alternative_air_quality_rank_zhenqi` | 真气网城市 AQI 排行 | `date=`（空字符串，取实时排名）；也支持 `YYYYMMDD`、`YYYYMM` 或 `YYYY` |

历史数据日期使用 `YYYYMMDD` 格式。真气网历史接口受上游可查询时间范围限制；监测点历史接口的数据量可能较大。

## 百度迁徙

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/migration_area_baidu` | 指定地区迁入/迁出详情 | `area=重庆市`；`indicator=move_in`；`date=`（空字符串时尝试最近 7 天） |
| `/migration_scale_baidu` | 指定地区迁徙规模历史曲线 | `area=广州市`；`indicator=move_in` |

`area` 可使用完整省份或城市名称；`indicator` 为 `move_in` 或 `move_out`。显式查询日期使用 `YYYYMMDD`。

## 国家金融监督管理总局（NFRA）

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/bank_fjcf_total_num` | 行政处罚数据总数 | `item=分局本级` |
| `/bank_fjcf_total_page` | 行政处罚数据总页数 | `item=分局本级`；`begin=1` |
| `/bank_fjcf_page_url` | 行政处罚分页列表 | `page=5`；`item=分局本级`；`begin=1` |
| `/bank_penalty_nfra` | 行政处罚公开表详情 | `page=5`；`item=分局本级`；`begin=1` |

`item` 可选 `机关`、`本级`、`分局本级`。

## 汽车市场（CPCA）

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/alternative_car_market_total_cpca` | 汽车市场总量 | `symbol=狭义乘用车`；`indicator=产量` |
| `/alternative_car_market_man_rank_cpca` | 汽车厂商排名 | `symbol=狭义乘用车-累计`；`indicator=批发` |
| `/alternative_car_market_cate_cpca` | 汽车市场类别数据 | `symbol=轿车`；`indicator=批发` |
| `/alternative_car_market_country_cpca` | 汽车国别市场数据 | 无 |
| `/alternative_car_market_segment_cpca` | 汽车细分市场数据 | `symbol=轿车` |
| `/alternative_car_market_fuel_cpca` | 汽车燃料类型市场数据 | `symbol=整体市场` |

## 财富榜

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/rank_forbes` | 福布斯榜单 | `symbol=2021福布斯中国创投人100` |
| `/billionaires_hist_bloomberg` | 彭博亿万富豪指数历史数据 | `year=2025` |
| `/rank_hurun` | 胡润各类排行榜 | `indicator=胡润百富榜`；`year=2023` |
| `/rank_fortune` | 财富中文网历年世界 500 强 | `year=2025` |

## 电影票房（艺恩）

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/alternative_movie_boxoffice_realtime_yien` | 实时票房 | 无 |
| `/alternative_movie_boxoffice_daily_yien` | 每日票房 | `date` 省略或为空时取前一日 |
| `/alternative_movie_boxoffice_monthly_yien` | 月度票房 | `date=20240218`（取该日期所在月份） |
| `/alternative_movie_boxoffice_yearly_yien` | 年度票房 | `date=20240218`（取该日期所在年份） |
| `/alternative_movie_boxoffice_yearly_first_week_yien` | 年度首周票房 | `date=20261113`（取该日期所在年份） |
| `/alternative_movie_boxoffice_cinema_daily_yien` | 影院每日票房 | `date` 省略或为空时取前一日 |

日期参数使用 `YYYYMMDD`。年度接口从日期前四位提取年份。

## 其他专题

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/alternative_weibo_stock_time_js` | 微博舆情报告时间段选项 | 无 |
| `/alternative_weibo_stock_report_js` | 指定时间段的微博舆情报告 | `time_period=CNHOUR12` |
| `/alternative_nlp_answer` | 思知智能问答 | `question=人工智能` |
| `/alternative_game_hot_rank_taptap` | TapTap 游戏榜单 | `symbol=热玩榜`；可选 `热门榜`、`新品榜`、`预约榜`、`热卖榜` |
| `/sunrise_city_list` | 支持日出日落查询的城市列表 | 无 |
| `/alternative_sunrise_daily_tad` | 指定城市指定日期的日出日落 | `date=20240428`；`city=beijing` |
| `/alternative_sunrise_monthly_tad` | 指定月份每日的日出日落 | `date=20240428`；`city=beijing` |
| `/alternative_news_cctv` | 央视《新闻联播》文字稿 | `date=20240424`；支持 `YYYYMMDD` 或 `YYYY-MM-DD` |

央视文字稿日期早于 `20160203` 时会返回参数错误。日出日落城市名使用 timeanddate.com 支持的英文小写名称。

## 请求示例

```bash
curl "http://localhost:8080/api/v1/ak/alternative/air_quality_hebei" \
  -H "Authorization: Bearer <token>"

curl "http://localhost:8080/api/v1/ak/alternative/alternative_air_quality_hist_zhenqi?city=杭州&period=day&start_date=20260901&end_date=20261028" \
  -H "Authorization: Bearer <token>"

curl "http://localhost:8080/api/v1/ak/alternative/alternative_car_market_total_cpca?symbol=狭义乘用车&indicator=产量" \
  -H "Authorization: Bearer <token>"
```

上游参数或数据错误会通过统一错误响应返回。开发模式下可在 [Swagger UI](http://localhost:8080/swagger-ui/) 查看完整请求和响应定义。
