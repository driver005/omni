use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::db::repo::Repo;
use crate::error::AppError;
use crate::sources;
use crate::state::AppState;

/// Reports configured marketplace connectors and their status.
///
/// # Errors
///
/// Returns a storage error when the store count cannot be read.
pub async fn list(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    let config = state.config().sources();
    let stores = Repo::new(state.database()).shopify_stores().await?;
    let ebay_api = config.ebay_client_id().is_some() && config.ebay_client_secret().is_some();
    let mut sources = Vec::new();
    for key in sources::SEARCH_SOURCES {
        sources.push(json!({
            "key": key,
            "label": sources::label(key),
            "kind": "marketplace",
            "enabled": true,
        }));
    }
    sources.push(json!({
        "key": "shopify",
        "label": sources::label("shopify"),
        "kind": "shop",
        "enabled": !stores.is_empty(),
    }));
    Ok(Json(json!({
        "sources": sources,
        "amazon": { "domain": config.amazon_domain() },
        "ebay": {
            "marketplace": config.ebay_marketplace(),
            "browse_api": ebay_api,
            "mode": if ebay_api { "browse-api" } else { "html" }
        },
        "shopify": {
            "stores": stores.len(),
            "max_pages": config.shopify_max_pages()
        }
    })))
}
