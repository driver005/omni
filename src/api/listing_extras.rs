use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::scrape::listing_url;
use crate::scrape::model::vertical::{ListingBatch, SimilarListings};
use crate::scrape::model::views::{ListingViews, ViewCount};
use crate::state::AppState;

/// Maximum listings a batch call accepts.
const BATCH_MAX: usize = 20;
/// Maximum listings a views call accepts.
const VIEWS_MAX: usize = 50;

/// Query of `/api/listings/batch` and `/api/listings/views`.
#[derive(Debug, Deserialize)]
pub struct IdsQuery {
    /// Comma-separated listing ids.
    pub ids: String,
}

fn parse_ids(raw: &str, max: usize) -> Result<Vec<String>, AppError> {
    let mut ids: Vec<String> = Vec::new();
    for part in raw.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if !part.chars().all(|character| character.is_ascii_digit()) {
            return Err(AppError::BadRequest(format!(
                "'{part}' is not a listing id"
            )));
        }
        if !ids.iter().any(|id| id == part) {
            ids.push(part.to_owned());
        }
    }
    if ids.is_empty() {
        return Err(AppError::BadRequest("ids must not be empty".to_owned()));
    }
    if ids.len() > max {
        return Err(AppError::BadRequest(format!(
            "at most {max} listings per call"
        )));
    }
    Ok(ids)
}

/// Full details for up to twenty listings.
///
/// # Errors
///
/// Returns a bad-request error for malformed ids and an upstream error when a
/// listing page does not parse. Deleted listings land in `not_found`.
pub async fn batch(
    State(state): State<AppState>,
    Query(query): Query<IdsQuery>,
) -> Result<Json<ListingBatch>, AppError> {
    let ids = parse_ids(&query.ids, BATCH_MAX)?;
    let scraper = state.scraper();
    let mut listings = Vec::new();
    let mut not_found = Vec::new();
    for id in ids {
        match scraper.fetch_listing(&listing_url(&id)).await {
            Ok(detail) => listings.push(detail),
            Err(AppError::BadRequest(_) | AppError::NotFound(_)) => not_found.push(id),
            Err(error) => return Err(error),
        }
    }
    Ok(Json(ListingBatch {
        count: listings.len(),
        listings,
        not_found,
    }))
}

/// The similar-ads block of one listing page.
///
/// # Errors
///
/// Returns an upstream error when the page cannot be fetched and a parse error
/// when the block is missing.
pub async fn similar(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SimilarListings>, AppError> {
    let html = state.scraper().get(&listing_url(&id)).await?;
    let mut results = state.scraper().parser().similar_listings(&html)?;
    results.retain(|card| card.id != id);
    Ok(Json(SimilarListings {
        listing_id: id,
        count: results.len(),
        results,
    }))
}

/// View counts for up to fifty listings.
///
/// # Errors
///
/// Returns a bad-request error for malformed ids and a parse error when the
/// counter markup changed. Deleted listings report `views: null`.
pub async fn views(
    State(state): State<AppState>,
    Query(query): Query<IdsQuery>,
) -> Result<Json<ListingViews>, AppError> {
    let ids = parse_ids(&query.ids, VIEWS_MAX)?;
    let scraper = state.scraper();
    let mut views = Vec::new();
    for id in ids {
        let link = listing_url(&id);
        let count = match scraper.get(&link).await {
            Ok(html) => Some(scraper.parser().view_count(&html)?),
            Err(AppError::BadRequest(_) | AppError::NotFound(_)) => None,
            Err(error) => return Err(error),
        };
        views.push(ViewCount {
            id,
            link,
            views: count,
        });
    }
    Ok(Json(ListingViews { views }))
}
