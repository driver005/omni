use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::error::AppError;
use crate::state::AppState;

/// Diagnostics health: process state plus the stored listing count.
///
/// # Errors
///
/// Returns a storage error when the count query fails.
pub async fn health(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let listings = crate::db::query::scalar_i64(
        state.database(),
        "SELECT count(*) FROM listings",
        Vec::new(),
    )
    .await?;
    Ok(Json(json!({
        "status": "ok",
        "listings": listings,
        "ai": state.config().ai().provider(),
        "proxy": state.config().proxy().is_some(),
    })))
}

/// Health payload matching the reference server: status plus the endpoint list.
pub async fn upstream_health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "endpoints": crate::api::upstream::PATHS,
    }))
}
