# 百度迁徙接口

提供百度迁徙地区迁入/迁出排行及迁徙规模历史曲线数据。

## 基础路径

`/api/v1/ak/event`

所有接口均为 `GET` 请求并需要 Bearer Token。

## 接口列表

| 接口 | 说明 | 查询参数及默认值 |
| :--- | :--- | :--- |
| `/migration_area_baidu` | 指定地区迁入或迁出 Top100 | `area` 默认 `重庆市`；`indicator` 默认 `move_in`；`date` 默认 `20230922` |
| `/migration_scale_baidu` | 指定地区迁入或迁出规模历史曲线 | `area` 默认 `广州市`；`indicator` 默认 `move_in` |

查询重庆迁入排行示例：

```bash
curl "http://localhost:8080/api/v1/ak/event/migration_area_baidu?area=重庆市&indicator=move_in&date=20230922" \
  -H "Authorization: Bearer <token>"
```

响应使用统一的 JSON 包装结构。完整字段说明见 [Swagger UI](http://localhost:8080/swagger-ui/)。
