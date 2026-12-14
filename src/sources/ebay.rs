//! eBay search through the official Browse API when app credentials exist, otherwise through
//! the German search HTML page.
//!
//! Browse API credentials (`EBAY_CLIENT_ID`, `EBAY_CLIENT_SECRET`) are exchanged for an
//! application token (client-credentials grant) and searched with
//! `buy/browse/v1/item_summary/search`. Without credentials the connector reads
//! `www.ebay.de/sch/i.html` cards (`li.s-card`), which the shared Chrome fingerprint usually
//! passes; a 403 surfaces as a block error from the ladder.

use scraper::{Html, Selector};
use serde_json::Value;

use crate::config::SourceConfig;
use crate::error::AppError;
use crate::scrape::ScrapeClient;

use super::{encode, parse_cents, SourceListing};

const TOKEN_URL: &str = "https://api.ebay.com/identity/v1/oauth2/token";
const BROWSE_URL: &str = "https://api.ebay.com/buy/browse/v1/item_summary/search";
const PAGE_SIZE: u32 = 50;

/// Parses an eBay search HTML page (`li.s-card` cards).
#[must_use]
pub fn parse_search_html(html: &str) -> Vec<SourceListing> {
    let document = Html::parse_document(html);
    let Ok(card_selector) = Selector::parse("li.s-card[data-listingid]") else {
        return Vec::new();
    };
    let title_selector = Selector::parse(".s-card__title").expect("selector");
    let price_selector = Selector::parse(".s-card__price").expect("selector");
    let image_selector = Selector::parse(".s-card__image").expect("selector");
    let subtitle_selector = Selector::parse(".s-card__subtitle").expect("selector");
    let mut out = Vec::new();
    for card in document.select(&card_selector) {
        let Some(id) = card.value().attr("data-listingid").map(str::trim) else {
            continue;
        };
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let title = text_of(&card, &title_selector);
        if title.is_empty() || title == "Shop on eBay" {
            continue;
        }
        let price_text = text_of(&card, &price_selector);
        let Some(price_cents) = parse_cents(&price_text) else {
            continue;
        };
        let image = card
            .select(&image_selector)
            .next()
            .and_then(|element| element.value().attr("src"))
            .filter(|src| src.starts_with("http"))
            .map(str::to_owned);
        let condition = non_empty(text_of(&card, &subtitle_selector));
        out.push(SourceListing {
            source: "ebay".to_owned(),
            external_id: id.to_owned(),
            title,
            url: format!("https://www.ebay.de/itm/{id}"),
            price_cents: Some(price_cents),
            description: None,
            category_name: None,
            seller_name: None,
            seller_kind: None,
            location: None,
            condition,
            images: image.into_iter().collect(),
            attributes: vec![("ebay_item_id".to_owned(), id.to_owned())],
            posted_at: None,
        });
    }
    out
}

