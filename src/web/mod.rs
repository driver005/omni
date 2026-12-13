//! htmx pages.

use axum::Router;
use axum::routing::get;

use crate::state::AppState;

mod index;
mod static_files;

/// Mounts every HTML route.
#[must_use]
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index::index))
        .route("/static/htmx.min.js", get(static_files::htmx))
        .route("/static/uplot.iife.min.js", get(static_files::uplot_js))
        .route("/static/uplot.min.css", get(static_files::uplot_css))
        .with_state(state)
}
