use axum::extract::{Path, Query, State};
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::scrape::model::location::{Location, LocationSearch, Locations};
use crate::scrape::{location_search_url, location_url, nearest_location_url, top_locations_url};
use crate::state::AppState;

/// Query for the location lookup.
#[derive(Debug, Deserialize)]
pub struct LocationQuery {
    /// Name or postal code.
    pub q: String,
    /// Maximum matches, capped at 50.
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_limit() -> u32 {
    20
}

/// Query for the nearest-location lookup.
#[derive(Debug, Deserialize)]
pub struct NearestQuery {
    /// Latitude in degrees.
    pub lat: f64,
    /// Longitude in degrees.
    pub lon: f64,
}

/// Cities, districts and postal codes matching a term.
///
/// # Errors
///
/// Returns a bad-request error for a blank term, an upstream error when the page
/// cannot be fetched, and a parse error when the list container is missing.
pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<LocationQuery>,
) -> Result<Json<LocationSearch>, AppError> {
    let term = query.q.trim();
    if term.is_empty() {
        return Err(AppError::BadRequest("q is required".to_owned()));
    }
    let url = location_search_url(term, query.limit.clamp(1, 50))?;
    let html = state.scraper().get(&url).await?;
    let locations = state.scraper().parser().locations(&html)?;
    Ok(Json(LocationSearch {
        query: term.to_owned(),
        count: locations.len(),
        locations,
    }))
}

/// One location with its children.
///
/// # Errors
///
/// Returns an upstream error when the page cannot be fetched and a parse error
/// when the detail container is missing.
pub async fn detail(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Location>, AppError> {
    let html = state.scraper().get(&location_url(&id)).await?;
    let location = state.scraper().parser().location(&html)?;
    Ok(Json(location))
}

/// The location a coordinate pair falls in.
///
/// # Errors
///
/// Returns a bad-request error for out-of-range coordinates, an upstream error
/// when the page cannot be fetched, a parse error when the list container is
/// missing, and not-found when no location matches.
pub async fn nearest(
    State(state): State<AppState>,
    Query(query): Query<NearestQuery>,
) -> Result<Json<Location>, AppError> {
    if !(-90.0..=90.0).contains(&query.lat) || !(-180.0..=180.0).contains(&query.lon) {
        return Err(AppError::BadRequest(
            "lat must be within -90..90 and lon within -180..180".to_owned(),
        ));
    }
    let url = nearest_location_url(query.lat, query.lon)?;
    let html = state.scraper().get(&url).await?;
    let location = state
        .scraper()
        .parser()
        .locations(&html)?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::NotFound("no location at these coordinates".to_owned()))?;
    Ok(Json(location))
}

/// The top cities.
///
/// # Errors
///
/// Returns an upstream error when the page cannot be fetched and a parse error
/// when the list container is missing.
pub async fn top(State(state): State<AppState>) -> Result<Json<Locations>, AppError> {
    let html = state.scraper().get(&top_locations_url()).await?;
    let locations = state.scraper().parser().locations(&html)?;
    Ok(Json(Locations {
        count: locations.len(),
        locations,
    }))
}
