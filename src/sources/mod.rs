//! Additional marketplaces and shop connectors beyond Kleinanzeigen.
//!
//! Every connector yields [`SourceListing`] rows that become the same `listings` rows and feed the
//! same AI/product/price pipeline. A listing id is prefixed with its source (`amazon:ASIN`,
//! `ebay:ITEM`, `shopify:<domain>:<product>`), so ids never collide with Kleinanzeigen ads and a
//! product can compare offers across stores.

pub mod amazon;
pub mod ebay;
pub mod shopify;

use serde_json::Value;

use crate::error::AppError;
use crate::scrape::{Attribute, ListingDetail, Seller};
use crate::upstream::normalize::plain_text;

/// Searchable marketplace keys accepted by saved searches and `/api/crawl`.
pub const SEARCH_SOURCES: &[&str] = &["kleinanzeigen", "amazon", "ebay"];

/// Human-readable label for a source key.
#[must_use]
pub fn label(source: &str) -> &'static str {
    match source {
        "amazon" => "Amazon",
        "ebay" => "eBay",
        "shopify" => "Shopify",
        "kleinanzeigen" => "Kleinanzeigen",
        _ => "Shop",
    }
}

/// Whether a saved search may target this source.
#[must_use]
pub fn is_search_source(source: &str) -> bool {
    SEARCH_SOURCES.contains(&source)
}

/// One listing scraped from an external marketplace or Shopify store.
#[derive(Debug, Clone, Default)]
pub struct SourceListing {
    /// Source key (`amazon`, `ebay`, `shopify`).
    pub source: String,
    /// Store-local id (ASIN, eBay item id, `<domain>:<product id>`).
    pub external_id: String,
    /// Title.
    pub title: String,
    /// Canonical product page.
    pub url: String,
    /// Price in cents.
    pub price_cents: Option<i64>,
    /// Description text.
    pub description: Option<String>,
    /// Category or product type.
    pub category_name: Option<String>,
    /// Seller / vendor / store name.
    pub seller_name: Option<String>,
    /// Seller kind (`commercial`, `private`).
    pub seller_kind: Option<String>,
    /// Location or store label.
    pub location: Option<String>,
    /// Condition label from the marketplace.
    pub condition: Option<String>,
    /// Image URLs.
    pub images: Vec<String>,
    /// Extra attribute rows.
    pub attributes: Vec<(String, String)>,
    /// Publication time, ISO-8601.
    pub posted_at: Option<String>,
}

impl SourceListing {
    /// Converts the row into the shared listing shape used by the ingest pipeline.
    #[must_use]
    pub fn detail(&self) -> ListingDetail {
        let mut attributes: Vec<Attribute> = self
            .attributes
            .iter()
            .filter(|(_, value)| !value.trim().is_empty())
            .map(|(key, value)| Attribute {
                key: Some(key.clone()),
                name: key.clone(),
                value: value.clone(),
                unit: None,
            })
            .collect();
        if let Some(condition) = self.condition.as_deref().filter(|value| !value.is_empty()) {
            attributes.push(Attribute {
                key: Some("zustand".to_owned()),
                name: "Zustand".to_owned(),
                value: condition.to_owned(),
                unit: None,
            });
        }
        ListingDetail {
            id: format!("{}:{}", self.source, self.external_id),
            title: self.title.clone(),
            url: self.url.clone(),
            description: self.description.clone(),
            price_cents: self.price_cents,
            price_text: None,
            negotiable: false,
            category_id: None,
            category_name: self.category_name.clone(),
            images: self.images.clone(),
            attributes,
            seller: Seller {
                name: self.seller_name.clone(),
                kind: self.seller_kind.clone(),
                url: None,
                member_since: None,
                location: None,
            },
            location: self.location.clone(),
            postal_code: None,
            posted_at: self.posted_at.clone(),
            views: None,
        }
    }
}

/// HTML fragment to plain text, reusing the upstream entity decoder.
#[must_use]
pub fn html_to_text(html: &str) -> Option<String> {
    plain_text(&Value::String(html.to_owned()))
}

