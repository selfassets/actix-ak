#[path = "equity.rs"]
mod equity;
#[path = "other.rs"]
mod other;
#[path = "qvix.rs"]
mod qvix;
#[path = "shenwan.rs"]
mod shenwan;

use crate::modules::ak::index::dto::IndexQuery;
use serde_json::Value;

pub async fn dispatch(function: &str, query: IndexQuery) -> Result<Vec<Value>, String> {
    if let Some(result) = equity::dispatch(function, query.clone()).await {
        return result;
    }
    if let Some(result) = shenwan::dispatch(function, query.clone()).await {
        return result;
    }
    if let Some(result) = other::dispatch(function, query.clone()).await {
        return result;
    }
    if let Some(result) = qvix::dispatch(function, query).await {
        return result;
    }
    Err(format!("未实现的指数接口: {function}"))
}
