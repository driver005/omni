//! JSON API.

use axum::routing::get;
use axum::Router;

use crate::state::AppState;

mod crawl;
mod health;
mod listings;
mod products;
mod searches;

/// Mounts every JSON route.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health::health))
        .route("/api/crawl", axum::routing::post(crawl::crawl))
        .route("/api/listings/recent", get(listings::recent))
        .route("/api/listings/{id}", get(listings::detail))
        .route("/api/products", get(products::list))
        .route("/api/products/{id}/history", get(products::history))
        .route("/api/searches", get(searches::list).post(searches::create))
        .route(
            "/api/searches/{id}",
            axum::routing::delete(searches::delete),
        )
        .with_state(state)
}
