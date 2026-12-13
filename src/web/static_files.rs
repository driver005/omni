use axum::http::header;
use axum::response::IntoResponse;

const HTMX: &[u8] = include_bytes!("../../static/htmx.min.js");
const UPLOT_JS: &[u8] = include_bytes!("../../static/uplot.iife.min.js");
const UPLOT_CSS: &[u8] = include_bytes!("../../static/uplot.min.css");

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
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        UPLOT_CSS,
    )
        .into_response()
}

fn script(bytes: &'static [u8]) -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        bytes,
    )
        .into_response()
}
