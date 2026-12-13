use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::scrape::model::seller_profile::{Inventory, SellerProfile};
use crate::scrape::seller_url;
use crate::scrape::Pagination;
use crate::state::AppState;

/// Optional page selector for inventory routes.
#[derive(Debug, Default, Deserialize)]
pub struct PageQuery {
    /// One-based page number.
    pub page: Option<u32>,
}

fn page_url(id: &str, page: Option<u32>) -> String {
    match page.filter(|page| *page > 1) {
        Some(page) => format!("{}&pageNum={page}", seller_url(id)),
        None => seller_url(id),
    }
}

/// Public seller profile.
///
/// # Errors
///
/// Returns an upstream error when the page cannot be fetched and a parse error
/// when the profile block is missing.
pub async fn profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SellerProfile>, AppError> {
    let html = state.scraper().get(&seller_url(&id)).await?;
    let profile = state.scraper().parser().seller_profile(&html)?;
    Ok(Json(profile))
}

/// A seller's current inventory.
///
/// # Errors
///
/// Returns an upstream error when the page cannot be fetched and a parse error
/// when the inventory container is missing.
pub async fn listings(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<PageQuery>,
) -> Result<Json<Inventory>, AppError> {
    let html = state.scraper().get(&page_url(&id, query.page)).await?;
    let results = state.scraper().parser().inventory(&html)?;
    let count = results.len();
    Ok(Json(Inventory {
        owner_id: id,
        count,
        results,
        category_counts: Vec::new(),
        pagination: Pagination::new(
            query.page.unwrap_or(1),
            25,
            Some(i64::try_from(count).unwrap_or(i64::MAX)),
        ),
    }))
}
