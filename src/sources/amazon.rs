//! Amazon search pages through the shared Chrome-fingerprinted client.
//!
//! Amazon serves a 1–2 MB HTML page with `div[data-component-type="s-search-result"]` cards.
//! Parsing relies on those stable attributes, the `h2` title, the `.a-price .a-offscreen` price
//! (skipping `.a-text-price` strikethrough list prices) and `img.s-image` (with a `data-src`
//! fallback). Links are canonicalised to `/dp/<ASIN>` so tracking parameters never leak into
//! stored URLs. Sponsored duplicates are dropped in favour of the organic card for the same ASIN,
//! rows without a price are kept with `price_cents: None`, and a bot-check interstitial is
//! reported instead of parsed as an empty result.

use std::collections::{HashMap, HashSet};

use scraper::{CaseSensitivity, ElementRef, Html, Selector};

use crate::error::AppError;
use crate::scrape::ScrapeClient;

use super::{browser_headers, encode, parse_cents, SourceListing};

struct Selectors {
    title: Selector,
    title_fallback: Selector,
    heading: Selector,
    price: Selector,
    offscreen: Selector,
    image: Selector,
    rating_label: Selector,
    icon_alt: Selector,
    review_label: Selector,
    review_text: Selector,
    brand: Selector,
    sponsored: Selector,
}

impl Selectors {
    fn new() -> Self {
        Self {
            title: Selector::parse("h2 span").expect("selector"),
            title_fallback: Selector::parse(
                ".s-title-instructions-style .a-size-base-plus, .a-size-base-plus, .s-title-instructions-style .a-size-medium",
            )
            .expect("selector"),
            heading: Selector::parse("h2").expect("selector"),
            price: Selector::parse(".a-price").expect("selector"),
            offscreen: Selector::parse(".a-offscreen").expect("selector"),
            image: Selector::parse("img.s-image").expect("selector"),
            rating_label: Selector::parse(
                "[aria-label*=\"von 5 Sternen\"], [aria-label*=\"out of 5 stars\"]",
            )
            .expect("selector"),
            icon_alt: Selector::parse(".a-icon-alt").expect("selector"),
            review_label: Selector::parse(
                "[aria-label*=\"Bewertungen\"], [aria-label*=\"Rezensionen\"], [aria-label*=\"ratings\"]",
            )
            .expect("selector"),
            review_text: Selector::parse("a[href*=\"#customerReviews\"] span").expect("selector"),
            brand: Selector::parse("h2.a-size-mini span, h2.a-size-mini").expect("selector"),
            sponsored: Selector::parse(
                ".puis-sponsored-label-text, .s-sponsored-label-text, .puis-label-popover-default, .s-label-popover-default, [class*=\"sponsored\"], .a-color-secondary",
            )
            .expect("selector"),
        }
    }
}

/// Parses one Amazon search page.
#[must_use]
pub fn parse_search(html: &str, domain: &str) -> Vec<SourceListing> {
    let document = Html::parse_document(html);
    let Ok(card_selector) =
        Selector::parse("div[data-component-type=\"s-search-result\"][data-asin]")
    else {
        return Vec::new();
    };
    let selectors = Selectors::new();
    let mut candidates: Vec<(SourceListing, bool)> = Vec::new();
    let mut index_by_asin: HashMap<String, usize> = HashMap::new();
    for card in document.select(&card_selector) {
        let asin = card.value().attr("data-asin").unwrap_or_default().trim();
        if asin.is_empty() {
            continue;
        }
        let title = extract_title(&card, &selectors);
        if title.is_empty() {
            continue;
        }
        let sponsored = is_sponsored(&card, &selectors);
        let price_cents = extract_price(&card, &selectors);
        let image = extract_image(&card, &selectors);
        let rating = extract_rating(&card, &selectors);
        let review_count = extract_review_count(&card, &selectors);
        let brand = extract_brand(&card, &selectors);
        let mut attributes = vec![("asin".to_owned(), asin.to_owned())];
        if let Some(rating) = rating {
            attributes.push(("rating".to_owned(), rating));
        }
        if let Some(review_count) = review_count {
            attributes.push(("review_count".to_owned(), review_count));
        }
        attributes.push((
            "sponsored".to_owned(),
            (if sponsored { "true" } else { "false" }).to_owned(),
        ));
        if let Some(brand) = brand {
            attributes.push(("brand".to_owned(), brand));
        }
        let listing = SourceListing {
            source: "amazon".to_owned(),
            external_id: asin.to_owned(),
            title,
            url: format!("https://{domain}/dp/{asin}"),
            price_cents,
            description: None,
            category_name: None,
            seller_name: Some("Amazon".to_owned()),
            seller_kind: Some("commercial".to_owned()),
            location: None,
            condition: None,
            images: image.into_iter().collect(),
            attributes,
            posted_at: None,
        };
        if let Some(&index) = index_by_asin.get(asin) {
            if candidates[index].1 && !sponsored {
                candidates[index] = (listing, sponsored);
            }
            continue;
        }
        index_by_asin.insert(asin.to_owned(), candidates.len());
        candidates.push((listing, sponsored));
    }
    candidates.into_iter().map(|(listing, _)| listing).collect()
}

