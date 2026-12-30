# 交易日历接口

提供新浪财经 A 股历史交易日历。

## 基础路径

`/api/v1/ak/calendar`

## 获取历史交易日历

- **URL**: `/api/v1/ak/calendar/trade_date_hist_sina`
- **Method**: `GET`
- **Auth**: 需要 Bearer Token
- **参数**: 无

响应中的 `data` 是按日期升序排列的交易日列表；每项的 `trade_date` 格式为 `YYYY-MM-DD`。

### 响应示例

```json
{
  "success": true,
  "data": [
    { "trade_date": "1990-12-19" },
    { "trade_date": "1990-12-20" }
  ],
  "error": null
}
```
