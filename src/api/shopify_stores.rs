use axum::extract::{Path, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::db::repo::Repo;
use crate::error::AppError;
use crate::jobs::run_shopify_sync;
use crate::sources::clean_domain;
use crate::state::AppState;

/// Shopify store creation body.
#[derive(Debug, Deserialize)]
pub struct CreateStore {
    /// Shop domain, with or without scheme.
    pub domain: String,
    /// Display name.
    #[serde(default)]
    pub name: Option<String>,
    /// Seconds between catalog syncs.
    #[serde(default = "default_interval")]
    pub interval_seconds: i64,
}

fn default_interval() -> i64 {
    3600
}

/// Lists configured Shopify stores.
///
/// # Errors
///
/// Returns a storage error when the query fails.
pub async fn list(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let stores = Repo::new(state.database()).shopify_stores().await?;
    Ok(Json(json!(stores)))
}

/// Adds or re-enables a Shopify-backed store.
///
/// # Errors
///
/// Returns a bad-request error for an invalid domain and a storage error when the write fails.
pub async fn create(
    State(state): State<AppState>,
    Json(request): Json<CreateStore>,
) -> Result<Json<Value>, AppError> {
    let domain = clean_domain(&request.domain)?;
    let name = request
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty());
    let id = Repo::new(state.database())
        .create_shopify_store(&domain, name, request.interval_seconds)
        .await?;
    Ok(Json(
        json!({ "id": id, "domain": domain, "status": "created" }),
    ))
}

/// Removes a Shopify store.
///
/// # Errors
///
/// Returns not-found for an unknown id and a storage error when the delete fails.
pub async fn remove(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let repo = Repo::new(state.database());
    if repo.shopify_store(&id).await?.is_none() {
        return Err(AppError::NotFound(format!("store {id}")));
    }
    repo.remove_shopify_store(&id).await?;
    Ok(Json(json!({ "id": id, "status": "removed" })))
}

/// Syncs one Shopify store immediately and returns the crawl report.
///
/// # Errors
///
/// Returns not-found for an unknown id and upstream errors when the catalog fetch fails.
pub async fn sync(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let repo = Repo::new(state.database());
    let store = repo
        .shopify_store(&id)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("store {id}")))?;
    let report = run_shopify_sync(
        state.database(),
        state.scraper(),
        state.analyst().as_ref(),
        &store,
        state.config().sources().shopify_max_pages(),
    )
    .await;
    repo.touch_shopify_store(&id).await?;
    let report = report?;
    Ok(Json(json!({
        "store": store.domain,
        "report": report,
    })))
}
