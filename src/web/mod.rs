//! htmx pages.

use axum::routing::get;
use axum::Router;

use crate::state::AppState;

mod format;
mod index;
mod partials;
mod product;
mod static_files;

/// Mounts every HTML route.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index::index))
        .route("/partials/recent", get(partials::recent))
        .route("/products/{id}", get(product::page))
        .route("/static/htmx.min.js", get(static_files::htmx))
        .route("/static/uplot.iife.min.js", get(static_files::uplot_js))
        .route("/static/uplot.min.css", get(static_files::uplot_css))
        .with_state(state)
}