fn extract_title(card: &ElementRef<'_>, selectors: &Selectors) -> String {
    if let Some(title) = first_clean_text(card, &selectors.title) {
        return title;
    }
    if let Some(title) = first_clean_text(card, &selectors.title_fallback) {
        return title;
    }
    if let Some(heading) = card.select(&selectors.heading).next() {
        if let Some(label) = heading.value().attr("aria-label") {
            let title = clean_title(label);
            if !title.is_empty() {
                return title;
            }
        }
        let title = clean_title(&element_text(heading));
        if !title.is_empty() {
            return title;
        }
    }
    card.select(&selectors.image)
        .next()
        .and_then(|image| image.value().attr("alt"))
        .map(clean_title)
        .unwrap_or_default()
}

fn first_clean_text(card: &ElementRef<'_>, selector: &Selector) -> Option<String> {
    card.select(selector)
        .map(|element| clean_title(&element_text(element)))
        .find(|title| !title.is_empty())
}

fn element_text(element: ElementRef<'_>) -> String {
    element
        .text()
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn clean_title(raw: &str) -> String {
    let mut title = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    for prefix in [
        "Gesponserte Anzeige – ",
        "Gesponserte Anzeige - ",
        "Sponsored Ad – ",
        "Sponsored Ad - ",
        "Gesponsert – ",
        "Gesponsert - ",
    ] {
        if let Some(rest) = title.strip_prefix(prefix) {
            title = rest.trim().to_owned();
        }
    }
    title
}

fn extract_price(card: &ElementRef<'_>, selectors: &Selectors) -> Option<i64> {
    let mut fallback = None;
    for price in card.select(&selectors.price) {
        let value = price.value();
        let is_strikethrough = value.has_class("a-text-price", CaseSensitivity::CaseSensitive)
            || value.attr("data-a-strike") == Some("true");
        if is_strikethrough {
            continue;
        }
        let Some(offscreen) = price.select(&selectors.offscreen).next() else {
            continue;
        };
        let Some(cents) = parse_price_text(&element_text(offscreen)) else {
            continue;
        };
        if value.attr("data-a-size") == Some("xl") {
            return Some(cents);
        }
        if fallback.is_none() {
            fallback = Some(cents);
        }
    }
    fallback
}

fn parse_price_text(raw: &str) -> Option<i64> {
    let normalized = raw.replace('\u{a0}', " ");
    let first = normalized
        .split(['–', '—', '-'])
        .next()
        .unwrap_or(&normalized);
    let first = first.split(" bis ").next().unwrap_or(first);
    parse_cents(first)
}

fn extract_image(card: &ElementRef<'_>, selectors: &Selectors) -> Option<String> {
    for image in card.select(&selectors.image) {
        let value = image.value();
        for attribute in ["src", "data-src"] {
            if let Some(url) = value.attr(attribute).map(str::trim) {
                if url.starts_with("http") {
                    return Some(url.to_owned());
                }
            }
        }
    }
    None
}

fn extract_rating(card: &ElementRef<'_>, selectors: &Selectors) -> Option<String> {
    for element in card.select(&selectors.rating_label) {
        if let Some(label) = element.value().attr("aria-label") {
            if let Some(rating) = first_number(label) {
                return Some(rating);
            }
        }
    }
    for element in card.select(&selectors.icon_alt) {
        if let Some(rating) = first_number(&element_text(element)) {
            return Some(rating);
        }
    }
    None
}

fn first_number(raw: &str) -> Option<String> {
    let mut number = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_digit() {
            number.push(ch);
        } else if !number.is_empty() && matches!(ch, ',' | '.') && !number.contains('.') {
            number.push('.');
        } else if !number.is_empty() {
            break;
        }
    }
    let number = number.trim_end_matches('.');
    if number.is_empty() {
        None
    } else {
        Some(number.to_owned())
    }
}

