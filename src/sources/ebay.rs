//! eBay search through the official Browse API when app credentials exist, otherwise through
//! the German search HTML page.
//!
//! Browse API credentials (`EBAY_CLIENT_ID`, `EBAY_CLIENT_SECRET`) are exchanged for an
//! application token (client-credentials grant) and searched with
//! `buy/browse/v1/item_summary/search`. The token is cached in memory per credentials and
//! environment with a 60-second expiry safety buffer; a 401 forces one refresh and retry.
//! Without credentials the connector reads `www.ebay.de/sch/i.html` cards, supporting both
//! current `li.s-card` and legacy `li.s-item` markup.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use scraper::{ElementRef, Html, Selector};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::config::SourceConfig;
use crate::error::AppError;
use crate::scrape::ScrapeClient;

use super::{browser_headers, encode, parse_cents, SourceListing};

const PRODUCTION_API_BASE: &str = "https://api.ebay.com";
const SANDBOX_API_BASE: &str = "https://api.sandbox.ebay.com";
const TOKEN_PATH: &str = "/identity/v1/oauth2/token";
const BROWSE_PATH: &str = "/buy/browse/v1/item_summary/search";
const OAUTH_SCOPE: &str = "https://api.ebay.com/oauth/api_scope";
const PAGE_SIZE: u32 = 100;
const MAX_OFFSET: u32 = 10_000;
const TOKEN_SAFETY_BUFFER: Duration = Duration::from_secs(60);
const DEFAULT_TOKEN_LIFETIME_SECS: u64 = 7_200;

/// Maps the configured eBay environment to its REST API root.
fn api_base_for(environment: &str) -> &'static str {
    if environment.trim().eq_ignore_ascii_case("sandbox") {
        SANDBOX_API_BASE
    } else {
        PRODUCTION_API_BASE
    }
}

/// Parses an eBay search HTML page (`li.s-card` and legacy `li.s-item` cards).
#[must_use]
pub fn parse_search_html(html: &str) -> Vec<SourceListing> {
    let document = Html::parse_document(html);
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    if let Ok(card_selector) = Selector::parse("li.s-card[data-listingid]") {
        let selectors = CurrentCardSelectors::new();
        for card in document.select(&card_selector) {
            if let Some(listing) = parse_current_card(&card, &selectors) {
                if seen.insert(listing.external_id.clone()) {
                    out.push(listing);
                }
            }
        }
    }

    if let Ok(item_selector) = Selector::parse("li.s-item") {
        let selectors = LegacyItemSelectors::new();
        for card in document.select(&item_selector) {
            if let Some(listing) = parse_legacy_item(&card, &selectors) {
                if seen.insert(listing.external_id.clone()) {
                    out.push(listing);
                }
            }
        }
    }

    out
}

struct CurrentCardSelectors {
    title: Selector,
    title_fallback: Selector,
    price: Selector,
    image: Selector,
    subtitle: Selector,
}

impl CurrentCardSelectors {
    fn new() -> Self {
        Self {
            title: Selector::parse(".s-card__title .su-styled-text.primary").expect("selector"),
            title_fallback: Selector::parse(".s-card__title").expect("selector"),
            price: Selector::parse(".s-card__price").expect("selector"),
            image: Selector::parse(".s-card__image").expect("selector"),
            subtitle: Selector::parse(".s-card__subtitle").expect("selector"),
        }
    }
}

struct LegacyItemSelectors {
    title: Selector,
    price: Selector,
    image: Selector,
    condition: Selector,
    location: Selector,
    link: Selector,
}

impl LegacyItemSelectors {
    fn new() -> Self {
        Self {
            title: Selector::parse(".s-item__title").expect("selector"),
            price: Selector::parse(".s-item__price").expect("selector"),
            image: Selector::parse(".s-item__image-img").expect("selector"),
            condition: Selector::parse(".SECONDARY_INFO").expect("selector"),
            location: Selector::parse(".s-item__location").expect("selector"),
            link: Selector::parse("a.s-item__link, a[href*=\"/itm/\"]").expect("selector"),
        }
    }
}

