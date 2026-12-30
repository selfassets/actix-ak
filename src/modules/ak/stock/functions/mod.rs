pub mod board;
pub mod finance;
pub mod flow;
pub mod holder;
pub mod issue;
pub mod other;
pub mod quote;
pub mod research;
pub mod valuation;

use serde_json::Value;
use std::collections::HashMap;

pub type StockParams = HashMap<String, String>;

pub async fn dispatch(function: &str, params: &StockParams) -> Result<Option<Value>, String> {
    if let Some(data) = board::dispatch(function, params).await? {
        return Ok(Some(data));
    }
    if let Some(data) = finance::dispatch(function, params).await? {
        return Ok(Some(data));
    }
    if let Some(data) = flow::dispatch(function, params).await? {
        return Ok(Some(data));
    }
    if let Some(data) = holder::dispatch(function, params).await? {
        return Ok(Some(data));
    }
    if let Some(data) = issue::dispatch(function, params).await? {
        return Ok(Some(data));
    }
    if let Some(data) = other::dispatch(function, params).await? {
        return Ok(Some(data));
    }
    if let Some(data) = quote::dispatch(function, params).await? {
        return Ok(Some(data));
    }
    if let Some(data) = research::dispatch(function, params).await? {
        return Ok(Some(data));
    }
    valuation::dispatch(function, params).await
}
