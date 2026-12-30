use chrono::NaiveDate;
use serde_json::{Map, Value};

const DAILY_URL: &str = "http://1.optbbs.com/d/csv/d/k.csv";

fn daily_columns(symbol: &str) -> Option<[usize; 4]> {
    match symbol {
        "50etf" => Some([1, 2, 3, 4]),
        "300etf" => Some([9, 10, 11, 12]),
        "500etf" => Some([67, 68, 69, 70]),
        "cyb" => Some([71, 72, 73, 74]),
        "kcb" => Some([83, 84, 85, 86]),
        "100etf" => Some([75, 76, 77, 78]),
        "300index" => Some([17, 18, 19, 20]),
        "1000index" => Some([25, 26, 27, 28]),
        "50index" => Some([79, 80, 81, 82]),
        _ => None,
    }
}

fn intraday_url(symbol: &str) -> Option<&'static str> {
    match symbol {
        "50etf" => Some("http://1.optbbs.com/d/csv/d/vix50.csv"),
        "300etf" => Some("http://1.optbbs.com/d/csv/d/vix300.csv"),
        "500etf" => Some("http://1.optbbs.com/d/csv/d/vix500.csv"),
        "cyb" => Some("http://1.optbbs.com/d/csv/d/vixcyb.csv"),
        "kcb" => Some("http://1.optbbs.com/d/csv/d/vixkcb.csv"),
        "100etf" => Some("http://1.optbbs.com/d/csv/d/vix100.csv"),
        _ => None,
    }
}

async fn get_csv(url: &str) -> Result<Vec<u8>, String> {
    let response = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("构建 QVIX HTTP 客户端失败: {e}"))?
        .get(url)
        .send()
        .await
        .map_err(|e| format!("请求 QVIX 数据失败: {e}"))?
        .error_for_status()
        .map_err(|e| format!("QVIX 数据源响应失败: {e}"))?;

    response
        .bytes()
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|e| format!("读取 QVIX 数据失败: {e}"))
}

fn numeric_value(value: &str) -> Value {
    value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
        .map(Value::from)
        .unwrap_or(Value::Null)
}

fn date_value(value: &str) -> Value {
    let mut parts = value.trim().split(['/', '-']);
    let Some(year) = parts.next().and_then(|part| part.parse::<i32>().ok()) else {
        return Value::Null;
    };
    let Some(month) = parts.next().and_then(|part| part.parse::<u32>().ok()) else {
        return Value::Null;
    };
    let Some(day) = parts.next().and_then(|part| part.parse::<u32>().ok()) else {
        return Value::Null;
    };
    if parts.next().is_some() {
        return Value::Null;
    }

    NaiveDate::from_ymd_opt(year, month, day)
        .map(|date| Value::String(date.format("%Y-%m-%d").to_string()))
        .unwrap_or(Value::Null)
}

fn daily_rows(bytes: &[u8], columns: [usize; 4]) -> Result<Vec<Value>, String> {
    let (text, _, _) = encoding_rs::GBK.decode(bytes);
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut records = reader.records();
    records.next();

    records
        .map(|record| {
            let record = record.map_err(|e| format!("解析 QVIX 日线 CSV 失败: {e}"))?;
            if record.is_empty() {
                return Ok(None);
            }
            let max_index = columns.iter().copied().max().unwrap_or(0);
            if record.len() <= max_index {
                return Err(format!(
                    "QVIX 日线 CSV 列数不足: 需要第 {max_index} 列，实际 {} 列",
                    record.len()
                ));
            }

            let mut row = Map::new();
            row.insert("date".to_string(), date_value(&record[0]));
            for (name, index) in ["open", "high", "low", "close"].iter().zip(columns) {
                row.insert(name.to_string(), numeric_value(&record[index]));
            }
            Ok(Some(Value::Object(row)))
        })
        .filter_map(Result::transpose)
        .collect()
}

fn intraday_rows(bytes: &[u8]) -> Result<Vec<Value>, String> {
    let text = String::from_utf8_lossy(bytes);
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut records = reader.records();
    records.next();

    records
        .map(|record| {
            let record = record.map_err(|e| format!("解析 QVIX 分时 CSV 失败: {e}"))?;
            if record.is_empty() {
                return Ok(None);
            }
            if record.len() < 2 {
                return Err(format!(
                    "QVIX 分时 CSV 列数不足: 至少需要 2 列，实际 {} 列",
                    record.len()
                ));
            }

            let mut row = Map::new();
            row.insert(
                "time".to_string(),
                Value::String(record[0].trim().to_string()),
            );
            row.insert("qvix".to_string(), numeric_value(&record[1]));
            Ok(Some(Value::Object(row)))
        })
        .filter_map(Result::transpose)
        .collect()
}

async fn daily(symbol: &str) -> Result<Vec<Value>, String> {
    let columns =
        daily_columns(symbol).ok_or_else(|| format!("不支持的 QVIX 日线品种: {symbol}"))?;
    daily_rows(&get_csv(DAILY_URL).await?, columns)
}

async fn intraday(symbol: &str) -> Result<Vec<Value>, String> {
    let url = intraday_url(symbol).ok_or_else(|| format!("不支持的 QVIX 分时品种: {symbol}"))?;
    intraday_rows(&get_csv(url).await?)
}

