use serde::Serialize;

use super::seller_profile::SellerProfile;

/// Postal address of a store.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct StoreAddress {
    /// Street and house number.
    pub street: Option<String>,
    /// Postal code.
    pub postal_code: Option<String>,
    /// City.
    pub city: Option<String>,
    /// State.
    pub state: Option<String>,
    /// Kleinanzeigen location id.
    pub location_id: Option<String>,
    /// Latitude in degrees.
    pub latitude: Option<f64>,
    /// Longitude in degrees.
    pub longitude: Option<f64>,
}

/// One opening-hours row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpeningHours {
    /// Day range such as `Mo-Fr`.
    pub days: Option<String>,
    /// Time slots.
    pub hours: Vec<String>,
}

/// Public store profile.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct StoreProfile {
    /// Store id.
    pub id: String,
    /// Store name.
    pub name: Option<String>,
    /// URL slug.
    pub slug: Option<String>,
    /// Canonical store URL.
    pub link: String,
    /// Owner user id.
    pub seller_id: Option<String>,
    /// One-line summary.
    pub summary: Option<String>,
    /// Long description.
    pub description: Option<String>,
    /// Selling points.
    pub highlights: Vec<String>,
    /// External website.
    pub website: Option<String>,
    /// Phone numbers.
    pub phones: Vec<String>,
    /// `private` or `commercial`.
    pub account_type: Option<String>,
    /// Whether the store is active.
    pub is_active: Option<bool>,
    /// Whether the store is commercial.
    pub is_commercial: Option<bool>,
    /// Whether the store shows an ad showcase.
    pub has_showcase: Option<bool>,
    /// Logo URL.
    pub logo: Option<String>,
    /// Header image URL.
    pub header_image: Option<String>,
    /// Gallery image URLs.
    pub images: Vec<String>,
    /// Address block.
    pub address: StoreAddress,
    /// Opening hours.
    pub opening_hours: Vec<OpeningHours>,
    /// Legal notice / imprint.
    pub legal_notice: Option<String>,
    /// Owner profile when the page carries it.
    pub seller: Option<SellerProfile>,
}
