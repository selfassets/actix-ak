# 期货结算与现货专题

本页记录期货结算价、期转现、库存、现货价格及相关专题数据接口。

## 基础路径

`/api/v1/ak/futures_settle`

所有接口均为 `GET` 请求并需要 Bearer Token。`date` 和 `symbol` 均为可选查询参数；具体默认值及可用取值以 Swagger 文档为准。

## 交易所结算价

| 接口 | 说明 |
| :--- | :--- |
| `/settle_cffex` | 中金所结算价 |
| `/settle_czce` | 郑商所结算价 |
| `/settle_dce` | 大商所结算价 |
| `/settle_shfe` | 上期所结算价 |
| `/settle_gfex` | 广期所结算价 |
| `/settle_ine` | 上海国际能源交易中心结算价 |
| `/settlement_price_sgx` | 新加坡交易所结算价 |

结算价接口可通过 `date` 指定日期，例如：

```bash
curl -G "{{baseUrl}}/ak/futures_settle/settle_shfe" \
  --data-urlencode "date=20240102" \
  -H "Authorization: Bearer {{token}}"
```

## 期转现与现货数据

| 接口 | 说明 |
| :--- | :--- |
| `/to_spot_shfe` | 上期所期转现明细 |
| `/to_spot_dce` | 大商所期转现明细 |
| `/to_spot_czce` | 郑商所期转现明细 |
| `/spot_price` | 指定日期的大宗商品现货价格及期现基差 |
| `/spot_stock` | 期货与现货股票对照表，可用 `symbol` 选择板块 |
| `/global_spot_em` | 东方财富全球外盘期货实时行情 |

此处的 `/spot_price` 是结算与现货专题接口；主期货模块另有 `/api/v1/ak/futures/spot_price`，两者参数和响应数据不同。

期现基差示例：

```bash
curl -G "{{baseUrl}}/ak/futures_settle/spot_price" \
  --data-urlencode "date=20240430" \
  -H "Authorization: Bearer {{token}}"
```

`to_spot_shfe` 和 `to_spot_dce` 的日期参数使用年月格式（如 `202312`）；`to_spot_czce` 使用日期格式（如 `20231228`）。

## 库存、资讯与指数

| 接口 | 说明 | 可选参数 |
| :--- | :--- | :--- |
| `/comex_inventory` | COMEX 黄金或白银堆存数据 | `symbol`，如 `黄金`、`白银` |
| `/inventory_em` | 东方财富国内期货库存 | `symbol`，如 `a` |
| `/news_shmet` | 上海金属网期货快讯 | `symbol`，如 `铜`、`铝`、`全部` |
| `/index_ccidx` | 中证商品期货指数 | `symbol`，指数名称 |
| `/rule_em` | 东方财富期货交易规则与保证金参数表 | 无 |

例如，查询 COMEX 黄金堆存数据：

```bash
curl -G "{{baseUrl}}/ak/futures_settle/comex_inventory" \
  --data-urlencode "symbol=黄金" \
  -H "Authorization: Bearer {{token}}"
```

所有接口均返回项目统一的 JSON 响应结构。开发模式下可在 [Swagger UI](http://localhost:8080/swagger-ui/) 中查看完整参数和响应定义。
