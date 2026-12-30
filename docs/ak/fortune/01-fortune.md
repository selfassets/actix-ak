# 财富榜与财富指数接口

提供富豪榜单及彭博亿万富豪指数数据。

## 基础路径

`/api/v1/ak/fortune`

所有接口均为 `GET` 请求并需要 Bearer Token。

## 接口列表

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/rank` | 500 强历年排行 | `year`，默认 `2023` |
| `/bloomberg_billionaires` | 彭博亿万富豪指数 | 无 |
| `/bloomberg_billionaires_hist` | 历史彭博亿万富豪指数 | `year`，默认 `2021` |
| `/forbes_rank` | 福布斯中国富豪榜单 | `symbol`，默认 `2021福布斯中国创投人100` |
| `/hurun_rank` | 胡润富豪榜 | `indicator`，默认 `胡润百富榜`；`year`，默认 `2023` |
| `/xincaifu_rank` | 新财富 500 富人榜 | `year`，默认 `2022` |

查询示例：

```bash
curl "http://localhost:8080/api/v1/ak/fortune/rank?year=2023" \
  -H "Authorization: Bearer <token>"
```

响应使用统一的 JSON 包装结构。完整参数及响应定义见 [Swagger UI](http://localhost:8080/swagger-ui/)。
