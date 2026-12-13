use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::error::AppError;
use crate::state::AppState;

/// Reports the free proxy pool state.
pub async fn status(State(state): State<AppState>) -> Json<Value> {
    let enabled = state.config().free_proxy() && state.config().proxy().is_none();
    Json(json!({
        "enabled": enabled,
        "static_proxy": state.config().proxy().is_some(),
        "working": state.scraper().pool_size(),
        "base": state.scraper().base(),
    }))
}

/// Downloads and revalidates the free proxy pool.
///
/// # Errors
///
/// Returns an error when no source could be downloaded.
pub async fn refresh(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let working = state.scraper().refresh_proxies().await?;
    Ok(Json(json!({ "working": working })))
}
