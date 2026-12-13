use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::db::repo::Repo;
use crate::error::AppError;
use crate::state::AppState;

/// Query for the product list.
#[derive(Debug, Deserialize)]
pub struct ProductQuery {
    /// Max rows, capped at 200.
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_limit() -> i64 {
    50
}

/// Lists products ordered by linked listings.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ProductQuery>,
) -> Result<Json<Value>, AppError> {
    let rows = Repo::new(state.database())
        .products(query.limit.clamp(1, 200))
        .await?;
    Ok(Json(json!(rows)))
}

/// Returns one product's price history as chart-ready JSON.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn history(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let points = Repo::new(state.database()).history(&id).await?;
    let labels: Vec<&str> = points
        .iter()
        .map(|point| point.observed_at.as_str())
        .collect();
    let values: Vec<f64> = points
        .iter()
        .map(|point| point.price_cents as f64 / 100.0)
        .collect();
    Ok(Json(
        json!({ "product_id": id, "labels": labels, "values": values }),
    ))
}