fn parse_current_card(
    card: &ElementRef<'_>,
    selectors: &CurrentCardSelectors,
) -> Option<SourceListing> {
    let id = numeric_id(card.value().attr("data-listingid")?)?;
    let title = non_empty(text_of_selector(card, &selectors.title))
        .or_else(|| non_empty(text_of_selector(card, &selectors.title_fallback)))?;
    if is_placeholder_title(&title) {
        return None;
    }
    let price_text = text_of_selector(card, &selectors.price);
    let price_cents = parse_price(&price_text)?;
    let condition = non_empty(text_of_selector(card, &selectors.subtitle));
    Some(html_listing(
        id,
        title,
        price_cents,
        image_src(card, &selectors.image),
        condition,
        None,
    ))
}

fn parse_legacy_item(
    card: &ElementRef<'_>,
    selectors: &LegacyItemSelectors,
) -> Option<SourceListing> {
    let id = legacy_item_id(card, &selectors.link)?;
    let title = non_empty(text_of_selector(card, &selectors.title))?;
    if is_placeholder_title(&title) {
        return None;
    }
    let price_text = text_of_selector(card, &selectors.price);
    let price_cents = parse_price(&price_text)?;
    let condition = non_empty(text_of_selector(card, &selectors.condition));
    let location = non_empty(text_of_selector(card, &selectors.location));
    Some(html_listing(
        id,
        title,
        price_cents,
        image_src(card, &selectors.image),
        condition,
        location,
    ))
}

fn html_listing(
    id: String,
    title: String,
    price_cents: i64,
    image: Option<String>,
    condition: Option<String>,
    location: Option<String>,
) -> SourceListing {
    SourceListing {
        source: "ebay".to_owned(),
        url: format!("https://www.ebay.de/itm/{id}"),
        attributes: vec![("ebay_item_id".to_owned(), id.clone())],
        external_id: id,
        title,
        price_cents: Some(price_cents),
        description: None,
        category_name: None,
        seller_name: None,
        seller_kind: None,
        location,
        condition,
        images: image.into_iter().collect(),
        posted_at: None,
    }
}

fn numeric_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    (!trimmed.is_empty() && trimmed.chars().all(|c| c.is_ascii_digit())).then(|| trimmed.to_owned())
}

fn legacy_item_id(card: &ElementRef<'_>, link_selector: &Selector) -> Option<String> {
    for attribute in ["data-itemid", "data-listingid"] {
        if let Some(id) = card.value().attr(attribute).and_then(numeric_id) {
            return Some(id);
        }
    }
    card.select(link_selector)
        .find_map(|link| link.value().attr("href").and_then(item_id_from_url))
}

fn item_id_from_url(href: &str) -> Option<String> {
    let marker = "/itm/";
    let start = href.find(marker)? + marker.len();
    let digits: String = href[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!digits.is_empty()).then_some(digits)
}

fn is_placeholder_title(title: &str) -> bool {
    title.to_ascii_lowercase().starts_with("shop on ebay")
}

fn parse_price(raw: &str) -> Option<i64> {
    let lowered = raw.to_ascii_lowercase();
    let first = lowered
        .find(" bis ")
        .or_else(|| lowered.find(" to "))
        .map_or(raw, |index| &raw[..index]);
    parse_cents(first)
}

