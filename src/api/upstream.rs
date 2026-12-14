//! Temporary: consumed by the upcoming upstream handlers.
#![allow(dead_code)]

//! Upstream-compatible routes.
//!
//! The Python API serves every path twice, at the root and under `/kleinanzeigen`, and documents
//! these 19 endpoints. This module keeps that switchboard in one place so handlers stay small.

use axum::Router;

use crate::state::AppState;

/// Every upstream path, in the order the reference server lists them.
pub const PATHS: &[&str] = &[
    "/listings/details",
    "/search/suggestions",
    "/search",
    "/cars/search",
    "/real-estate/search",
    "/jobs/search",
    "/listings/details/batch",
    "/listings/similar",
    "/listings/views",
    "/sellers/profile",
    "/sellers/listings",
    "/stores/profile",
    "/stores/listings",
    "/categories",
    "/categories/filters",
    "/locations/search",
    "/locations/details",
    "/locations/nearest",
    "/locations/top",
];

/// Mounts `path` and `/kleinanzeigen/path` onto the same handler.
pub fn mount<H, T>(router: Router<AppState>, path: &'static str, handler: H) -> Router<AppState>
where
    H: axum::handler::Handler<T, AppState> + Clone + Send + Sync + 'static,
    T: 'static,
{
    router
        .route(path, axum::routing::get(handler.clone()))
        .route(
            &format!("/kleinanzeigen{path}"),
            axum::routing::get(handler),
        )
}