fn extract_review_count(card: &ElementRef<'_>, selectors: &Selectors) -> Option<String> {
    for element in card.select(&selectors.review_label) {
        if let Some(label) = element.value().attr("aria-label") {
            if let Some(count) = extract_digits(label) {
                return Some(count);
            }
        }
    }
    for element in card.select(&selectors.review_text) {
        if let Some(count) = extract_digits(&element_text(element)) {
            return Some(count);
        }
    }
    None
}

fn extract_digits(raw: &str) -> Option<String> {
    let mut digits = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_digit() {
            digits.push(ch);
        } else if !digits.is_empty() && !matches!(ch, '.' | ',') {
            break;
        }
    }
    if digits.is_empty() {
        None
    } else {
        Some(digits)
    }
}

fn extract_brand(card: &ElementRef<'_>, selectors: &Selectors) -> Option<String> {
    card.select(&selectors.brand)
        .map(|element| clean_title(&element_text(element)))
        .find(|brand| !brand.is_empty())
}

fn is_sponsored(card: &ElementRef<'_>, selectors: &Selectors) -> bool {
    card.select(&selectors.sponsored).any(|element| {
        let text = element_text(element);
        let label = element.value().attr("aria-label").unwrap_or_default();
        is_sponsored_label(&text) || is_sponsored_label(label)
    })
}

fn is_sponsored_label(raw: &str) -> bool {
    let lower = raw.to_ascii_lowercase();
    lower.contains("gesponsert") || lower.contains("sponsored")
}

/// Whether the response looks like Amazon's bot check instead of a page.
#[must_use]
pub fn is_bot_check(html: &str) -> bool {
    const MIN_PAGE_BYTES: usize = 5_000;
    if html.len() < MIN_PAGE_BYTES {
        return true;
    }
    let lower = html.to_ascii_lowercase();
    lower.contains("bm-verify")
        || lower.contains("validatecaptcha")
        || lower.contains("captcha")
        || lower.contains("robot check")
}

