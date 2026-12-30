# 能源与碳交易接口

提供汽柴油调价和碳排放交易数据。

## 基础路径

`/api/v1/ak/energy`

所有接口均为 `GET` 请求并需要 Bearer Token。

## 接口列表

| 接口 | 说明 | 查询参数 |
| :--- | :--- | :--- |
| `/oil_hist` | 汽柴油历史调价 | 无 |
| `/oil_detail` | 汽柴油调价地区明细 | `date`：日期，可选 |
| `/carbon_domestic` | 国内碳排放交易行情 | `symbol`：地点，可选，如 `湖北`、`北京` |
| `/carbon_hb` | 湖北碳交易配额每日概况 | 无 |
| `/carbon_bj` | 北京碳交易所公开交易数据 | 无 |
| `/carbon_sz` | 深圳碳交易所交易数据 | 无 |
| `/carbon_eu` | 欧盟碳交易数据 | 无 |

查询碳排放交易行情示例：

```bash
curl -G "http://localhost:8080/api/v1/ak/energy/carbon_domestic" \
  --data-urlencode "symbol=湖北" \
  -H "Authorization: Bearer <token>"
```

  湖北碳交易数据返回字段为 `日期`、`成交价`、`成交量`、`最新` 和 `涨跌`：

  ```http
  GET /api/v1/ak/energy/carbon_hb
  ```

## 响应

响应使用统一的 JSON 包装结构。开发模式下可在 [Swagger UI](http://localhost:8080/swagger-ui/) 查看参数和响应定义。
