//! Any Shopify-backed store through its public `/products.json` catalog endpoint.
//!
//! Shopify exposes every active product as paginated JSON (`limit=250`, `page=N`) without auth.
//! The storefront endpoint silently clamps `limit` to 250, has no total count or `Link` header and
//! only stops when a page returns `{"products":[]}`. Page offsets beyond 25,000 products
//! (`page * limit > 25000`) answer HTTP 400 `{"errors":"Page * Limit exceeds the 25000 limit."}`,
//! which is treated as the end of the catalog. Protected or non-Shopify hosts often answer with
//! HTML or a 403/429, which surfaces as a clear parse/blocked error instead of an empty catalog.

use std::collections::HashSet;

use serde_json::Value;

use crate::error::AppError;
use crate::scrape::ScrapeClient;

use super::{browser_headers, html_to_text, parse_cents, SourceListing};

const PAGE_SIZE: u32 = 250;
const MAX_OFFSET: u32 = 25_000;

fn page_url(domain: &str, page: u32) -> String {
    format!("https://{domain}/products.json?limit={PAGE_SIZE}&page={page}")
}

fn exceeds_offset_cap(page: u32) -> bool {
    u64::from(page) * u64::from(PAGE_SIZE) > u64::from(MAX_OFFSET)
}

fn should_fetch_page(page: u32, max_pages: u32) -> bool {
    page <= max_pages.max(1) && !exceeds_offset_cap(page)
}

fn is_offset_cap_message(message: &str) -> bool {
    message.to_ascii_lowercase().contains("25000")
}

fn is_offset_cap_error(error: &AppError) -> bool {
    is_offset_cap_message(&error.to_string())
}

fn decode_page(body: &str, domain: &str) -> Result<Option<Value>, AppError> {
    let trimmed = body.trim().trim_start_matches('\u{feff}');
    if trimmed.starts_with('<') {
        return Err(AppError::Parse(format!(
            "{domain}/products.json returned HTML instead of JSON (storefront might be blocked, password-protected or not Shopify)"
        )));
    }
    let json: Value = match serde_json::from_str(trimmed) {
        Ok(value) => value,
        Err(error) => {
            if is_offset_cap_message(trimmed) {
                return Ok(None);
            }
            return Err(AppError::Parse(format!(
                "{domain} did not return Shopify products.json: {error}"
            )));
        }
    };
    if let Some(errors) = json.get("errors") {
        let message = errors
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| errors.to_string());
        if is_offset_cap_message(&message) {
            return Ok(None);
        }
        return Err(AppError::Parse(format!(
            "{domain}/products.json returned an error: {message}"
        )));
    }
    let Some(products) = json.get("products").and_then(Value::as_array) else {
        return Err(AppError::Parse(format!(
            "{domain}/products.json has no products array"
        )));
    };
    if products.is_empty() {
        return Ok(None);
    }
    Ok(Some(json))
}

fn extend_unique(
    out: &mut Vec<SourceListing>,
    seen: &mut HashSet<String>,
    page: Vec<SourceListing>,
) {
    for listing in page {
        if seen.insert(listing.external_id.clone()) {
            out.push(listing);
        }
    }
}

fn request_headers() -> Vec<(&'static str, &'static str)> {
    let mut headers: Vec<(&'static str, &'static str)> = browser_headers()
        .iter()
        .copied()
        .filter(|(name, _)| !name.eq_ignore_ascii_case("accept"))
        .collect();
    headers.push(("accept", "application/json"));
    headers
}

fn product_id(product: &Value) -> Option<String> {
    product.get("id").and_then(|value| {
        value
            .as_i64()
            .map(|number| number.to_string())
            .or_else(|| value.as_u64().map(|number| number.to_string()))
            .or_else(|| {
                value
                    .as_str()
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned)
            })
    })
}

fn text(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn price_cents(value: Option<&Value>) -> Option<i64> {
    match value? {
        Value::String(raw) => parse_cents(raw),
        Value::Number(number) => number
            .as_f64()
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|value| (value * 100.0).round() as i64),
        _ => None,
    }
}

fn variant_price(variant: &Value) -> Option<i64> {
    price_cents(variant.get("price"))
}

