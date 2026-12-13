use serde::Serialize;

use super::category::{CategoryCard, CategoryCount};
use super::pagination::Pagination;
use super::ListingCard;

/// Payload of `/api/cars/search`, `/api/real-estate/search` and `/api/jobs/search`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VerticalSearch {
    /// Free-text keywords.
    pub query: Option<String>,
    /// The category preset that was applied.
    pub category: Option<CategoryCard>,
    /// Listing cards in display order.
    pub results: Vec<ListingCard>,
    /// Category histogram when the page carries one.
    pub category_counts: Vec<CategoryCount>,
    /// Pagination block.
    pub pagination: Pagination,
}

/// Payload of `/api/listings/batch`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListingBatch {
    /// Number of found listings.
    pub count: usize,
    /// Parsed listing details.
    pub listings: Vec<super::ListingDetail>,
    /// Ids that no longer resolve.
    pub not_found: Vec<String>,
}

/// Payload of `/api/listings/{id}/similar`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SimilarListings {
    /// The listing the recommendations belong to.
    pub listing_id: String,
    /// Number of recommendations.
    pub count: usize,
    /// The similar-ads block.
    pub results: Vec<ListingCard>,
}
