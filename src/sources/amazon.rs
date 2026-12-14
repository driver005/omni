//! Amazon search pages through the shared Chrome-fingerprinted client.
//!
//! Amazon serves a 1–2 MB HTML page with `div[data-component-type="s-search-result"]` cards.
//! Parsing relies on those stable attributes, the `h2` title, the `.a-price .a-offscreen` price and
//! `img.s-image`; links are canonicalised to `/dp/<ASIN>` so tracking parameters never leak into
//! stored URLs. A bot-check interstitial is reported, not parsed as an empty result.

use scraper::{Html, Selector};

use crate::error::AppError;
use crate::scrape::ScrapeClient;

use super::{parse_cents, SourceListing};

/// Parses one Amazon search page.
#[must_use]
pub fn parse_search(html: &str, domain: &str) -> Vec<SourceListing> {
    let document = Html::parse_document(html);
    let Ok(card_selector) =
        Selector::parse("div[data-component-type=\"s-search-result\"][data-asin]")
    else {
        return Vec::new();
    };
    let title_selector = Selector::parse("h2 span").expect("selector");
    let heading_selector = Selector::parse("h2").expect("selector");
    let price_selector = Selector::parse(".a-price .a-offscreen").expect("selector");
    let image_selector = Selector::parse("img.s-image").expect("selector");
    let mut out = Vec::new();
    for card in document.select(&card_selector) {
        let asin = card.value().attr("data-asin").unwrap_or_default().trim();
        if asin.is_empty() {
            continue;
        }
        let title = card
            .select(&title_selector)
            .next()
            .map(|element| element.text().collect::<Vec<_>>().join(" "))
            .or_else(|| {
                card.select(&heading_selector)
                    .next()
                    .and_then(|element| element.value().attr("aria-label").map(str::to_owned))
            })
            .map(|raw| clean_title(&raw))
            .unwrap_or_default();
        if title.is_empty() {
            continue;
        }
        let price_text = card
            .select(&price_selector)
            .next()
            .map(|element| element.text().collect::<Vec<_>>().join(" "));
        let Some(price_cents) = price_text.as_deref().and_then(parse_cents) else {
            continue;
        };
        let image = card
            .select(&image_selector)
            .next()
            .and_then(|element| element.value().attr("src"))
            .filter(|src| src.starts_with("http"))
            .map(str::to_owned);
        out.push(SourceListing {
            source: "amazon".to_owned(),
            external_id: asin.to_owned(),
            title,
            url: format!("https://{domain}/dp/{asin}"),
            price_cents: Some(price_cents),
            description: None,
            category_name: None,
            seller_name: Some("Amazon".to_owned()),
            seller_kind: Some("commercial".to_owned()),
            location: None,
            condition: None,
            images: image.into_iter().collect(),
            attributes: vec![("asin".to_owned(), asin.to_owned())],
            posted_at: None,
        });
    }
    out
}

fn clean_title(raw: &str) -> String {
    let mut title = raw.trim().to_owned();
    for prefix in ["Gesponserte Anzeige – ", "Sponsored Ad – ", "Gesponsert – "] {
        if let Some(rest) = title.strip_prefix(prefix) {
            title = rest.trim().to_owned();
        }
    }
    title
}

/// Whether the response looks like Amazon's bot check instead of a page.
#[must_use]
pub fn is_bot_check(html: &str) -> bool {
    html.contains("bm-verify") || html.contains("validateCaptcha") || html.len() < 5_000
}

/// Searches Amazon for `query` over up to `max_pages` result pages.
///
/// # Errors
///
/// Returns an upstream error when a page cannot be fetched or Amazon answers with a bot check.
pub async fn search(
    client: &ScrapeClient,
    domain: &str,
    query: &str,
    max_pages: u32,
) -> Result<Vec<SourceListing>, AppError> {
    let mut out = Vec::new();
    let encoded = super::encode(query);
    for page in 1..=max_pages.max(1) {
        let url = format!("https://{domain}/s?k={encoded}&page={page}");
        let html = client.get(&url).await?;
        if is_bot_check(&html) {
            return Err(AppError::BadRequest(format!(
                "Amazon answered with a bot check for '{query}'"
            )));
        }
        let rows = parse_search(&html, domain);
        let count = rows.len();
        out.extend(rows);
        if count < 10 {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{is_bot_check, parse_search};

    const FIXTURE: &str = include_str!("../../tests/fixtures/sources/amazon_search.html");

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
    fn detects_the_bot_check_page() {
        assert!(is_bot_check("<html><body>bm-verify</body></html>"));
        assert!(!is_bot_check(FIXTURE));
    }
}
