use serde::Serialize;

/// One Kleinanzeigen location: a state, city, district or postal-code area.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Location {
    /// Location id.
    pub id: String,
    /// Display name.
    pub name: Option<String>,
    /// Canonical search URL for the location.
    pub link: String,
    /// Postal code when the location is one.
    pub postal_code: Option<String>,
    /// State / region name.
    pub state: Option<String>,
    /// Latitude in degrees.
    pub latitude: Option<f64>,
    /// Longitude in degrees.
    pub longitude: Option<f64>,
    /// Default search radius in kilometres.
    pub radius_km: Option<f64>,
    /// Parent location id.
    pub parent_id: Option<String>,
    /// Number of child locations.
    pub children_count: Option<i64>,
    /// Child locations when the page lists them.
    pub children: Vec<Location>,
}

/// Payload of `/api/locations/search`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LocationSearch {
    /// The search term.
    pub query: String,
    /// Number of returned matches.
    pub count: usize,
    /// Matches, best first.
    pub locations: Vec<Location>,
}

/// Payload of `/api/locations/top` and `/api/locations/nearest`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Locations {
    /// Number of returned locations.
    pub count: usize,
    /// Locations in display order.
    pub locations: Vec<Location>,
}
