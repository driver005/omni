//! Embedded stylesheets and scripts; nothing is loaded from disk or a CDN.

use axum::http::header;
use axum::response::IntoResponse;

const HTMX: &[u8] = include_bytes!("../../static/htmx.min.js");
const UPLOT_JS: &[u8] = include_bytes!("../../static/uplot.iife.min.js");
const UPLOT_CSS: &[u8] = include_bytes!("../../static/uplot.min.css");
const APP_CSS: &[u8] = include_bytes!("../../static/app.css");
const APP_JS: &[u8] = include_bytes!("../../static/app.js");

/// Serves the embedded htmx bundle.
#[must_use]
pub async fn htmx() -> impl IntoResponse {
    script(HTMX)
}

/// Serves the embedded uPlot bundle.
#[must_use]
pub async fn uplot_js() -> impl IntoResponse {
    script(UPLOT_JS)
}

/// Serves the embedded uPlot stylesheet.
#[must_use]
pub async fn uplot_css() -> impl IntoResponse {
    css(UPLOT_CSS)
}

/// Serves the compiled Tailwind stylesheet.
#[must_use]
pub async fn app_css() -> impl IntoResponse {
    css(APP_CSS)
}

/// Serves the small theme and interaction script.
#[must_use]
pub async fn app_js() -> impl IntoResponse {
    script(APP_JS)
}

fn script(bytes: &'static [u8]) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        bytes,
    )
        .into_response()
}

fn css(bytes: &'static [u8]) -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], bytes).into_response()
}
