use axum::extract::State;
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::jobs::{run_external_search, run_keyword_search, CrawlReport, SearchContext};
use crate::state::AppState;

/// Request body for a manual crawl.
#[derive(Debug, Deserialize)]
pub struct CrawlRequest {
    /// Search keywords.
    pub keywords: String,
    /// Result pages to walk, capped at ten.
    #[serde(default = "default_pages")]
    pub max_pages: u32,
    /// Source key: `kleinanzeigen` (default), `amazon` or `ebay`.
    #[serde(default)]
    pub source: Option<String>,
}

fn default_pages() -> u32 {
    1
}

/// Runs a keyword crawl and returns the report.
///
/// # Errors
///
/// Returns a bad-request error for blank keywords or an unsupported source and upstream errors
/// from the search fetch.
pub async fn crawl(
    State(state): State<AppState>,
    Json(request): Json<CrawlRequest>,
) -> Result<Json<CrawlReport>, AppError> {
    if request.keywords.trim().is_empty() {
        return Err(AppError::BadRequest("keywords are required".to_owned()));
    }
    let source = request.source.as_deref().unwrap_or("kleinanzeigen").trim();
    let max_pages = request.max_pages.clamp(1, 10);
    let report = if source == "kleinanzeigen" {
        run_keyword_search(
            state.database(),
            state.scraper(),
            state.analyst().as_ref(),
            request.keywords.trim(),
            max_pages,
            None,
        )
        .await?
    } else if matches!(source, "amazon" | "ebay") {
        let context = SearchContext {
            client: state.scraper(),
            analyst: state.analyst().as_ref(),
            config: state.config().sources(),
        };
        run_external_search(
            state.database(),
            &context,
            source,
            request.keywords.trim(),
            max_pages,
            None,
        )
        .await?
    } else {
        return Err(AppError::BadRequest(format!(
            "unsupported source '{source}': use kleinanzeigen, amazon, ebay or POST /api/shopify-stores/{{id}}/sync"
        )));
    };
    Ok(Json(report))
}
