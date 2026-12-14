//! Temporary: consumed by the upcoming upstream handlers.
#![allow(dead_code)]

//! Resolution of the upstream "ref" parameters.
//!
//! Upstream accepts an id, a link, or `id:<n>` in one parameter instead of separate id/url pairs.
//! These helpers normalize every accepted form to the canonical value and reject the rest with the
//! upstream message shape.

use url::Url;

use crate::error::AppError;

/// Resolves a listing reference: numeric id or a `/s-anzeige/...` link.
///
/// # Errors
///
/// Returns a bad-request error when neither form yields an id.
pub fn listing(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if is_digits(value) {
        return Ok(value.to_owned());
    }
    if let Some(index) = value.find("/s-anzeige/") {
        let segment = value[index..]
            .split(['?', '#'])
            .next()
            .unwrap_or_default()
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let id = segment.split('-').next().unwrap_or_default();
        if is_digits(id) {
            return Ok(id.to_owned());
        }
    }
    Err(AppError::BadRequest(format!(
        "'{value}': not a listing id or link"
    )))
}

/// Resolves a seller reference: numeric user id or a bestandsliste link.
///
/// # Errors
///
/// Returns a bad-request error when no user id can be extracted.
pub fn seller(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if is_digits(value) {
        return Ok(value.to_owned());
    }
    if let Ok(url) = Url::parse(value) {
        for (key, item) in url.query_pairs() {
            if key == "userId" && is_digits(&item) {
                return Ok(item.into_owned());
            }
        }
    }
    Err(AppError::BadRequest(format!(
        "'{value}': not a seller id or link"
    )))
}

/// Resolves a store reference: numeric id, slug or a `/pro/<slug>` link.
///
/// # Errors
///
/// Returns a bad-request error when the value is empty.
pub fn store(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(AppError::BadRequest("'': store is required".to_owned()));
    }
    if let Some(index) = value.find("/pro/") {
        let slug = value[index + "/pro/".len()..]
            .split(['?', '#', '/'])
            .next()
            .unwrap_or_default();
        if !slug.is_empty() {
            return Ok(slug.to_owned());
        }
    }
    Ok(value.to_owned())
}

/// Resolves a category reference: numeric id, `id:<n>`, or a category link.
///
/// # Errors
///
/// Returns a bad-request error when no category id can be extracted; names are resolved by the
/// caller through the category tree.
pub fn category_id(value: &str) -> Result<Option<String>, AppError> {
    let value = value.trim();
    let digits = value.strip_prefix("id:").unwrap_or(value).trim();
    if is_digits(digits) {
        return Ok(Some(digits.to_owned()));
    }
    if let Some(index) = value.find("/c") {
        let id: String = value[index + 2..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if !id.is_empty() {
            return Ok(Some(id));
        }
    }
    if value.is_empty() {
        return Err(AppError::BadRequest("category is required".to_owned()));
    }
    Ok(None)
}

/// Resolves a location reference: `id:<n>`, a five-digit postal code, or a name.
#[must_use]
pub fn location(value: &str) -> LocationRef {
    let value = value.trim();
    if let Some(id) = value.strip_prefix("id:") {
        if is_digits(id) {
            return LocationRef::Id(id.to_owned());
        }
    }
    if value.len() == 5 && is_digits(value) {
        return LocationRef::Postal(value.to_owned());
    }
    LocationRef::Name(value.to_owned())
}

/// One accepted location reference form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocationRef {
    /// Explicit location id.
    Id(String),
    /// Five-digit postal code.
    Postal(String),
    /// City or district name to look up.
    Name(String),
}

/// Resolves a search query: keywords, or a search link whose `keywords` parameter wins.
///
/// # Errors
///
/// Returns a bad-request error for a blank query.
pub fn query(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if let Ok(url) = Url::parse(value) {
        for (key, item) in url.query_pairs() {
            if key == "keywords" && !item.trim().is_empty() {
                return Ok(item.into_owned());
            }
        }
    }
    if value.is_empty() {
        return Err(AppError::BadRequest("query must not be empty".to_owned()));
    }
    Ok(value.to_owned())
}

fn is_digits(value: &str) -> bool {
    !value.is_empty() && value.chars().all(|character| character.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::{category_id, listing, location, query, seller, store, LocationRef};

    #[test]
    fn resolves_listing_ids_and_links() {
        assert_eq!(listing("123").expect("id"), "123");
        assert_eq!(
            listing("https://www.kleinanzeigen.de/s-anzeige/tv/456-175-3433").expect("link"),
            "456"
        );
        assert!(listing("nope").is_err());
    }

    #[test]
    fn resolves_sellers_and_stores() {
        assert_eq!(seller("99").expect("id"), "99");
        assert_eq!(
            seller("https://www.kleinanzeigen.de/s-bestandsliste.html?userId=42").expect("link"),
            "42"
        );
        assert_eq!(
            store("https://www.kleinanzeigen.de/pro/my-shop").expect("link"),
            "my-shop"
        );
        assert_eq!(store("my-shop").expect("slug"), "my-shop");
    }

    #[test]
    fn resolves_categories_and_locations() {
        assert_eq!(category_id("id:175").expect("ok"), Some("175".to_owned()));
        assert_eq!(
            category_id("https://www.kleinanzeigen.de/s-tv/c175").expect("ok"),
            Some("175".to_owned())
        );
        assert_eq!(category_id("TV").expect("name"), None);
        assert_eq!(location("id:3433"), LocationRef::Id("3433".to_owned()));
        assert_eq!(location("13595"), LocationRef::Postal("13595".to_owned()));
        assert_eq!(location("Berlin"), LocationRef::Name("Berlin".to_owned()));
    }

    #[test]
    fn resolves_queries_from_links() {
        assert_eq!(query("sony tv").expect("plain"), "sony tv");
        assert_eq!(
            query("https://www.kleinanzeigen.de/s-suchanfrage.html?keywords=sony+tv")
                .expect("link"),
            "sony tv"
        );
        assert!(query("   ").is_err());
    }
}
