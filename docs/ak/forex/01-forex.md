# 外汇行情接口

提供东方财富外汇实时行情及历史日 K 数据。

## 基础路径

`/api/v1/ak/forex`

所有接口均为 `GET` 请求并需要 Bearer Token。

## 接口列表

| 接口 | 说明 | 查询参数 |
| :--- | :--- | :--- |
| `/spot_em` | 外汇实时行情及指标数据 | 无 |
| `/hist_em` | 外汇历史日 K 数据 | `symbol`：货币对代码，可选，默认 `USDCNH` |

查询美元兑离岸人民币历史行情示例：

```bash
curl "http://localhost:8080/api/v1/ak/forex/hist_em?symbol=USDCNH" \
  -H "Authorization: Bearer <token>"
```

响应使用统一的 JSON 包装结构。完整字段说明见开发模式下的 [Swagger UI](http://localhost:8080/swagger-ui/)。