/// Searches Amazon for `query` over up to `max_pages` result pages.
///
/// # Errors
///
/// Returns an error when a page cannot be fetched or Amazon answers with a bot check.
pub async fn search(
    client: &ScrapeClient,
    domain: &str,
    query: &str,
    max_pages: u32,
) -> Result<Vec<SourceListing>, AppError> {
    let headers = browser_headers();
    let mut out = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let encoded = encode(query);
    for page in 1..=max_pages.max(1) {
        let url = format!("https://{domain}/s?k={encoded}&page={page}");
        let html = client.get_with_headers(&url, headers).await?;
        if is_bot_check(&html) {
            return Err(AppError::BadRequest(format!(
                "Amazon answered with a bot check for '{query}'"
            )));
        }
        let rows = parse_search(&html, domain);
        let mut added = 0_usize;
        for row in rows {
            if seen.insert(row.external_id.clone()) {
                out.push(row);
                added += 1;
            }
        }
        if added == 0 {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{is_bot_check, parse_price_text, parse_search};
    use crate::sources::SourceListing;

    const FIXTURE: &str = include_str!("../../tests/fixtures/sources/amazon_search.html");
    const EDGE_FIXTURE: &str =
        include_str!("../../tests/fixtures/sources/amazon_search_edges.html");
    const BOT_FIXTURE: &str = include_str!("../../tests/fixtures/sources/amazon_bot_check.html");

    fn attr<'a>(row: &'a SourceListing, key: &str) -> Option<&'a str> {
        row.attributes
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn parses_live_search_cards() {
        let rows = parse_search(FIXTURE, "www.amazon.de");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].source, "amazon");
        assert!(rows[0].title.contains("Sony WH-1000XM4"));
        assert!(!rows[0].external_id.is_empty());
        assert_eq!(
            rows[0].url,
            format!("https://www.amazon.de/dp/{}", rows[0].external_id)
        );
        assert_eq!(rows[0].price_cents, Some(19_900));
        assert!(rows[0].images[0].starts_with("https://"));
        assert_eq!(rows[1].price_cents, Some(19_900));
        assert_eq!(rows[0].seller_name.as_deref(), Some("Amazon"));
    }

    #[test]
    fn parses_rating_review_and_sponsored_attributes() {
        let rows = parse_search(FIXTURE, "www.amazon.de");
        assert_eq!(attr(&rows[0], "asin"), Some(rows[0].external_id.as_str()));
        assert_eq!(attr(&rows[0], "rating"), Some("4.4"));
        assert_eq!(attr(&rows[0], "review_count"), Some("68"));
        assert_eq!(attr(&rows[0], "sponsored"), Some("false"));
    }

    #[test]
    fn handles_edges_dedup_sponsored_missing_price_and_fallbacks() {
        let rows = parse_search(EDGE_FIXTURE, "www.amazon.de");
        assert_eq!(rows.len(), 5);

        let organic = &rows[0];
        assert_eq!(organic.external_id, "B0DUPE0001");
        assert_eq!(organic.title, "Organic Sony WH-1000XM5");
        assert_eq!(organic.price_cents, Some(23_900));
        assert_eq!(attr(organic, "sponsored"), Some("false"));
        assert_eq!(attr(organic, "rating"), Some("4.5"));
        assert_eq!(attr(organic, "review_count"), Some("121"));
        assert_eq!(attr(organic, "brand"), Some("Sony"));
        assert_eq!(
            organic.images,
            vec!["https://m.media-amazon.com/images/I/organic.jpg"]
        );

        let sponsored = &rows[1];
        assert_eq!(sponsored.external_id, "B0SPON0002");
        assert_eq!(sponsored.price_cents, Some(1_200));
        assert_eq!(attr(sponsored, "sponsored"), Some("true"));
        assert_eq!(attr(sponsored, "rating"), Some("4.2"));
        assert_eq!(attr(sponsored, "review_count"), Some("1432"));

        let missing = &rows[2];
        assert_eq!(missing.external_id, "B0NOPRICE3");
        assert_eq!(missing.price_cents, None);
        assert!(missing.images.is_empty());

        let fallback = &rows[3];
        assert_eq!(fallback.external_id, "B0ALT00004");
        assert_eq!(fallback.title, "Alternate Title Fallback Lamp");
        assert_eq!(fallback.price_cents, Some(5_995));
        assert_eq!(
            fallback.images,
            vec!["https://m.media-amazon.com/images/I/alt-lamp.jpg"]
        );

        let aria = &rows[4];
        assert_eq!(aria.external_id, "B0ARIA0005");
        assert_eq!(aria.title, "ARIA Heading Title");
        assert_eq!(aria.price_cents, Some(1_999));
    }

    #[test]
    fn parses_price_ranges() {
        assert_eq!(parse_price_text("ab 12,00 €"), Some(1_200));
        assert_eq!(parse_price_text("12,00 € – 19,99 €"), Some(1_200));
        assert_eq!(parse_price_text("12,00 € - 19,99 €"), Some(1_200));
        assert_eq!(parse_price_text("kostenlos"), None);
    }

    #[test]
    fn detects_the_bot_check_page() {
        assert!(is_bot_check("<html><body>bm-verify</body></html>"));
        assert!(!is_bot_check(FIXTURE));
    }

    #[test]
    fn detects_captcha_fixture_and_tiny_bodies() {
        assert!(is_bot_check(BOT_FIXTURE));
        assert!(is_bot_check(""));
        assert!(is_bot_check("<html>Type the characters captcha</html>"));
        assert!(is_bot_check("<html><body>validateCaptcha</body></html>"));
    }
}