fn text_of_selector(element: &ElementRef<'_>, selector: &Selector) -> String {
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

fn image_src(element: &ElementRef<'_>, selector: &Selector) -> Option<String> {
    let image = element.select(selector).next()?;
    for attribute in ["src", "data-src", "data-defer-load"] {
        let Some(value) = image.value().attr(attribute).map(str::trim) else {
            continue;
        };
        if value.starts_with("https://") || value.starts_with("http://") {
            return Some(value.to_owned());
        }
        if let Some(rest) = value.strip_prefix("//") {
            return Some(format!("https:{rest}"));
        }
    }
    None
}

fn non_empty(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}

/// Parses a Browse API search response.
#[must_use]
pub fn parse_browse(json: &Value) -> Vec<SourceListing> {
    let Some(items) = json.get("itemSummaries").and_then(Value::as_array) else {
        return Vec::new();
    };
    items.iter().filter_map(parse_browse_item).collect()
}

fn parse_browse_item(item: &Value) -> Option<SourceListing> {
    let external_id = string_field(item, "legacyItemId")
        .or_else(|| string_field(item, "itemId").map(|id| id.replace('|', "-")))?;
    let title = string_field(item, "title")?;
    let price = item.get("price");
    let price_text = price
        .and_then(|price| string_field(price, "value"))
        .unwrap_or_default();
    let price_cents = parse_cents(&price_text)?;
    let currency = price.and_then(|price| string_field(price, "currency"));
    let url = string_field(item, "itemWebUrl")
        .unwrap_or_else(|| format!("https://www.ebay.de/itm/{external_id}"));
    let condition = string_field(item, "condition");
    let image = item
        .get("image")
        .and_then(|image| string_field(image, "imageUrl"))
        .into_iter()
        .collect();
    let location = item.get("itemLocation").and_then(|location| {
        let city = string_field(location, "city");
        let postal = string_field(location, "postalCode");
        match (postal, city) {
            (Some(postal), Some(city)) => Some(format!("{postal} {city}")),
            (None, Some(city)) => Some(city),
            (Some(postal), None) => Some(postal),
            (None, None) => string_field(location, "country"),
        }
    });
    let seller_name = item
        .get("seller")
        .and_then(|seller| string_field(seller, "username"));
    let category_name = string_field(item, "categoryPath")
        .and_then(|path| path.rsplit('|').next().map(str::trim).map(str::to_owned))
        .filter(|name| !name.is_empty());
    let description = string_field(item, "shortDescription");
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
    if let Some(currency) = currency {
        attributes.push(("waehrung".to_owned(), currency));
    }
    if let Some(shipping) = shipping_summary(item) {
        attributes.push(("versand".to_owned(), shipping));
    }
    Some(SourceListing {
        source: "ebay".to_owned(),
        external_id,
        title,
        url,
        price_cents: Some(price_cents),
        description,
        category_name,
        seller_name,
        seller_kind: None,
        location,
        condition,
        images: image,
        attributes,
        posted_at: string_field(item, "itemCreationDate"),
    })
}

fn string_field(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn shipping_summary(item: &Value) -> Option<String> {
    let options = item.get("shippingOptions")?.as_array()?;
    let parts = options
        .iter()
        .filter_map(shipping_option_label)
        .collect::<Vec<_>>();
    (!parts.is_empty()).then(|| parts.join("; "))
}

fn shipping_option_label(option: &Value) -> Option<String> {
    let kind = string_field(option, "shippingCostType");
    if kind.as_deref() == Some("FREE") {
        return Some("Kostenlos".to_owned());
    }
    let cost = option.get("shippingCost");
    let value = cost.and_then(|cost| string_field(cost, "value"));
    let currency = cost.and_then(|cost| string_field(cost, "currency"));
    match (value, currency) {
        (Some(value), Some(currency)) => Some(format!("{value} {currency}")),
        (Some(value), None) => Some(value),
        _ => kind,
    }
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
    let headers = browser_headers();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let encoded = encode(query);
    for page in 1..=max_pages.max(1) {
        let url = format!("https://www.ebay.de/sch/i.html?_nkw={encoded}&_ipg=60&_pgn={page}");
        let html = client.get_with_headers(&url, headers).await?;
        let rows = parse_search_html(&html);
        let count = rows.len();
        for row in rows {
            if seen.insert(row.external_id.clone()) {
                out.push(row);
            }
        }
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
    let api_base = api_base_for(config.ebay_environment());
    let cache_key = credential_key(api_base, id, secret);
    let marketplace = config.ebay_marketplace();
    let encoded = encode(query);
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for page in 0..max_pages.max(1) {
        let offset = page.saturating_mul(PAGE_SIZE);
        if offset >= MAX_OFFSET {
            break;
        }
        let url = format!(
            "{api_base}{BROWSE_PATH}?q={encoded}&limit={PAGE_SIZE}&offset={offset}&sort=newlyListed"
        );
        let mut access = cached_access_token(client, api_base, id, secret, &cache_key).await?;
        let body = match fetch_browse_page(client, &url, marketplace, &access).await {
            Ok(body) => body,
            Err(error) if should_retry_unauthorized(&error, false) => {
                TokenCache::global().invalidate(&cache_key, &access);
                access = cached_access_token(client, api_base, id, secret, &cache_key).await?;
                fetch_browse_page(client, &url, marketplace, &access).await?
            }
            Err(error) => return Err(error),
        };
        let json: Value = serde_json::from_str(&body).map_err(|error| {
            AppError::Parse(format!("eBay Browse API returned bad JSON: {error}"))
        })?;
        let returned = json
            .get("itemSummaries")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        let total = parse_total(&json);
        let rows = parse_browse(&json);
        for row in rows {
            if seen.insert(row.external_id.clone()) {
                out.push(row);
            }
        }
        if returned < PAGE_SIZE as usize {
            break;
        }
        if total.is_some_and(|total| u64::from(offset) + returned as u64 >= total) {
            break;
        }
        if offset.saturating_add(PAGE_SIZE) >= MAX_OFFSET {
            break;
        }
    }
    Ok(out)
}

fn parse_total(json: &Value) -> Option<u64> {
    json.get("total").and_then(|total| {
        total
            .as_u64()
            .or_else(|| total.as_str().and_then(|text| text.trim().parse().ok()))
    })
}

async fn fetch_browse_page(
    client: &ScrapeClient,
    url: &str,
    marketplace: &str,
    access_token: &str,
) -> Result<String, AppError> {
    let bearer = format!("Bearer {access_token}");
    let headers = [
        ("authorization", bearer.as_str()),
        ("x-ebay-c-marketplace-id", marketplace),
        ("accept", "application/json"),
        ("accept-language", "de-DE,de;q=0.9"),
    ];
    client.get_api_text(url, &headers).await
}

fn should_retry_unauthorized(error: &AppError, already_refreshed: bool) -> bool {
    if already_refreshed {
        return false;
    }
    match error {
        AppError::BadRequest(message) | AppError::Blocked(message) => message.contains("401"),
        _ => false,
    }
}

fn credential_key(api_base: &str, client_id: &str, client_secret: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(api_base.as_bytes());
    hasher.update([0]);
    hasher.update(client_id.as_bytes());
    hasher.update([0]);
    hasher.update(client_secret.as_bytes());
    format!("{:x}", hasher.finalize())
}

#[derive(Debug, Clone)]
struct CachedToken {
    access_token: String,
    expires_at: SystemTime,
}

fn token_is_fresh(expires_at: SystemTime, now: SystemTime) -> bool {
    expires_at
        .checked_sub(TOKEN_SAFETY_BUFFER)
        .is_some_and(|refresh_at| now < refresh_at)
}

fn expires_at_from(now: SystemTime, expires_in_secs: u64) -> SystemTime {
    now.checked_add(Duration::from_secs(expires_in_secs))
        .unwrap_or(now)
}

struct TokenCache {
    entries: Mutex<HashMap<String, CachedToken>>,
    refresh_lock: tokio::sync::Mutex<()>,
}

impl TokenCache {
    fn global() -> &'static Self {
        static CACHE: OnceLock<TokenCache> = OnceLock::new();
        CACHE.get_or_init(Self::new)
    }

    fn new() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            refresh_lock: tokio::sync::Mutex::new(()),
        }
    }

    fn get_fresh(&self, key: &str, now: SystemTime) -> Option<String> {
        let entries = self.entries.lock().ok()?;
        let cached = entries.get(key)?;
        token_is_fresh(cached.expires_at, now).then(|| cached.access_token.clone())
    }

    fn store(&self, key: String, token: CachedToken) {
        if let Ok(mut entries) = self.entries.lock() {
            entries.insert(key, token);
        }
    }

    fn invalidate(&self, key: &str, access_token: &str) {
        if let Ok(mut entries) = self.entries.lock() {
            let matches = entries
                .get(key)
                .is_some_and(|cached| cached.access_token == access_token);
            if matches {
                entries.remove(key);
            }
        }
    }
}