fn text_of(element: &scraper::ElementRef<'_>, selector: &Selector) -> String {
    element
        .select(selector)
        .next()
        .map(|found| {
            found
                .text()
                .collect::<Vec<_>>()
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

fn non_empty(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}

/// Parses a Browse API search response.
#[must_use]
pub fn parse_browse(json: &Value) -> Vec<SourceListing> {
    let mut out = Vec::new();
    let Some(items) = json.get("itemSummaries").and_then(Value::as_array) else {
        return out;
    };
    for item in items {
        let legacy = item
            .get("legacyItemId")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let raw_id = legacy.clone().or_else(|| {
            item.get("itemId")
                .and_then(Value::as_str)
                .map(|id| id.replace('|', "-"))
        });
        let Some(external_id) = raw_id else {
            continue;
        };
        let title = item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        let url = item
            .get("itemWebUrl")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| format!("https://www.ebay.de/itm/{external_id}"));
        let price_text = item
            .get("price")
            .and_then(|price| price.get("value"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let price_cents = parse_cents(price_text);
        if title.is_empty() || price_cents.is_none() {
            continue;
        }
        let condition = item
            .get("condition")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let image = item
            .get("image")
            .and_then(|image| image.get("imageUrl"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .into_iter()
            .collect();
        let location = item.get("itemLocation").and_then(|location| {
            let city = location.get("city").and_then(Value::as_str);
            let postal = location.get("postalCode").and_then(Value::as_str);
            match (postal, city) {
                (Some(postal), Some(city)) => Some(format!("{postal} {city}")),
                (None, Some(city)) => Some(city.to_owned()),
                (Some(postal), None) => Some(postal.to_owned()),
                (None, None) => location
                    .get("country")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            }
        });
        let seller_name = item
            .get("seller")
            .and_then(|seller| seller.get("username"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let category_name = item
            .get("categoryPath")
            .and_then(Value::as_str)
            .and_then(|path| path.rsplit('|').next())
            .map(str::to_owned);
        let description = item
            .get("shortDescription")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let mut attributes = vec![("ebay_item_id".to_owned(), external_id.clone())];
        if let Some(buying) = item.get("buyingOptions").and_then(Value::as_array) {
            let joined = buying
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(",");
            if !joined.is_empty() {
                attributes.push(("kaufoptionen".to_owned(), joined));
            }
        }
        out.push(SourceListing {
            source: "ebay".to_owned(),
            external_id,
            title,
            url,
            price_cents,
            description,
            category_name,
            seller_name,
            seller_kind: None,
            location,
            condition,
            images: image,
            attributes,
            posted_at: item
                .get("itemCreationDate")
                .and_then(Value::as_str)
                .map(str::to_owned),
        });
    }
    out
}

/// Searches eBay, using the Browse API when credentials are configured.
///
/// # Errors
///
/// Returns an upstream error when the token, API or HTML request fails.
pub async fn search(
    client: &ScrapeClient,
    config: &SourceConfig,
    query: &str,
    max_pages: u32,
) -> Result<Vec<SourceListing>, AppError> {
    match (config.ebay_client_id(), config.ebay_client_secret()) {
        (Some(id), Some(secret)) => api_search(client, config, id, secret, query, max_pages).await,
        _ => html_search(client, query, max_pages).await,
    }
}

async fn html_search(
    client: &ScrapeClient,
    query: &str,
    max_pages: u32,
) -> Result<Vec<SourceListing>, AppError> {
    let headers: &[(&str, &str)] = &[
        (
            "accept",
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        ),
        ("accept-language", "de-DE,de;q=0.9,en;q=0.8"),
    ];
    let mut out = Vec::new();
    let encoded = encode(query);
    for page in 1..=max_pages.max(1) {
        let url = format!("https://www.ebay.de/sch/i.html?_nkw={encoded}&_ipg=60&_pgn={page}");
        let html = client.get_with_headers(&url, headers).await?;
        let rows = parse_search_html(&html);
        let count = rows.len();
        out.extend(rows);
        if count < 30 {
            break;
        }
    }
    Ok(out)
}

async fn api_search(
    client: &ScrapeClient,
    config: &SourceConfig,
    id: &str,
    secret: &str,
    query: &str,
    max_pages: u32,
) -> Result<Vec<SourceListing>, AppError> {
    let basic = base64_encode(format!("{id}:{secret}").as_bytes());
    let authorization = format!("Basic {basic}");
    let token_headers = [
        ("content-type", "application/x-www-form-urlencoded"),
        ("authorization", authorization.as_str()),
    ];
    let token = client
        .post_form(
            TOKEN_URL,
            &token_headers,
            &[
                ("grant_type", "client_credentials"),
                ("scope", "https://api.ebay.com/oauth/api_scope"),
            ],
        )
        .await?;
    let access = token
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Parse("eBay token response has no access_token".to_owned()))?
        .to_owned();
    let bearer = format!("Bearer {access}");
    let marketplace = config.ebay_marketplace();
    let headers = [
        ("authorization", bearer.as_str()),
        ("x-ebay-c-marketplace-id", marketplace),
        ("accept", "application/json"),
        ("accept-language", "de-DE,de;q=0.9"),
    ];
    let encoded = encode(query);
    let mut out = Vec::new();
    for page in 0..max_pages.max(1) {
        let offset = page * PAGE_SIZE;
        let url =
            format!("{BROWSE_URL}?q={encoded}&limit={PAGE_SIZE}&offset={offset}&sort=newlyListed");
        let body = client.get_with_headers(&url, &headers).await?;
        let json: Value = serde_json::from_str(&body).map_err(|error| {
            AppError::Parse(format!("eBay Browse API returned bad JSON: {error}"))
        })?;
        let rows = parse_browse(&json);
        let count = rows.len();
        out.extend(rows);
        if count < PAGE_SIZE as usize {
            break;
        }
    }
    Ok(out)
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        out.push(TABLE[usize::from(b0 >> 2)] as char);
        out.push(TABLE[usize::from((b0 & 0b11) << 4 | (b1 >> 4))] as char);
        if chunk.len() > 1 {
            out.push(TABLE[usize::from((b1 & 0b1111) << 2 | (b2 >> 6))] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[usize::from(b2 & 0b111_111)] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{base64_encode, parse_browse, parse_search_html};
    use serde_json::json;

    const FIXTURE: &str = include_str!("../../tests/fixtures/sources/ebay_search.html");

    #[test]
    fn parses_live_search_cards() {
        let rows = parse_search_html(FIXTURE);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].source, "ebay");
        assert_eq!(rows[0].external_id, "800794300832");
        assert!(rows[0].title.contains("Sony WH-1000XM4"));
        assert_eq!(rows[0].price_cents, Some(19_900));
        assert_eq!(rows[0].url, "https://www.ebay.de/itm/800794300832");
        assert_eq!(rows[1].price_cents, Some(9_500));
        assert_eq!(rows[2].price_cents, Some(14_475));
        assert!(rows[0].images[0].starts_with("http"));
    }

    #[test]
    fn parses_browse_api_summaries() {
        let json = json!({
            "itemSummaries": [{
                "itemId": "v1|1234567890|0",
                "legacyItemId": "1234567890",
                "title": "Sony WH-1000XM4",
                "itemWebUrl": "https://www.ebay.de/itm/1234567890",
                "price": {"value": "149.99", "currency": "EUR"},
                "condition": "Gebraucht",
                "image": {"imageUrl": "https://i.ebayimg.com/1.jpg"},
                "itemLocation": {"city": "Berlin", "postalCode": "10115", "country": "DE"},
                "seller": {"username": "laut_speaker"},
                "categoryPath": "Consumer Electronics|Kopfhörer",
                "buyingOptions": ["FIXED_PRICE", "BEST_OFFER"]
            }]
        });
        let rows = parse_browse(&json);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].external_id, "1234567890");
        assert_eq!(rows[0].price_cents, Some(14_999));
        assert_eq!(rows[0].location.as_deref(), Some("10115 Berlin"));
        assert_eq!(rows[0].seller_name.as_deref(), Some("laut_speaker"));
        assert_eq!(rows[0].category_name.as_deref(), Some("Kopfhörer"));
        assert_eq!(rows[0].condition.as_deref(), Some("Gebraucht"));
        assert_eq!(rows[0].attributes[1].1, "FIXED_PRICE,BEST_OFFER");
    }

    #[test]
    fn encodes_basic_auth() {
        assert_eq!(base64_encode(b"abc"), "YWJj");
        assert_eq!(base64_encode(b"ab"), "YWI=");
        assert_eq!(base64_encode(b"a"), "YQ==");
    }
}
