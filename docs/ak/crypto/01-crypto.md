# 加密货币行情与持仓接口

提供加密货币实时行情、芝加哥商业交易所 (CME) 比特币成交量及全球机构/上市公司持仓报告。

## 基础路径

`/api/v1/ak/crypto`

---

## 1. 加密货币实时行情

- **URL**: `/api/v1/ak/crypto/realtime_js`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token
- **参数**: 无

返回金十数据覆盖的交易市场、交易品种、最近报价、涨跌额/幅、24 小时最高/最低价、成交量及更新时间。

### 响应字段

| 字段 | 说明 |
| :--- | :--- |
| `market` | 交易市场 |
| `currency_pair` | 交易品种 |
| `price` | 最近报价 |
| `change` / `change_rate` | 涨跌额 / 涨跌幅 |
| `highest_price` / `lowest_price` | 24 小时最高价 / 最低价 |
| `volume` | 24 小时成交量 |
| `reported_at` | 更新时间 |

上游行情数值可能以数字或数字字符串形式返回；无法转换的数值字段返回 `null`。

---

## 2. CME 比特币成交量及持仓报告

- **URL**: `/api/v1/ak/crypto/bitcoin_cme`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `date` | `string` | 否 | `"20230830"` | 查询日期 YYYYMMDD |

---

## 3. 全球机构及上市公司比特币持仓报告

- **URL**: `/api/v1/ak/crypto/bitcoin_hold_report`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token
