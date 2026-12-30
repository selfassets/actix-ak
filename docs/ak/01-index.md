# AkShare (AK) 模块接口

AK 模块按业务域提供金融数据接口，涵盖股票、期货、银行、债券、外汇、基金、数字货币及宏观经济等数据。

## 基础路径

`/api/v1/ak`

## 子模块文档

| 源码模块 | API 路径 | 文档 |
| :--- | :--- | :--- |
| `alternative` | `/api/v1/ak/alternative` | [Alternative 数据源](alternative/01-alternative.md) |
| `bank` | `/api/v1/ak/bank` | [银行监管](bank/01-bank.md) |
| `bond` | `/api/v1/ak/bond` | [债券市场](bond/01-bond.md) |
| `cal` | `/api/v1/ak/cal` | [量化计算](cal/01-cal.md) |
| `calendar` | `/api/v1/ak/calendar` | [交易日历](calendar/01-calendar.md) |
| `crypto` | `/api/v1/ak/crypto` | [加密货币](crypto/01-crypto.md) |
| `currency` | `/api/v1/ak/currency` | [货币汇率](currency/01-currency.md) |
| `energy` | `/api/v1/ak/energy` | [能源与碳交易](energy/01-energy.md) |
| `forex` | `/api/v1/ak/forex` | [外汇行情](forex/01-forex.md) |
| `fx` | `/api/v1/ak/fx` | [外汇数据](fx/01-fx.md) |
| `fortune` | `/api/v1/ak/fortune` | [财富榜](fortune/01-fortune.md) |
| `fund` | `/api/v1/ak/fund` | [基金](fund/01-fund.md) |
| `futures` | `/api/v1/ak/futures` | [期货行情](futures/01-futures.md) |
| `futures_settle` | `/api/v1/ak/futures_settle` | [期货结算与现货专题](futures_settle/01-futures_settle.md) |
| `interest_rate` | `/api/v1/ak/interest_rate` | [拆借利率](interest_rate/01-interest_rate.md) |
| `index` | `/api/v1/ak/index` | [指数数据](index/01-index.md) |
| `macro_cnbs` | `/api/v1/ak/macro` | [国家统计局与宏观情绪](macro_cnbs/01-macro_cnbs.md) |
| `macro_data` | `/api/v1/ak/macro` | [宏观经济数据](macro_data/01-macro_data.md) |
| `migration` | `/api/v1/ak/event` | [百度迁徙](migration/01-migration.md) |
| `option` | `/api/v1/ak/option/{function}` | [期权数据](option/01-option.md) |
| `research` | `/api/v1/ak/research/{function}` | [金融研究](research/01-research.md) |
| `spot` | `/api/v1/ak/spot/{function}` | [现货数据](spot/01-spot.md) |
| `stock` | `/api/v1/ak/stock/{function}`, `/api/v1/ak/stocks` | [股票接口](stock/01-stocks.md) |

开发模式下也可通过 [Swagger UI](http://localhost:8080/swagger-ui/) 查看完整参数和响应结构。

---

## 1. 获取 AK 模块信息

获取服务元数据、版本以及支持的数据分类列表。

- **URL**: `/api/v1/ak/info`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

无

### 响应示例

```json
{
  "success": true,
  "data": {
    "name": "AkShare Rust Service",
    "version": "0.1.0",
    "description": "AkShare financial data service API in Rust",
    "categories": [
      "stocks",
      "futures",
      "bond",
      "fx",
      "crypto",
      "index",
      "macro",
      "article"
    ]
  },
  "error": null
}
```

---

## 2. 经济政策不确定性指数 (EPU Index)

获取指定国家或地区的经济政策不确定性指数历史数据。数据来源于 [Economic Policy Uncertainty](https://www.policyuncertainty.com/index.html)。

- **URL**: `/api/v1/ak/article_epu_index`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `symbol` | `string` | 否 | `"China"` | 指定国家或地区名称，如 `"China"`, `"USA"`, `"Hong Kong"`, `"Germany"` 等 |

### 响应示例

```json
{
  "success": true,
  "data": [
    {
      "year": 2023,
      "month": 1,
      "epu": 120.5,
      "SCMP_China_EPU": 120.5
    },
    {
      "year": 2023,
      "month": 2,
      "epu": 115.3,
      "SCMP_China_EPU": 115.3
    }
  ],
  "error": null
}
```

---

## 3. 美联储 FRED-MD (月度) 宏观经济数据

获取美联储圣路易斯分行 (Federal Reserve Bank of St. Louis) 的 FRED-MD 月度宏观经济数据。

- **URL**: `/api/v1/ak/fred_md`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `date` | `string` | 否 | `"2020-01"` | 年月字符串，如 `"2020-03"`, `"2023-01"` |

---

## 4. 美联储 FRED-QD (季度) 宏观经济数据

获取美联储圣路易斯分行的 FRED-QD 季度宏观经济数据。

- **URL**: `/api/v1/ak/fred_qd`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `date` | `string` | 否 | `"2020-01"` | 年月字符串，如 `"2020-03"`, `"2023-01"` |

---

## 5. Oxford-Man 研究所 Realized Volatility 数据

获取 Oxford-Man 研究所金融资产/指数的实际波动率序列数据。

- **URL**: `/api/v1/ak/article_oman_rv`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `symbol` | `string` | 否 | `"FTSE"` | 指数/资产代码，如 `"FTSE"`, `"SPX"`, `"SSEC"` 等 |
| `index` | `string` | 否 | `"rk_th2"` | 波动率计算指标类型，如 `"rk_th2"`, `"rv5"`, `"rv10"` 等 |

---

## 6. Oxford-Man 研究所 Realized Volatility 简易数据

获取 Oxford-Man 研究所首页的实际波动率简化折线数据。

- **URL**: `/api/v1/ak/article_oman_rv_short`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `symbol` | `string` | 否 | `"FTSE"` | 指数/资产代码 |

---

## 7. 修大成 Risk Lab Realized Volatility 数据

获取芝加哥大学修大成教授团队 Risk Lab 的资产实际波动率数据。

- **URL**: `/api/v1/ak/article_rlab_rv`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `symbol` | `string` | 否 | `"39693"` | 股票/品种 Ticker 代号 |

### 响应示例

```json
{
  "success": true,
  "data": [
    {
      "date": "1996-01-02",
      "value": 0.1234
    },
    {
      "date": "1996-01-04",
      "value": 0.5678
    }
  ],
  "error": null
}
```
