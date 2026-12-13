use serde::Serialize;

/// View count of one listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ViewCount {
    /// Upstream listing id.
    pub id: String,
    /// Canonical listing URL.
    pub link: String,
    /// View count when the page shows one.
    pub views: Option<i64>,
}

/// Payload of `/api/listings/views`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListingViews {
    /// Counts in request order.
    pub views: Vec<ViewCount>,
}