async fn cached_access_token(
    client: &ScrapeClient,
    api_base: &str,
    client_id: &str,
    client_secret: &str,
    cache_key: &str,
) -> Result<String, AppError> {
    let cache = TokenCache::global();
    if let Some(token) = cache.get_fresh(cache_key, SystemTime::now()) {
        return Ok(token);
    }
    let _guard = cache.refresh_lock.lock().await;
    if let Some(token) = cache.get_fresh(cache_key, SystemTime::now()) {
        return Ok(token);
    }
    let token = fetch_token(client, api_base, client_id, client_secret).await?;
    let access = token.access_token.clone();
    cache.store(cache_key.to_owned(), token);
    Ok(access)
}

async fn fetch_token(
    client: &ScrapeClient,
    api_base: &str,
    client_id: &str,
    client_secret: &str,
) -> Result<CachedToken, AppError> {
    let basic = base64_encode(format!("{client_id}:{client_secret}").as_bytes());
    let authorization = format!("Basic {basic}");
    let headers = [
        ("content-type", "application/x-www-form-urlencoded"),
        ("authorization", authorization.as_str()),
        ("accept", "application/json"),
    ];
    let url = format!("{api_base}{TOKEN_PATH}");
    let response = client
        .post_form(
            &url,
            &headers,
            &[("grant_type", "client_credentials"), ("scope", OAUTH_SCOPE)],
        )
        .await?;
    let access_token = string_field(&response, "access_token")
        .ok_or_else(|| AppError::Parse("eBay token response has no access_token".to_owned()))?;
    let expires_in = response
        .get("expires_in")
        .and_then(Value::as_u64)
        .unwrap_or(DEFAULT_TOKEN_LIFETIME_SECS);
    Ok(CachedToken {
        access_token,
        expires_at: expires_at_from(SystemTime::now(), expires_in),
    })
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
    use std::time::{Duration, UNIX_EPOCH};

    use serde_json::json;

    use super::{
        api_base_for, base64_encode, credential_key, expires_at_from, parse_browse,
        parse_search_html, parse_total, should_retry_unauthorized, token_is_fresh, CachedToken,
        TokenCache,
    };
    use crate::error::AppError;

    const FIXTURE: &str = include_str!("../../tests/fixtures/sources/ebay_search.html");
    const LEGACY_FIXTURE: &str =
        include_str!("../../tests/fixtures/sources/ebay_search_legacy.html");
    const BROWSE_FIXTURE: &str =
        include_str!("../../tests/fixtures/sources/ebay_browse_search.json");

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
    fn parses_legacy_s_item_cards_and_skips_placeholders() {
        let rows = parse_search_html(LEGACY_FIXTURE);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].external_id, "1234567890");
        assert_eq!(rows[0].title, "Sony WH-1000XM4 Kopfhörer");
        assert_eq!(rows[0].price_cents, Some(12_345));
        assert_eq!(rows[0].url, "https://www.ebay.de/itm/1234567890");
        assert_eq!(rows[0].condition.as_deref(), Some("Gebraucht"));
        assert_eq!(rows[0].location.as_deref(), Some("aus Deutschland"));
        assert_eq!(
            rows[0].images,
            vec!["https://i.ebayimg.com/images/g/legacy1/s-l500.webp".to_owned()]
        );
        assert_eq!(rows[1].external_id, "9876543210");
        assert_eq!(rows[1].price_cents, Some(4_999));
        assert_eq!(rows[1].url, "https://www.ebay.de/itm/9876543210");
        assert_eq!(
            rows[1].images,
            vec!["https://i.ebayimg.com/images/g/legacy2/s-l500.webp".to_owned()]
        );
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
    fn parses_rich_browse_fixture() {
        let json: serde_json::Value = serde_json::from_str(BROWSE_FIXTURE).expect("browse fixture");
        let rows = parse_browse(&json);
        assert_eq!(rows.len(), 2);
        let first = &rows[0];
        assert_eq!(first.external_id, "1234567890");
        assert_eq!(first.title, "Sony WH-1000XM4");
        assert_eq!(first.url, "https://www.ebay.de/itm/1234567890");
        assert_eq!(first.price_cents, Some(14_999));
        assert_eq!(first.condition.as_deref(), Some("Gebraucht"));
        assert_eq!(first.location.as_deref(), Some("10115 Berlin"));
        assert_eq!(first.seller_name.as_deref(), Some("laut_speaker"));
        assert_eq!(first.category_name.as_deref(), Some("Kopfhörer"));
        assert_eq!(
            first.description.as_deref(),
            Some("Originalverpackt mit Zubehör")
        );
        assert_eq!(first.posted_at.as_deref(), Some("2026-12-01T10:15:00.000Z"));
        assert_eq!(first.images, vec!["https://i.ebayimg.com/1.jpg".to_owned()]);
        assert_eq!(
            first.attributes,
            vec![
                ("ebay_item_id".to_owned(), "1234567890".to_owned()),
                (
                    "kaufoptionen".to_owned(),
                    "FIXED_PRICE,BEST_OFFER".to_owned()
                ),
                ("waehrung".to_owned(), "EUR".to_owned()),
                ("versand".to_owned(), "4.99 EUR".to_owned()),
            ]
        );

        let second = &rows[1];
        assert_eq!(second.external_id, "v1-2345678901-0");
        assert_eq!(second.url, "https://www.ebay.de/itm/2345678901");
        assert_eq!(second.price_cents, Some(8_500));
        assert_eq!(second.location.as_deref(), Some("DE"));
        assert_eq!(second.seller_name, None);
        assert_eq!(second.category_name, None);
        assert!(second
            .attributes
            .iter()
            .any(|(key, value)| key == "versand" && value == "Kostenlos"));
    }

    #[test]
    fn encodes_basic_auth() {
        assert_eq!(base64_encode(b"abc"), "YWJj");
        assert_eq!(base64_encode(b"ab"), "YWI=");
        assert_eq!(base64_encode(b"a"), "YQ==");
    }

    #[test]
    fn token_cache_respects_expiry_buffer_and_credentials() {
        let now = UNIX_EPOCH + Duration::from_secs(1_000_000);
        let expiry = expires_at_from(now, 7_200);
        assert_eq!(expiry, now + Duration::from_secs(7_200));
        assert!(token_is_fresh(expiry, now));
        assert!(token_is_fresh(now + Duration::from_secs(61), now));
        assert!(!token_is_fresh(now + Duration::from_secs(60), now));
        assert!(!token_is_fresh(now, now));

        let cache = TokenCache::new();
        let key = credential_key("https://api.ebay.com", "client-id", "client-secret");
        assert_eq!(cache.get_fresh(&key, now), None);
        cache.store(
            key.clone(),
            CachedToken {
                access_token: "token-a".to_owned(),
                expires_at: expiry,
            },
        );
        assert_eq!(cache.get_fresh(&key, now).as_deref(), Some("token-a"));
        assert_eq!(
            cache.get_fresh(&key, expiry - Duration::from_secs(60)),
            None
        );
        cache.invalidate(&key, "other-token");
        assert_eq!(cache.get_fresh(&key, now).as_deref(), Some("token-a"));
        cache.invalidate(&key, "token-a");
        assert_eq!(cache.get_fresh(&key, now), None);

        assert_ne!(
            credential_key("https://api.ebay.com", "id-1", "secret"),
            credential_key("https://api.ebay.com", "id-2", "secret")
        );
        assert_ne!(
            credential_key("https://api.ebay.com", "id", "secret-1"),
            credential_key("https://api.ebay.com", "id", "secret-2")
        );
        assert_ne!(
            credential_key("https://api.ebay.com", "id", "secret"),
            credential_key("https://api.sandbox.ebay.com", "id", "secret")
        );
    }

    #[test]
    fn selects_api_environment_base() {
        assert_eq!(api_base_for("sandbox"), "https://api.sandbox.ebay.com");
        assert_eq!(api_base_for(" Sandbox "), "https://api.sandbox.ebay.com");
        assert_eq!(api_base_for("production"), "https://api.ebay.com");
        assert_eq!(api_base_for("other"), "https://api.ebay.com");
    }

    #[test]
    fn retries_unauthorized_only_once() {
        let unauthorized =
            AppError::BadRequest("upstream blocked with 401 Unauthorized".to_owned());
        assert!(should_retry_unauthorized(&unauthorized, false));
        assert!(!should_retry_unauthorized(&unauthorized, true));
        assert!(!should_retry_unauthorized(
            &AppError::BadRequest("upstream returned 500".to_owned()),
            false
        ));
        assert!(!should_retry_unauthorized(
            &AppError::Parse("bad json".to_owned()),
            false
        ));
    }

    #[test]
    fn parses_browse_total() {
        assert_eq!(parse_total(&json!({"total": 42})), Some(42));
        assert_eq!(parse_total(&json!({"total": "120"})), Some(120));
        assert_eq!(parse_total(&json!({})), None);
    }
}