pub async fn index_option_50etf_qvix() -> Result<Vec<Value>, String> {
    daily("50etf").await
}

pub async fn index_option_50etf_min_qvix() -> Result<Vec<Value>, String> {
    intraday("50etf").await
}

pub async fn index_option_300etf_qvix() -> Result<Vec<Value>, String> {
    daily("300etf").await
}

pub async fn index_option_300etf_min_qvix() -> Result<Vec<Value>, String> {
    intraday("300etf").await
}

pub async fn index_option_500etf_qvix() -> Result<Vec<Value>, String> {
    daily("500etf").await
}

pub async fn index_option_500etf_min_qvix() -> Result<Vec<Value>, String> {
    intraday("500etf").await
}

pub async fn index_option_cyb_qvix() -> Result<Vec<Value>, String> {
    daily("cyb").await
}

pub async fn index_option_cyb_min_qvix() -> Result<Vec<Value>, String> {
    intraday("cyb").await
}

pub async fn index_option_kcb_qvix() -> Result<Vec<Value>, String> {
    daily("kcb").await
}

pub async fn index_option_kcb_min_qvix() -> Result<Vec<Value>, String> {
    intraday("kcb").await
}

pub async fn index_option_100etf_qvix() -> Result<Vec<Value>, String> {
    daily("100etf").await
}

pub async fn index_option_100etf_min_qvix() -> Result<Vec<Value>, String> {
    intraday("100etf").await
}

pub async fn index_option_300index_qvix() -> Result<Vec<Value>, String> {
    daily("300index").await
}

pub async fn index_option_1000index_qvix() -> Result<Vec<Value>, String> {
    daily("1000index").await
}

pub async fn index_option_50index_qvix() -> Result<Vec<Value>, String> {
    daily("50index").await
}

pub async fn dispatch(
    function: &str,
    _query: crate::modules::ak::index::dto::IndexQuery,
) -> Option<Result<Vec<Value>, String>> {
    let result = match function {
        "index_option_50etf_qvix" => index_option_50etf_qvix().await,
        "index_option_50etf_min_qvix" => index_option_50etf_min_qvix().await,
        "index_option_300etf_qvix" => index_option_300etf_qvix().await,
        "index_option_300etf_min_qvix" => index_option_300etf_min_qvix().await,
        "index_option_500etf_qvix" => index_option_500etf_qvix().await,
        "index_option_500etf_min_qvix" => index_option_500etf_min_qvix().await,
        "index_option_cyb_qvix" => index_option_cyb_qvix().await,
        "index_option_cyb_min_qvix" => index_option_cyb_min_qvix().await,
        "index_option_kcb_qvix" => index_option_kcb_qvix().await,
        "index_option_kcb_min_qvix" => index_option_kcb_min_qvix().await,
        "index_option_100etf_qvix" => index_option_100etf_qvix().await,
        "index_option_100etf_min_qvix" => index_option_100etf_min_qvix().await,
        "index_option_300index_qvix" => index_option_300index_qvix().await,
        "index_option_1000index_qvix" => index_option_1000index_qvix().await,
        "index_option_50index_qvix" => index_option_50index_qvix().await,
        _ => return None,
    };
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_only_supported_symbols_and_columns() {
        assert_eq!(daily_columns("50etf"), Some([1, 2, 3, 4]));
        assert_eq!(daily_columns("300etf"), Some([9, 10, 11, 12]));
        assert_eq!(daily_columns("500etf"), Some([67, 68, 69, 70]));
        assert_eq!(daily_columns("cyb"), Some([71, 72, 73, 74]));
        assert_eq!(daily_columns("kcb"), Some([83, 84, 85, 86]));
        assert_eq!(daily_columns("100etf"), Some([75, 76, 77, 78]));
        assert_eq!(daily_columns("300index"), Some([17, 18, 19, 20]));
        assert_eq!(daily_columns("1000index"), Some([25, 26, 27, 28]));
        assert_eq!(daily_columns("50index"), Some([79, 80, 81, 82]));
        assert_eq!(daily_columns("unknown"), None);

        assert!(intraday_url("50etf").is_some());
        assert!(intraday_url("1000index").is_none());
    }

    #[test]
    fn parses_daily_csv_into_typed_rows() {
        let csv = b",2,3,4,5\n2015/2/9,28.8,28.7,27.8,28.6\n";
        let rows = daily_rows(csv, [1, 2, 3, 4]).unwrap();

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["date"], "2015-02-09");
        assert_eq!(rows[0]["open"], 28.8);
        assert_eq!(rows[0]["high"], 28.7);
        assert_eq!(rows[0]["low"], 27.8);
        assert_eq!(rows[0]["close"], 28.6);
    }

    #[test]
    fn parses_intraday_csv_and_coerces_invalid_values_to_null() {
        let csv = b"\xef\xbb\xbfTime,QVIX,Pre\n9:30:00,15.75,15.73\n9:31:00,,\n";
        let rows = intraday_rows(csv).unwrap();

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["time"], "9:30:00");
        assert_eq!(rows[0]["qvix"], 15.75);
        assert_eq!(rows[1]["qvix"], Value::Null);
    }
}
