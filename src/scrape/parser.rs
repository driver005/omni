/// One parsed listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    /// Upstream id.
    pub id: String,
    /// Title text.
    pub title: String,
    /// Canonical URL.
    pub url: String,
    /// Price in cents, when the ad has one.
    pub price_cents: Option<i64>,
}

/// One parsed search result page.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchPage {
    /// Listings found on the page.
    pub listings: Vec<Listing>,
}
