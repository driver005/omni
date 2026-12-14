//! htmx + maud pages: the editorial dashboard suite.

use axum::routing::{get, post};
use axum::Router;

use crate::state::AppState;

mod components;
mod dashboard;
mod format;
mod layout;
mod listings;
mod notifications;
mod product;
mod products;
mod searches;
mod settings;
mod static_files;

/// Mounts every HTML route.
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(dashboard::page))
        .route("/products", get(products::page))
        .route("/partials/products", get(products::partial))
        .route("/products/{id}", get(product::page))
        .route("/listings", get(listings::page))
        .route("/partials/listings", get(listings::partial))
        .route("/searches", get(searches::page).post(searches::create))
        .route("/searches/{id}/toggle", post(searches::toggle))
        .route("/searches/{id}/crawl", post(searches::crawl))
        .route("/notifications", get(notifications::page))
        .route("/notifications/{id}/read", post(notifications::mark_read))
        .route("/notifications/read-all", post(notifications::mark_all))
        .route("/settings", get(settings::page))
        .route("/settings/proxies/refresh", post(settings::refresh_proxies))
        .route("/stores", post(settings::add_store))
        .route("/stores/{id}/toggle", post(settings::toggle_store))
        .route("/stores/{id}/remove", post(settings::remove_store))
        .route("/stores/{id}/sync", post(settings::sync_store))
        .route("/crawl", post(crawl))
        .route("/static/htmx.min.js", get(static_files::htmx))
        .route("/static/uplot.iife.min.js", get(static_files::uplot_js))
        .route("/static/uplot.min.css", get(static_files::uplot_css))
        .route("/static/app.css", get(static_files::app_css))
        .route("/static/app.js", get(static_files::app_js))
        .with_state(state)
}

/// Human label for a listing source key.
pub(crate) fn sources_label(source: &str) -> &'static str {
    crate::sources::label(source)
}

/// Crawl form from the top-bar dialog; answers a toast fragment.
async fn crawl(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::Form(form): axum::Form<CrawlForm>,
) -> axum::response::Html<String> {
    let keywords = form.keywords.trim();
    if keywords.is_empty() {
        return axum::response::Html(
            layout::toast("bad", "Bitte einen Suchbegriff angeben.").into_string(),
        );
    }
    let max_pages = form.max_pages.unwrap_or(1).clamp(1, 3);
    match crate::jobs::run_keyword_search(
        state.database(),
        state.scraper(),
        state.analyst().as_ref(),
        keywords,
        max_pages,
        None,
    )
    .await
    {
        Ok(report) => axum::response::Html(
            layout::toast(
                if report.errors.is_empty() {
                    "good"
                } else {
                    "bad"
                },
                &format!(
                    "{} Anzeigen gelesen, {} neu, {} aktualisiert, {} Fehler.",
                    report.fetched,
                    report.inserted,
                    report.updated,
                    report.errors.len()
                ),
            )
            .into_string(),
        ),
        Err(error) => axum::response::Html(
            layout::toast("bad", &format!("Crawl fehlgeschlagen: {error}")).into_string(),
        ),
    }
}

/// Crawl dialog form.
#[derive(Debug, serde::Deserialize)]
struct CrawlForm {
    #[serde(default)]
    keywords: String,
    #[serde(default)]
    max_pages: Option<u32>,
}
