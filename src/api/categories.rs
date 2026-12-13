use axum::extract::{Path, State};
use axum::Json;

use crate::error::AppError;
use crate::scrape::category_url;
use crate::scrape::model::category::{CategoryCard, CategoryTree};
use crate::scrape::model::filter::CategoryFilters;
use crate::state::AppState;

fn count_nodes(nodes: &[crate::scrape::model::category::CategoryNode]) -> usize {
    nodes
        .iter()
        .map(|node| 1 + count_nodes(&node.children))
        .sum()
}

/// The category tree.
///
/// # Errors
///
/// Returns an upstream error when the page cannot be fetched and a parse error
/// when the tree container is missing.
pub async fn tree(State(state): State<AppState>) -> Result<Json<CategoryTree>, AppError> {
    let html = state.scraper().get(&category_url("0")).await?;
    let categories = state.scraper().parser().categories(&html)?;
    Ok(Json(CategoryTree {
        count: count_nodes(&categories),
        categories,
    }))
}

/// The filters one category supports.
///
/// # Errors
///
/// Returns an upstream error when the page cannot be fetched and a parse error
/// when the filter container is missing.
pub async fn filters(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<CategoryFilters>, AppError> {
    let html = state.scraper().get(&category_url(&id)).await?;
    let (category, filters) = state.scraper().parser().category_filters(&html)?;
    let category = category.or_else(|| {
        Some(CategoryCard {
            id: id.clone(),
            ..CategoryCard::default()
        })
    });
    Ok(Json(CategoryFilters {
        category,
        count: filters.len(),
        filters,
    }))
}
