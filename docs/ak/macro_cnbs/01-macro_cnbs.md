# 国家统计局与宏观情绪接口

本模块提供国家统计局多维数据、宏观杠杆率及外汇市场情绪数据。所有接口均为 `GET` 请求并需要 Bearer Token。

## 基础路径

`/api/v1/ak/macro`

## 接口列表

| 接口 | 说明 | 可选查询参数 |
| :--- | :--- | :--- |
| `/cnbs` | 中国宏观杠杆率 | 无 |
| `/fx_sentiment` | 外汇多空情绪 | `start_date`、`end_date`，默认 `20231011` 至 `20231017` |
| `/china_nbs_nation` | 国家统计局全国多维时间序列数据 | `kind`（默认 `月度数据`）、`path`（默认 `A0101`） |
| `/china_nbs_region` | 国家统计局省级及城市多维数据 | `kind`（默认 `分省月度数据`）、`path`（默认 `A0101`）、`region` |

查询全国月度数据示例：

```bash
curl -G "http://localhost:8080/api/v1/ak/macro/china_nbs_nation" \
  --data-urlencode "kind=月度数据" \
  --data-urlencode "path=A0101" \
  -H "Authorization: Bearer <token>"
```

本模块与 [`macro_data`](../macro_data/01-macro_data.md) 共用 `/api/v1/ak/macro` 路径前缀。
