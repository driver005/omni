//! Upstream-compatible routes.
//!
//! The Python API serves every path twice, at the root and under `/kleinanzeigen`, and documents
//! these 19 endpoints. This module keeps that switchboard in one place so handlers stay small.

use axum::routing::get;
use axum::Router;

use crate::state::AppState;
use crate::upstream::handlers;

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
        .route(path, get(handler.clone()))
        .route(&format!("/kleinanzeigen{path}"), get(handler))
}

/// Mounts every upstream endpoint at its path and under `/kleinanzeigen`.
pub fn routes(router: Router<AppState>) -> Router<AppState> {
    let router = mount(router, "/listings/details", get(handlers::route_details));
    let router = mount(
        router,
        "/search/suggestions",
        get(handlers::route_suggestions),
    );
    let router = mount(router, "/search", get(handlers::route_search));
    let router = mount(router, "/cars/search", get(handlers::route_cars));
    let router = mount(
        router,
        "/real-estate/search",
        get(handlers::route_real_estate),
    );
    let router = mount(router, "/jobs/search", get(handlers::route_jobs));
    let router = mount(
        router,
        "/listings/details/batch",
        get(handlers::route_batch),
    );
    let router = mount(router, "/listings/similar", get(handlers::route_similar));
    let router = mount(router, "/listings/views", get(handlers::route_views));
    let router = mount(
        router,
        "/sellers/profile",
        get(handlers::route_seller_profile),
    );
    let router = mount(
        router,
        "/sellers/listings",
        get(handlers::route_seller_listings),
    );
    let router = mount(
        router,
        "/stores/profile",
        get(handlers::route_store_profile),
    );
    let router = mount(
        router,
        "/stores/listings",
        get(handlers::route_store_listings),
    );
    let router = mount(router, "/categories", get(handlers::route_categories));
    let router = mount(
        router,
        "/categories/filters",
        get(handlers::route_category_filters),
    );
    let router = mount(
        router,
        "/locations/search",
        get(handlers::route_location_search),
    );
    let router = mount(
        router,
        "/locations/details",
        get(handlers::route_location_details),
    );
    let router = mount(
        router,
        "/locations/nearest",
        get(handlers::route_location_nearest),
    );
    mount(router, "/locations/top", get(handlers::route_top_locations))
}
