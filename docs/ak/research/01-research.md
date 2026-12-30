# 金融研究接口

实现 AkShare `research` 分类中的经济政策不确定性、Fama-French、FRED vintage 与已实现波动率接口。

## 基础路径

`/api/v1/ak/research`

所有响应均使用统一 `ApiResponse` 格式，并需要 Bearer Token。

## 接口列表

| AkShare 函数 | 方法和路径 | 用途 |
| :--- | :--- | :--- |
| `research_epu_index` | `GET /research_epu_index` | 获取指定国家或地区的 EPU 指数，默认 China |
| `research_ff_crr` | `GET /research_ff_crr` | 获取 Fama-French 最新研究因子与组合收益 |
| `research_fred_md` | `GET /research_fred_md?date=YYYY-MM` | 获取指定 vintage 的 FRED-MD 月度数据 |
| `research_fred_qd` | `GET /research_fred_qd?date=YYYY-MM` | 获取指定 vintage 的 FRED-QD 季度数据 |
| `research_rv_input_stock_em` | `GET /research_rv_input_stock_em` | 获取并清洗东方财富股票分钟 OHLC |
| `research_rv_input_futures_sina` | `GET /research_rv_input_futures_sina` | 获取并清洗新浪期货分钟 OHLC |
| `research_rv_rlab` | `GET /research_rv_rlab` | 获取 Chicago Booth Risk Lab 已实现波动率 |
| `research_yz_rv` | `POST /research_yz_rv` | 根据 OHLC 输入计算逐日 Yang-Zhang 已实现波动率 |

研究函数名作为路径参数；GET 查询参数共用以下字段：

| 参数 | 默认值 | 说明 |
| :--- | :--- | :--- |
| `symbol` | `China` / `39693` / `000001` / `IF2008`（依接口而异） | 国家/地区、标的或合约代码 |
| `date` | `2026-10` | FRED 数据 vintage，格式 `YYYY-MM` |
| `start_date` | `2021-10-20 09:30:00` | 东方财富分钟数据起始时间 |
| `end_date` | `2024-11-01 15:00:00` | 东方财富分钟数据结束时间 |
| `period` | `1`（股票）/ `5`（期货） | 分钟周期：`1`、`5`、`15`、`30` 或 `60` |
| `adjust` | `hfq` | 股票复权类型：空字符串、`qfq` 或 `hfq` |

非 FRED 函数忽略 `date`，不相关的参数可以省略。研究数据依赖上游网站可用性；历史 FRED vintage 首次请求会下载并缓存上游历史 ZIP。FRED 上游需要兼容性 TLS 客户端，服务运行环境须在 `PATH` 中提供 `curl`。

股票和期货分钟行情返回 `date/open/high/low/close`。Fama-French 返回 `item/latest_period/latest/last_3_months/last_12_months`，分类标题行的数值字段为 `null`。Yang-Zhang 返回逐日 `date/rv`。

## 示例

### 查询 EPU

```http
GET /api/v1/ak/research/research_epu_index?symbol=China
Authorization: Bearer <token>
```

### 查询 Fama-French 研究组合

```http
GET /api/v1/ak/research/research_ff_crr
Authorization: Bearer <token>
```

### 查询 FRED vintage

```http
GET /api/v1/ak/research/research_fred_md?date=2023-03
Authorization: Bearer <token>
```

```http
GET /api/v1/ak/research/research_fred_qd?date=2023-03
Authorization: Bearer <token>
```

### 获取股票分钟 OHLC

```http
GET /api/v1/ak/research/research_rv_input_stock_em?symbol=000001&start_date=2024-01-02%2009:30:00&end_date=2024-01-03%2015:00:00&period=5&adjust=
Authorization: Bearer <token>
```

### 获取期货分钟 OHLC

```http
GET /api/v1/ak/research/research_rv_input_futures_sina?symbol=IF2008&period=5
Authorization: Bearer <token>
```

### 查询 Risk Lab RV

```http
GET /api/v1/ak/research/research_rv_rlab?symbol=39693
Authorization: Bearer <token>
```

### 计算逐日 Yang-Zhang RV

`date` 可带分钟时间戳；程序按日汇总并返回 `date`、`rv`。

```http
POST /api/v1/ak/research/research_yz_rv
Authorization: Bearer <token>
Content-Type: application/json

[
  { "date": "2024-01-02 09:30:00", "open": 10.0, "high": 10.5, "low": 9.8, "close": 10.2 },
  { "date": "2024-01-02 09:35:00", "open": 10.2, "high": 10.8, "low": 10.1, "close": 10.6 },
  { "date": "2024-01-03 09:30:00", "open": 10.5, "high": 10.9, "low": 10.2, "close": 10.4 },
  { "date": "2024-01-03 09:35:00", "open": 10.4, "high": 10.7, "low": 10.1, "close": 10.3 }
]
```