fn variant_available(variant: &Value) -> bool {
    variant
        .get("available")
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

fn select_variant(product: &Value) -> Option<&Value> {
    let variants = product.get("variants").and_then(Value::as_array)?;
    let cheapest = |only_available: bool| -> Option<&Value> {
        variants
            .iter()
            .filter(|variant| !only_available || variant_available(variant))
            .filter_map(|variant| variant_price(variant).map(|price| (variant, price)))
            .min_by_key(|(_, price)| *price)
            .map(|(variant, _)| variant)
    };
    cheapest(true).or_else(|| cheapest(false))
}

fn variant_labels(product: &Value) -> Vec<String> {
    let mut labels: Vec<String> = Vec::new();
    let Some(variants) = product.get("variants").and_then(Value::as_array) else {
        return labels;
    };
    for variant in variants {
        let title = text(variant.get("title"));
        let label = match title {
            Some(title) if title != "Default Title" => Some(title.to_owned()),
            _ => {
                let parts: Vec<&str> = ["option1", "option2", "option3"]
                    .iter()
                    .filter_map(|key| text(variant.get(*key)))
                    .filter(|value| *value != "Default Title")
                    .collect();
                if parts.is_empty() {
                    None
                } else {
                    Some(parts.join(" / "))
                }
            }
        };
        if let Some(label) = label {
            if !labels.contains(&label) {
                labels.push(label);
            }
        }
    }
    labels
}

fn option_labels(product: &Value) -> Vec<String> {
    let mut labels = Vec::new();
    let Some(options) = product.get("options").and_then(Value::as_array) else {
        return labels;
    };
    for option in options {
        let Some(name) = text(option.get("name")) else {
            continue;
        };
        let values: Vec<&str> = option
            .get("values")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|value| text(Some(value)))
                    .filter(|value| *value != "Default Title")
                    .collect()
            })
            .unwrap_or_default();
        if !values.is_empty() {
            labels.push(format!("{name}: {}", values.join(", ")));
        }
    }
    labels
}

fn tags(product: &Value) -> Option<String> {
    match product.get("tags") {
        Some(Value::Array(rows)) => {
            let tags: Vec<&str> = rows.iter().filter_map(|value| text(Some(value))).collect();
            if tags.is_empty() {
                None
            } else {
                Some(tags.join(", "))
            }
        }
        Some(Value::String(raw)) => {
            let tags: Vec<&str> = raw
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .collect();
            if tags.is_empty() {
                None
            } else {
                Some(tags.join(", "))
            }
        }
        _ => None,
    }
}

fn variant_field(product: &Value, selected: Option<&Value>, key: &str) -> Option<String> {
    if let Some(value) = selected.and_then(|variant| text(variant.get(key))) {
        return Some(value.to_owned());
    }
    product
        .get("variants")
        .and_then(Value::as_array)
        .and_then(|variants| {
            variants
                .iter()
                .find_map(|variant| text(variant.get(key)).map(str::to_owned))
        })
}

