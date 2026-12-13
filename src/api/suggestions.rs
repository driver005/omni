use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::scrape::model::suggestion::Suggestions;
use crate::scrape::suggestions_url;
use crate::state::AppState;

/// Query for the autocomplete endpoint.
#[derive(Debug, Deserialize)]
pub struct SuggestionsQuery {
    /// Partial keyword.
    pub q: String,
    /// Maximum completions, capped at 20.
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_limit() -> u32 {
    10
}

/// Autocomplete suggestions from the search box.
///
/// # Errors
///
/// Returns a bad-request error for a blank query, an upstream error when the
/// autocomplete page cannot be fetched, and a parse error when its container is
/// missing.
pub async fn suggestions(
    State(state): State<AppState>,
    Query(query): Query<SuggestionsQuery>,
) -> Result<Json<Suggestions>, AppError> {
    let keywords = query.q.trim();
    if keywords.is_empty() {
        return Err(AppError::BadRequest("q is required".to_owned()));
    }
    let url = suggestions_url(keywords, query.limit.clamp(1, 20))?;
    let html = state.scraper().get(&url).await?;
    let suggestions = state.scraper().parser().suggestions(&html)?;
    Ok(Json(Suggestions {
        query: keywords.to_owned(),
        suggestions,
    }))
}
