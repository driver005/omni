use serde::{Deserialize, Serialize};

pub mod category;
pub mod filter;
pub mod location;
pub mod pagination;
pub mod seller_profile;
pub mod store;
pub mod suggestion;
pub mod vertical;
pub mod views;

/// One listing card as it appears in a search result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingCard {
    /// Upstream listing id.
    pub id: String,
    /// Title text.
    pub title: String,
    /// Absolute URL.
    pub url: String,
    /// Price in cents when the ad shows a number.
    pub price_cents: Option<i64>,
    /// Location text as shown in the card.
    pub location: Option<String>,
    /// Posted date text as shown in the card.
    pub posted_at: Option<String>,
    /// First image URL.
    pub image_url: Option<String>,
}

/// One page of search results.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SearchPage {
    /// Cards in display order.
    pub listings: Vec<ListingCard>,
    /// Total result count when the page states it.
    pub total: Option<i64>,
    /// Highest page number in the pagination control.
    pub last_page: Option<i64>,
}

/// One attribute row on a listing page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attribute {
    /// Internal key such as `autos.marke` when present.
    pub key: Option<String>,
    /// Human label.
    pub name: String,
    /// Display value.
    pub value: String,
    /// Unit such as `km` or `PS`.
    pub unit: Option<String>,
}

/// Seller facts shown on a listing page.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Seller {
    /// Display name.
    pub name: Option<String>,
    /// `private` or `commercial` when detectable.
    pub kind: Option<String>,
    /// Seller profile URL.
    pub url: Option<String>,
    /// Member-since text.
    pub member_since: Option<String>,
    /// Location text.
    pub location: Option<String>,
}

/// Full listing detail page.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ListingDetail {
    /// Upstream listing id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Absolute URL.
    pub url: String,
    /// Description text.
    pub description: Option<String>,
    /// Price in cents when numeric.
    pub price_cents: Option<i64>,
    /// Raw price text such as `VB` or `1.234 €`.
    pub price_text: Option<String>,
    /// Whether the ad says the price is negotiable.
    pub negotiable: bool,
    /// Category id from the breadcrumb when present.
    pub category_id: Option<String>,
    /// Category name from the breadcrumb.
    pub category_name: Option<String>,
    /// Image URLs in order.
    pub images: Vec<String>,
    /// Attribute rows.
    pub attributes: Vec<Attribute>,
    /// Seller block.
    pub seller: Seller,
    /// Location text.
    pub location: Option<String>,
    /// Postal code when the location contains one.
    pub postal_code: Option<String>,
    /// Posted date text.
    pub posted_at: Option<String>,
    /// View count when shown.
    pub views: Option<i64>,
}

/// Parameters for one search request.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchQuery {
    /// Free-text keywords.
    pub keywords: String,
    /// Category id.
    pub category_id: Option<String>,
    /// Minimum price in cents.
    pub min_price_cents: Option<i64>,
    /// Maximum price in cents.
    pub max_price_cents: Option<i64>,
    /// Location id.
    pub location_id: Option<String>,
    /// Radius in kilometres.
    pub radius_km: Option<u32>,
    /// One-based page number.
    pub page: Option<u32>,
    /// Upstream `attr[<key>]` filters such as `autos.marke`.
    pub attributes: Vec<(String, String)>,
    /// Upstream sort token: `newest`, `price_asc`, `price_desc` or `distance`.
    pub sort: Option<String>,
    /// `private` or `commercial`.
    pub seller_type: Option<String>,
    /// `offer` or `wanted`.
    pub ad_type: Option<String>,
}
