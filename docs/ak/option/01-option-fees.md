# 商品期权手续费

提供九期网商品期权手续费及合约行情查询能力，数据来源为九期网：
<https://www.9qihuo.com/qiquanshouxufei>

Rust 服务通过 `GET /api/v1/ak/option/option_fee_symbol_9qihuo` 查询品种列表，
并通过 `GET /api/v1/ak/option/option_fee_9qihuo?symbol=工业硅期权` 查询手续费。
完整期权接口目录见[期权数据接口](01-option.md)。

## 函数

### 查询品种列表

```python
import akshare as ak

symbol_df = ak.option_fee_symbol_9qihuo()
print(symbol_df)
```

该函数缓存请求结果。返回字段：

| 字段 | 类型 | 说明 |
| :--- | :--- | :--- |
| `品种名称` | `string` | 商品期权品种名称 |
| `品种代码` | `string` | 查询手续费表时使用的品种代码 |

典型结果：

```text
  品种名称   品种代码
0 工业硅期权  si_o
1 豆粕期权    m_o
```

品种代码和具体可用品种以九期网实时页面为准。

### 查询手续费

```python
import akshare as ak

fee_df = ak.option_fee_9qihuo(symbol="工业硅期权")
print(fee_df)
```

#### 请求参数

| 参数名 | 类型 | 必填 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| `symbol` | `string` | 否 | `"工业硅期权"` | 品种名称或名称片段；不区分正则特殊字符，按原始文本包含匹配 |

匹配规则会按品种名称包含指定文本查询。可先调用
`option_fee_symbol_9qihuo()` 获取可用名称；名称不存在时会抛出
`InvalidParameterError`。

#### 返回字段

| 字段 | 类型 | 说明 |
| :--- | :--- | :--- |
| `品种代码` 或合约列 | `string` | 页面中的合约或品种列名称 |
| `现价` | `float` | 合约现价；无法解析时为空值 |
| `成交量` | `float` | 合约成交量；无法解析时为空值 |
| `每跳毛利/元` | `float` | 每跳毛利润；无法解析时为空值 |
| `每跳净利/元` | `float` | 每跳净利润；无法解析时为空值 |
| `交易所` | `string` | 合约所属交易所 |
| `手续费更新时间` | `string` | 九期网手续费更新时间 |
| `价格更新时间` | `string` | 九期网价格更新时间 |

实际列名可能随九期网页面结构变化；第一个合约列及手续费相关列以表格解析结果为准。

## 异常处理

上游页面请求异常时可能抛出：

- `InvalidParameterError`：品种名称无法匹配。
- `RateLimitError`：上游返回 HTTP 429，请降低请求频率。
- `APIError`：上游返回其他非成功 HTTP 状态码。

使用示例：

```python
import akshare as ak
from akshare.exceptions import (
    APIError,
    InvalidParameterError,
    RateLimitError,
)

try:
    df = ak.option_fee_9qihuo(symbol="工业硅期权")
except InvalidParameterError as exc:
    print(exc)
except RateLimitError as exc:
    print(exc)
except APIError as exc:
    print(exc)
```

## 数据说明

- 数据来自九期网公开页面，不保证实时性和准确性。
- 品种列表查询带进程级 `lru_cache` 缓存；进程内重复调用不会重新请求页面。
- 商品期权手续费接口与期货手续费接口的数据来源和字段结构不同，
  请不要直接混用。
