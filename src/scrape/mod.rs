//! Kleinanzeigen HTTP scraping: rate-limited client and HTML parsers.

mod block_guard;
mod client;
mod exit_budget;
pub mod model;
mod parser;
mod proxy_pool;

pub use client::{
    category_url, listing_url, location_search_url, location_url, nearest_location_url, seller_url,
    store_inventory_url, store_url, suggestions_url, top_locations_url, ScrapeClient, BASE,
};
pub use model::category::{CategoryCard, CategoryCount, CategoryNode, CategoryTree};
pub use model::filter::{CategoryFilters, FilterDefinition, FilterOption};
pub use model::location::{Location, LocationSearch, Locations};
pub use model::pagination::Pagination;
pub use model::seller_profile::{Inventory, RatingBadge, SellerProfile, SellerRating, StoreRef};
pub use model::store::{OpeningHours, StoreAddress, StoreProfile};
pub use model::suggestion::{Suggestion, SuggestionCategory, Suggestions};
pub use model::vertical::{ListingBatch, SimilarListings, VerticalSearch};
pub use model::views::{ListingViews, ViewCount};
pub use model::{Attribute, ListingCard, ListingDetail, SearchPage, SearchQuery, Seller};
pub use parser::{price_cents, Parser};
