//! Any Shopify-backed store through its public `/products.json` catalog endpoint.
//!
//! Shopify exposes every active product as paginated JSON (`limit=250`, `page=N`) without auth.
//! The connector walks up to the configured page cap, maps each product to the shared listing
//! shape and picks the cheapest available variant price. Storefronts protected by a password or
//! bot wall answer 4xx, which surfaces as an error instead of an empty catalog.

use serde_json::Value;

use crate::error::AppError;
use crate::scrape::ScrapeClient;

use super::{html_to_text, parse_cents, SourceListing};

const PAGE_SIZE: u32 = 250;

/// Parses a `/products.json` page into source listings.
#[must_use]
pub fn parse_products(json: &Value, domain: &str, store_name: &str) -> Vec<SourceListing> {
    let label = if store_name.trim().is_empty() {
        domain
    } else {
        store_name.trim()
    };
    let mut out = Vec::new();
    let Some(products) = json.get("products").and_then(Value::as_array) else {
        return out;
    };
    for product in products {
        let Some(id) = product.get("id").and_then(|value| {
            value
                .as_i64()
                .map(|n| n.to_string())
                .or_else(|| value.as_str().map(str::to_owned))
        }) else {
            continue;
        };
        let title = product
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        if title.is_empty() {
            continue;
        }
        let Some(price_cents) = variant_price(product) else {
            continue;
        };
        let handle = product
            .get("handle")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let url = if handle.is_empty() {
            format!("https://{domain}/products/{id}")
        } else {
            format!("https://{domain}/products/{handle}")
        };
        let description = product
            .get("body_html")
            .and_then(Value::as_str)
            .and_then(html_to_text);
        let vendor = product
            .get("vendor")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let product_type = product
            .get("product_type")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let images: Vec<String> = product
            .get("images")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| row.get("src").and_then(Value::as_str))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let mut attributes = vec![("shopify_product_id".to_owned(), id.clone())];
        if let Some(vendor) = vendor {
            attributes.push(("marke".to_owned(), vendor.to_owned()));
        }
        if let Some(kind) = product_type {
            attributes.push(("produkttyp".to_owned(), kind.to_owned()));
        }
        let variant_labels: Vec<String> = product
            .get("variants")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| row.get("title").and_then(Value::as_str))
                    .filter(|title| !title.is_empty() && *title != "Default Title")
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        if !variant_labels.is_empty() {
            attributes.push(("varianten".to_owned(), variant_labels.join(", ")));
        }
        let available = product
            .get("variants")
            .and_then(Value::as_array)
            .is_some_and(|rows| {
                rows.iter()
                    .any(|row| row.get("available").and_then(Value::as_bool) == Some(true))
            });
        attributes.push((
            "verfügbar".to_owned(),
            if available { "ja" } else { "nein" }.to_owned(),
        ));
        out.push(SourceListing {
            source: "shopify".to_owned(),
            external_id: format!("{domain}:{id}"),
            title,
            url,
            price_cents: Some(price_cents),
            description,
            category_name: product_type.map(str::to_owned),
            seller_name: Some(vendor.unwrap_or(label).to_owned()),
            seller_kind: Some("commercial".to_owned()),
            location: Some(label.to_owned()),
            condition: None,
            images,
            attributes,
            posted_at: product
                .get("published_at")
                .and_then(Value::as_str)
                .map(str::to_owned),
        });
    }
    out
}

fn variant_price(product: &Value) -> Option<i64> {
    let variants = product.get("variants").and_then(Value::as_array)?;
    let cheapest = |only_available: bool| -> Option<i64> {
        variants
            .iter()
            .filter(|variant| {
                !only_available
                    || variant
                        .get("available")
                        .and_then(Value::as_bool)
                        .unwrap_or(true)
            })
            .filter_map(|variant| {
                variant
                    .get("price")
                    .and_then(Value::as_str)
                    .or_else(|| variant.get("price").and_then(Value::as_f64).map(|_| ""))
                    .and_then(|raw| {
                        if raw.is_empty() {
                            variant
                                .get("price")
                                .and_then(Value::as_f64)
                                .map(|value| (value * 100.0).round() as i64)
                        } else {
                            parse_cents(raw)
                        }
                    })
            })
            .min()
    };
    cheapest(true).or_else(|| cheapest(false))
}

/// Fetches a store's catalog over up to `max_pages` pages (250 products each).
///
/// # Errors
///
/// Returns an upstream error when the catalog cannot be fetched or is not Shopify JSON.
pub async fn fetch_products(
    client: &ScrapeClient,
    domain: &str,
    store_name: &str,
    max_pages: u32,
) -> Result<Vec<SourceListing>, AppError> {
    let headers: &[(&str, &str)] = &[
        ("accept", "application/json"),
        ("accept-language", "de-DE,de;q=0.9,en;q=0.8"),
    ];
    let mut out = Vec::new();
    for page in 1..=max_pages.max(1) {
        let url = format!("https://{domain}/products.json?limit={PAGE_SIZE}&page={page}");
        let body = client.get_with_headers(&url, headers).await?;
        let json: Value = serde_json::from_str(&body).map_err(|error| {
            AppError::Parse(format!(
                "{domain} did not return Shopify products.json: {error}"
            ))
        })?;
        let Some(products) = json.get("products").and_then(Value::as_array) else {
            return Err(AppError::Parse(format!(
                "{domain}/products.json has no products array"
            )));
        };
        let count = products.len();
        out.extend(parse_products(&json, domain, store_name));
        if count < PAGE_SIZE as usize {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::parse_products;

    const FIXTURE: &str = include_str!("../../tests/fixtures/sources/shopify_products.json");

    #[test]
    fn parses_shopify_catalog() {
        let json: serde_json::Value = serde_json::from_str(FIXTURE).expect("json");
        let rows = parse_products(&json, "www.ugmonk.com", "Ugmonk");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].source, "shopify");
        assert_eq!(rows[0].external_id, "www.ugmonk.com:15415588323478");
        assert!(rows[0]
            .title
            .starts_with("Special Release: 2027 Maven Calendar"));
        assert_eq!(rows[0].price_cents, Some(4_400));
        assert_eq!(
            rows[0].url,
            "https://www.ugmonk.com/products/2027-maven-calendar-prints"
        );
        assert_eq!(rows[0].seller_name.as_deref(), Some("Ugmonk"));
        assert_eq!(rows[0].location.as_deref(), Some("Ugmonk"));
        assert_eq!(rows[0].images.len(), 2);
        assert!(rows[0]
            .description
            .as_deref()
            .is_some_and(|text| !text.contains('<')));
        assert_eq!(rows[1].price_cents, Some(27_900));
        assert_eq!(rows[1].category_name.as_deref(), Some("Analog"));
        assert!(rows[1]
            .attributes
            .iter()
            .any(|(key, value)| key == "verfügbar" && value == "ja"));
        assert_eq!(
            rows[0]
                .attributes
                .iter()
                .find(|(key, _)| key == "verfügbar")
                .map(|(_, v)| v.as_str()),
            Some("nein")
        );
    }
}
