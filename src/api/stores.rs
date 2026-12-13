use axum::extract::{Path, Query, State};
use axum::Json;

use crate::api::sellers::PageQuery;
use crate::error::AppError;
use crate::scrape::model::seller_profile::Inventory;
use crate::scrape::model::store::StoreProfile;
use crate::scrape::Pagination;
use crate::scrape::{seller_url, store_inventory_url, store_url};
use crate::state::AppState;

/// Public store profile.
///
/// # Errors
///
/// Returns an upstream error when the page cannot be fetched and a parse error
/// when the store block is missing.
pub async fn profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<StoreProfile>, AppError> {
    let html = state.scraper().get(&store_url(&id)).await?;
    let mut profile = state.scraper().parser().store_profile(&html)?;
    if let Some(seller_id) = profile.seller_id.clone() {
        let seller_url = seller_url(&seller_id);
        if let Ok(seller_html) = state.scraper().get(&seller_url).await {
            if let Ok(seller) = state.scraper().parser().seller_profile(&seller_html) {
                profile.seller = Some(seller);
            }
        }
    }
    Ok(Json(profile))
}

/// A store's current inventory.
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
    let mut url = store_inventory_url(&id);
    if let Some(page) = query.page.filter(|page| *page > 1) {
        url.push_str(&format!("&pageNum={page}"));
    }
    let html = state.scraper().get(&url).await?;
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