fn image_urls(product: &Value) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    if let Some(images) = product.get("images").and_then(Value::as_array) {
        for image in images {
            let source = image
                .as_str()
                .or_else(|| image.get("src").and_then(Value::as_str))
                .map(str::trim)
                .filter(|value| !value.is_empty());
            if let Some(source) = source {
                if !urls.iter().any(|url| url == source) {
                    urls.push(source.to_owned());
                }
            }
        }
    }
    if urls.is_empty() {
        if let Some(featured) = product
            .get("variants")
            .and_then(Value::as_array)
            .and_then(|variants| {
                variants.iter().find_map(|variant| {
                    variant
                        .get("featured_image")
                        .and_then(|image| image.get("src"))
                })
            })
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            urls.push(featured.to_owned());
        }
    }
    urls
}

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
        let Some(id) = product_id(product) else {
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
        let Some(selected) = select_variant(product) else {
            continue;
        };
        let Some(price) = variant_price(selected) else {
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
        let vendor = text(product.get("vendor"));
        let product_type = text(product.get("product_type"));
        let images = image_urls(product);
        let mut attributes = vec![("shopify_product_id".to_owned(), id.clone())];
        if let Some(vendor) = vendor {
            attributes.push(("marke".to_owned(), vendor.to_owned()));
        }
        if let Some(kind) = product_type {
            attributes.push(("produkttyp".to_owned(), kind.to_owned()));
        }
        let variant_labels = variant_labels(product);
        if !variant_labels.is_empty() {
            attributes.push(("varianten".to_owned(), variant_labels.join(", ")));
        }
        let option_labels = option_labels(product);
        if !option_labels.is_empty() {
            attributes.push(("optionen".to_owned(), option_labels.join(" | ")));
        }
        let available = product
            .get("variants")
            .and_then(Value::as_array)
            .is_some_and(|rows| rows.iter().any(variant_available));
        attributes.push((
            "verfügbar".to_owned(),
            if available { "ja" } else { "nein" }.to_owned(),
        ));
        let compare_at = selected
            .get("compare_at_price")
            .and_then(|value| price_cents(Some(value)).map(|cents| (value, cents)))
            .filter(|(_, cents)| *cents > 0)
            .and_then(|(value, _)| match value {
                Value::String(raw) => Some(raw.trim().to_owned()).filter(|raw| !raw.is_empty()),
                Value::Number(number) => Some(number.to_string()),
                _ => None,
            });
        if let Some(compare_at) = compare_at {
            attributes.push(("streichpreis".to_owned(), compare_at));
        }
        if let Some(tags) = tags(product) {
            attributes.push(("tags".to_owned(), tags));
        }
        if let Some(sku) = variant_field(product, Some(selected), "sku") {
            attributes.push(("sku".to_owned(), sku));
        }
        if let Some(barcode) = variant_field(product, Some(selected), "barcode") {
            attributes.push(("barcode".to_owned(), barcode));
        }
        out.push(SourceListing {
            source: "shopify".to_owned(),
            external_id: format!("{domain}:{id}"),
            title,
            url,
            price_cents: Some(price),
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

/// Fetches a store's catalog over up to `max_pages` pages (250 products each).
///
/// Stops on an empty `products` array, before the 25,000 product offset cap and when a page
/// answers the offset-cap error. Duplicate product ids across pages are dropped.
///
/// # Errors
///
/// Returns `Blocked`/`BadRequest` when the storefront rejects requests and `Parse` when it answers
/// HTML or JSON without a Shopify `products` array.
pub async fn fetch_products(
    client: &ScrapeClient,
    domain: &str,
    store_name: &str,
    max_pages: u32,
) -> Result<Vec<SourceListing>, AppError> {
    let headers = request_headers();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut page = 1;
    while should_fetch_page(page, max_pages) {
        let url = page_url(domain, page);
        let body = match client.get_with_headers(&url, &headers).await {
            Ok(body) => body,
            Err(error) if is_offset_cap_error(&error) => break,
            Err(error) => return Err(error),
        };
        let Some(json) = decode_page(&body, domain)? else {
            break;
        };
        let listings = parse_products(&json, domain, store_name);
        extend_unique(&mut out, &mut seen, listings);
        page += 1;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        decode_page, exceeds_offset_cap, extend_unique, page_url, parse_products, price_cents,
        request_headers, should_fetch_page,
    };
    use crate::error::AppError;

    const FIXTURE: &str = include_str!("../../tests/fixtures/sources/shopify_products.json");
    const RICH: &str = include_str!("../../tests/fixtures/sources/shopify_rich.json");
    const EMPTY: &str = include_str!("../../tests/fixtures/sources/shopify_empty.json");
    const CAP_ERROR: &str = include_str!("../../tests/fixtures/sources/shopify_cap_error.json");
    const HTML_RESPONSE: &str =
        include_str!("../../tests/fixtures/sources/shopify_html_response.json");
    const NON_SHOPIFY: &str = include_str!("../../tests/fixtures/sources/shopify_non_shopify.json");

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
        assert!(rows[0]
            .attributes
            .iter()
            .any(|(key, _)| key == "shopify_product_id"));
    }

    #[test]
    fn parses_rich_product_fields() {
        let json: serde_json::Value = serde_json::from_str(RICH).expect("json");
        let rows = parse_products(&json, "shop.example", "Example Shop");
        assert_eq!(rows.len(), 2);

        let first = &rows[0];
        assert_eq!(first.external_id, "shop.example:9001");
        assert_eq!(first.price_cents, Some(1_900));
        assert_eq!(first.url, "https://shop.example/products/shirt-classic");
        assert_eq!(first.seller_name.as_deref(), Some("Acme Apparel"));
        assert_eq!(first.category_name.as_deref(), Some("Clothing"));
        assert_eq!(first.posted_at.as_deref(), Some("2026-01-02T03:04:05Z"));
        assert_eq!(
            first.images,
            vec!["https://cdn.example/a.jpg", "https://cdn.example/b.jpg"]
        );
        assert!(first
            .description
            .as_deref()
            .is_some_and(|text| text.contains("Soft cotton") && !text.contains('<')));
        let attr = |key: &str| {
            first
                .attributes
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.as_str())
        };
        assert_eq!(attr("verfügbar"), Some("ja"));
        assert_eq!(attr("streichpreis"), Some("25.00"));
        assert_eq!(attr("tags"), Some("sale, cotton"));
        assert_eq!(attr("sku"), Some("SHIRT-BLUE-M"));
        assert_eq!(attr("barcode"), Some("4001234567890"));
        assert_eq!(attr("varianten"), Some("Blue / M, Red / L, Green / S"));
        assert_eq!(
            attr("optionen"),
            Some("Color: Blue, Red, Green | Size: M, L, S")
        );
        assert_eq!(attr("marke"), Some("Acme Apparel"));
        assert_eq!(attr("produkttyp"), Some("Clothing"));

        let second = &rows[1];
        assert_eq!(second.price_cents, Some(4_200));
        assert_eq!(second.seller_name.as_deref(), Some("Example Shop"));
        assert!(second
            .attributes
            .iter()
            .any(|(key, value)| key == "verfügbar" && value == "nein"));
        assert!(second
            .attributes
            .iter()
            .all(|(key, _)| key != "streichpreis"));
    }

    #[test]
    fn builds_page_urls_and_stops_at_cap_and_max_pages() {
        assert_eq!(
            page_url("shop.example", 3),
            "https://shop.example/products.json?limit=250&page=3"
        );
        assert!(!exceeds_offset_cap(1));
        assert!(!exceeds_offset_cap(100));
        assert!(exceeds_offset_cap(101));
        assert!(should_fetch_page(100, 200));
        assert!(!should_fetch_page(101, 200));
        assert!(should_fetch_page(1, 0));
        assert!(should_fetch_page(2, 2));
        assert!(!should_fetch_page(3, 2));
    }

    #[test]
    fn decodes_empty_cap_errors_and_rejects_bad_pages() {
        assert!(decode_page(EMPTY, "shop.example").expect("empty").is_none());
        assert!(decode_page(CAP_ERROR, "shop.example")
            .expect("cap")
            .is_none());
        assert!(decode_page(
            r#"{"errors":"Page * Limit exceeds the 25000 limit."}"#,
            "shop.example"
        )
        .expect("cap inline")
        .is_none());
        assert!(decode_page(r#"{"products":[]}"#, "shop.example")
            .expect("empty inline")
            .is_none());

        let html_error = decode_page(HTML_RESPONSE, "shop.example").expect_err("html");
        assert!(matches!(html_error, AppError::Parse(ref message) if message.contains("HTML")));

        let bad_json = decode_page("{not json", "shop.example").expect_err("bad json");
        assert!(matches!(bad_json, AppError::Parse(_)));

        let non_shopify = decode_page(NON_SHOPIFY, "shop.example").expect_err("non shopify");
        assert!(
            matches!(non_shopify, AppError::Parse(ref message) if message.contains("products array"))
        );

        let ok = decode_page(FIXTURE, "shop.example").expect("catalog");
        assert!(ok.is_some());
    }

    #[test]
    fn dedupes_products_across_pages() {
        let page_one: serde_json::Value = json!({
            "products": [{
                "id": 1,
                "title": "First",
                "handle": "first",
                "variants": [{"price": "10.00", "available": true}]
            }]
        });
        let page_two: serde_json::Value = json!({
            "products": [
                {
                    "id": 1,
                    "title": "First duplicate",
                    "handle": "first",
                    "variants": [{"price": "11.00", "available": true}]
                },
                {
                    "id": 2,
                    "title": "Second",
                    "handle": "second",
                    "variants": [{"price": "20.00", "available": true}]
                }
            ]
        });
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        extend_unique(
            &mut out,
            &mut seen,
            parse_products(&page_one, "shop.example", "Shop"),
        );
        extend_unique(
            &mut out,
            &mut seen,
            parse_products(&page_two, "shop.example", "Shop"),
        );
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].title, "First");
        assert_eq!(out[1].title, "Second");
    }

    #[test]
    fn parses_prices_from_strings_and_numbers() {
        assert_eq!(price_cents(Some(&json!("44.00"))), Some(4_400));
        assert_eq!(price_cents(Some(&json!("279.00"))), Some(27_900));
        assert_eq!(price_cents(Some(&json!(19.99))), Some(1_999));
        assert_eq!(price_cents(Some(&json!(42))), Some(4_200));
        assert_eq!(price_cents(Some(&json!("kostenlos"))), None);
        assert_eq!(price_cents(None), None);
    }

    #[test]
    fn request_headers_use_browser_headers_and_json_accept() {
        let headers = request_headers();
        assert!(headers
            .iter()
            .any(|(name, value)| *name == "accept" && *value == "application/json"));
        assert!(headers.iter().any(|(name, _)| *name == "accept-language"));
        assert!(headers.iter().any(|(name, _)| *name == "sec-fetch-mode"));
        assert_eq!(
            headers.iter().filter(|(name, _)| *name == "accept").count(),
            1
        );
    }
}
