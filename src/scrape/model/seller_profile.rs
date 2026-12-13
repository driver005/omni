use serde::Serialize;

use super::category::CategoryCount;
use super::pagination::Pagination;

/// One reputation badge such as satisfaction or reliability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RatingBadge {
    /// Level from 0 to 2.
    pub level: i64,
    /// Label the site shows for that level.
    pub label: Option<String>,
}

/// Seller reputation block.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct SellerRating {
    /// Satisfaction score between 0 and 1.
    pub score: Option<f64>,
    /// Overall satisfaction badge.
    pub satisfaction: Option<RatingBadge>,
    /// Friendliness badge.
    pub friendliness: Option<RatingBadge>,
    /// Reliability badge.
    pub reliability: Option<RatingBadge>,
    /// Share of answered messages.
    pub reply_rate_percent: Option<i64>,
    /// Typical reply delay text.
    pub reply_time: Option<String>,
}

/// The store a commercial seller runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreRef {
    /// Store id.
    pub id: String,
    /// Store name.
    pub name: Option<String>,
    /// URL slug.
    pub slug: Option<String>,
    /// Canonical store URL.
    pub link: String,
}

/// Public seller profile.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct SellerProfile {
    /// User id.
    pub id: String,
    /// Display name.
    pub name: Option<String>,
    /// Canonical seller URL.
    pub link: String,
    /// `private` or `commercial`.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// `private` or `commercial`.
    pub account_type: Option<String>,
    /// Member-since date.
    pub member_since: Option<String>,
    /// Whether the seller accepts secure payment.
    pub has_secure_payment: Option<bool>,
    /// Currently online listings.
    pub active_listings: Option<i64>,
    /// Lifetime listing count.
    pub total_listings: Option<i64>,
    /// Followers.
    pub followers: Option<i64>,
    /// Reputation block when the profile carries badges.
    pub rating: Option<SellerRating>,
    /// Store the seller runs.
    pub store: Option<StoreRef>,
}

/// Payload of `/api/sellers/{id}/listings` and `/api/stores/{id}/listings`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Inventory {
    /// Owner id: seller user id or store id.
    pub owner_id: String,
    /// Number of returned cards.
    pub count: usize,
    /// Listing cards in display order.
    pub results: Vec<super::ListingCard>,
    /// Category histogram when the page carries one.
    pub category_counts: Vec<CategoryCount>,
    /// Pagination block.
    pub pagination: Pagination,
}