/// Parses a German or decimal price string into cents.
///
/// Handles `175,00 €`, `EUR 1.299,00`, `199.00`, `€ 49`, `1.299` and `1,299.99`; returns `None`
/// when no positive number is present.
#[must_use]
pub fn parse_cents(raw: &str) -> Option<i64> {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    let (int_part, frac_part) = if let Some(comma) = cleaned.rfind(',') {
        let after = &cleaned[comma + 1..];
        if after.len() <= 2 && !after.contains('.') {
            (cleaned[..comma].replace('.', ""), after.to_owned())
        } else if cleaned.matches(',').count() == 1 && after.len() == 3 && !cleaned.contains('.') {
            (cleaned.replace(',', ""), String::new())
        } else if let Some(dot) = cleaned.rfind('.') {
            let after_dot = &cleaned[dot + 1..];
            if after_dot.len() <= 2 {
                (cleaned[..dot].replace(',', ""), after_dot.to_owned())
            } else {
                (cleaned.replace([',', '.'], ""), String::new())
            }
        } else {
            (cleaned.replace(',', ""), String::new())
        }
    } else if let Some(dot) = cleaned.rfind('.') {
        let after = &cleaned[dot + 1..];
        if after.len() == 1 || after.len() == 2 {
            (cleaned[..dot].replace(',', ""), after.to_owned())
        } else {
            (cleaned.replace(['.', ','], ""), String::new())
        }
    } else {
        (cleaned.clone(), String::new())
    };
    if int_part.is_empty() {
        return None;
    }
    let euros: i64 = int_part.parse().ok()?;
    let cents: i64 = if frac_part.is_empty() {
        0
    } else if frac_part.len() == 1 {
        frac_part.parse::<i64>().ok()? * 10
    } else {
        frac_part[..2].parse::<i64>().ok()?
    };
    euros.checked_mul(100)?.checked_add(cents)
}

/// Normalizes a user-entered shop host: strips scheme, path and case.
///
/// # Errors
///
/// Returns a bad-request error when the value is not a plausible host name.
pub fn clean_domain(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim().to_ascii_lowercase();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(&trimmed);
    let host = without_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_owned();
    let valid = host.contains('.')
        && !host.contains('@')
        && !host.contains(' ')
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'));
    if !valid {
        return Err(AppError::BadRequest(format!(
            "'{raw}' is not a shop domain"
        )));
    }
    Ok(host)
}

/// Browser-like headers for marketplace HTML and JSON endpoints.
///
/// These are the same document headers the crawler sends and keep smaller shop endpoints from
/// treating the request as a bare API client. The TLS fingerprint itself comes from `ScrapeClient`.
#[must_use]
pub fn browser_headers() -> &'static [(&'static str, &'static str)] {
    &[
        (
            "user-agent",
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/149.0.0.0 Safari/537.36",
        ),
        (
            "accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8",
        ),
        ("accept-language", "de-DE,de;q=0.9,en;q=0.8"),
        ("sec-ch-ua", "\"Chromium\";v=\"149\", \"Not)A;Brand\";v=\"24\""),
        ("sec-ch-ua-mobile", "?0"),
        ("sec-ch-ua-platform", "\"Linux\""),
        ("sec-fetch-dest", "document"),
        ("sec-fetch-mode", "navigate"),
        ("sec-fetch-site", "none"),
        ("upgrade-insecure-requests", "1"),
    ]
}

/// URL-encodes a query value for query strings.
#[must_use]
pub fn encode(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::{clean_domain, parse_cents};

    #[test]
    fn parses_prices_across_formats() {
        assert_eq!(parse_cents("175,00 €"), Some(17_500));
        assert_eq!(parse_cents("199,00\u{a0}€"), Some(19_900));
        assert_eq!(parse_cents("EUR 1.299,00"), Some(129_900));
        assert_eq!(parse_cents("EUR 199,00"), Some(19_900));
        assert_eq!(parse_cents("49.00"), Some(4_900));
        assert_eq!(parse_cents("1.299"), Some(129_900));
        assert_eq!(parse_cents("1,299.99"), Some(129_999));
        assert_eq!(parse_cents("€ 49"), Some(4_900));
        assert_eq!(parse_cents("kostenlos"), None);
        assert_eq!(parse_cents(""), None);
    }

    #[test]
    fn cleans_domains() {
        assert_eq!(
            clean_domain("https://Shop.Example.com/products?x=1").expect("domain"),
            "shop.example.com"
        );
        assert_eq!(clean_domain("example.com").expect("domain"), "example.com");
        assert!(clean_domain("not a host").is_err());
    }
}
