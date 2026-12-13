//! JSON API.

use axum::routing::get;
use axum::Router;

use crate::state::AppState;

mod health;

/// Mounts every JSON route.
#[must_use]
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health::health))
        .with_state(state)
}
