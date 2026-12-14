//! JSON API.

use axum::routing::get;
use axum::Router;

use crate::state::AppState;

mod categories;
mod crawl;
mod health;
mod inbound;
mod listing_extras;
mod listings;
mod locations;
mod notifications;
pub mod pagination;
mod products;
mod proxies;
mod searches;
mod sellers;
mod shopify_stores;
mod sources;
mod stores;
mod suggestions;
pub mod upstream;
mod verticals;

/// Mounts every JSON route.
pub fn router(state: AppState) -> Router {
    let router: Router<AppState> = Router::new()
        .route("/api/health", get(health::health))
        .route("/health", get(health::upstream_health))
        .route("/kleinanzeigen/health", get(health::upstream_health))
        .route("/api/crawl", axum::routing::post(crawl::crawl))
        .route("/api/listings/recent", get(listings::recent))
        .route("/api/listings/batch", get(listing_extras::batch))
        .route("/api/listings/views", get(listing_extras::views))
        .route("/api/listings/{id}", get(listings::detail))
        .route("/api/listings/{id}/similar", get(listing_extras::similar))
        .route("/api/products", get(products::list))
        .route("/api/products/{id}/history", get(products::history))
        .route("/api/searches", get(searches::list).post(searches::create))
        .route(
            "/api/searches/{id}",
            axum::routing::delete(searches::delete),
        )
        .route("/api/notifications", get(notifications::list))
        .route("/api/proxies", get(proxies::status))
        .route(
            "/api/proxies/refresh",
            axum::routing::post(proxies::refresh),
        )
        .route("/api/inbound/email", axum::routing::post(inbound::email))
        .route("/api/search/suggestions", get(suggestions::suggestions))
        .route("/api/sellers/{id}", get(sellers::profile))
        .route("/api/sellers/{id}/listings", get(sellers::listings))
        .route("/api/sources", get(sources::list))
        .route(
            "/api/shopify-stores",
            get(shopify_stores::list).post(shopify_stores::create),
        )
        .route(
            "/api/shopify-stores/{id}",
            axum::routing::delete(shopify_stores::remove),
        )
        .route(
            "/api/shopify-stores/{id}/sync",
            axum::routing::post(shopify_stores::sync),
        )
        .route("/api/stores/{id}", get(stores::profile))
        .route("/api/stores/{id}/listings", get(stores::listings))
        .route("/api/categories", get(categories::tree))
        .route("/api/categories/{id}/filters", get(categories::filters))
        .route("/api/locations/search", get(locations::search))
        .route("/api/locations/nearest", get(locations::nearest))
        .route("/api/locations/top", get(locations::top))
        .route("/api/locations/{id}", get(locations::detail))
        .route("/api/cars/search", get(verticals::cars))
        .route("/api/real-estate/search", get(verticals::real_estate))
        .route("/api/jobs/search", get(verticals::jobs));
    upstream::routes(router).with_state(state)
}
