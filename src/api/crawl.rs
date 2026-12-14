use axum::extract::State;
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::jobs::{run_keyword_search, CrawlReport};
use crate::state::AppState;

/// Request body for a manual crawl.
#[derive(Debug, Deserialize)]
pub struct CrawlRequest {
    /// Search keywords.
    pub keywords: String,
    /// Result pages to walk, capped at ten.
    #[serde(default = "default_pages")]
    pub max_pages: u32,
}

fn default_pages() -> u32 {
    1
}

/// Runs a keyword crawl and returns the report.
///
/// # Errors
///
/// Returns a bad-request error for blank keywords and upstream errors from the search fetch.
pub async fn crawl(
    State(state): State<AppState>,
    Json(request): Json<CrawlRequest>,
) -> Result<Json<CrawlReport>, AppError> {
    if request.keywords.trim().is_empty() {
        return Err(AppError::BadRequest("keywords are required".to_owned()));
    }
    let report = run_keyword_search(
        state.database(),
        state.scraper(),
        state.analyst().as_ref(),
        request.keywords.trim(),
        request.max_pages.clamp(1, 10),
        None,
    )
    .await?;
    Ok(Json(report))
}
