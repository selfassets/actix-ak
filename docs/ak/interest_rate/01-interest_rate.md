# 拆借利率与利率接口

提供东方财富网各类银行间拆借利率（Shibor、Chibor、Libor、Euribor、Hibor、Sibor 等）历史数据。

## 基础路径

`/api/v1/ak/interest_rate`

---

## 1. 银行间同业拆借利率（`interest_rate_interbank_em`）

- **URL**: `/api/v1/ak/interest_rate/rate_interbank`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token

### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `market` | `string` | 否 | `"上海银行同业拆借市场"` | 市场选择（如 `"上海银行同业拆借市场"`, `"伦敦银行同业拆借市场"`, `"香港银行同业拆借市场"`） |
| `symbol` | `string` | 否 | `"Shibor人民币"` | 拆借品种（如 `"Shibor人民币"`, `"Libor美元"`, `"Hibor港币"` 等） |
| `indicator` | `string` | 否 | `"隔夜"` | 期限（如 `"隔夜"`, `"1周"`, `"1月"`, `"1年"`） |

支持的市场：上海、中国、伦敦、欧洲、香港、新加坡银行同业拆借市场。非法的 `market`、`symbol` 或 `indicator` 会返回参数错误，不会静默回退到默认品种。

---

## 2. 中国外汇交易中心 FR007 利率互换曲线（`interest_rate_swap_cm`）

- **URL**: `/api/v1/ak/interest_rate/swap_cm`
- **Method**: `GET`

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `start_date` | `string` | 否 | `20261101` | 起始日期，YYYYMMDD |
| `end_date` | `string` | 否 | `20261113` | 结束日期，YYYYMMDD；区间不超过一个月且仅支持近一年 |

## 3. 回购定盘利率（`interest_rate_repo_query_cm`）

- **URL**: `/api/v1/ak/interest_rate/repo_query_cm`
- **Method**: `GET`

`symbol` 取 `回购定盘利率`（FR001/FR007/FR014）或 `银银间回购定盘利率`（FDR001/FDR007/FDR014）。

## 4. 回购定盘利率历史区间（`interest_rate_repo_hist_cm`）

- **URL**: `/api/v1/ak/interest_rate/repo_hist_cm`
- **Method**: `GET`

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `start_date` | `string` | 否 | `20261015` | 起始日期，YYYYMMDD |
| `end_date` | `string` | 否 | `20261113` | 结束日期，YYYYMMDD；查询区间不超过一个月 |

## 5. LPR 品种数据（`interest_rate_lpr_em`）

- **URL**: `/api/v1/ak/interest_rate/lpr_em`
- **Method**: `GET`

获取东方财富 LPR 历史数据，包括一年期、五年期以上 LPR 及短期、中长期贷款利率。

## 6. Shibor 与 Hibor

| URL | 函数 | 说明 |
| :--- | :--- | :--- |
| `/api/v1/ak/interest_rate/shibor_js` | `interest_rate_shibor_js` | 金十 Shibor 历史报价与涨跌 |
| `/api/v1/ak/interest_rate/hibor_js` | `interest_rate_hibor_js` | 金十 Hibor 历史报价与涨跌 |

上述利率接口均返回统一的成功/错误 JSON 包装；具体字段随上游数据列提供。
