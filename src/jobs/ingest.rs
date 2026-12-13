use sea_orm::DatabaseConnection;

use crate::ai::PriceAnalyst;
use crate::db::repo::Repo;
use crate::error::AppError;
use crate::scrape::ScrapeClient;

use super::crawl::{store_listing, CrawlReport};

/// Extracts canonical Kleinanzeigen ad URLs from free-form text.
///
/// Accepts the plain URL, an HTML `href`, or a tracking redirect whose target is percent-encoded,
/// deduplicates, and ignores anything that is not an ad.
#[must_use]
pub fn extract_listing_urls(text: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for token in text.split(|character: char| {
        character.is_whitespace() || matches!(character, '"' | '\'' | '<' | '>' | '(' | ')')
    }) {
        let candidate = percent_decode(token);
        if let Some(index) = candidate.find("https://www.kleinanzeigen.de/s-anzeige/") {
            let raw = &candidate[index..];
            let end = raw
                .find(|character: char| {
                    matches!(character, '"' | '\'' | ' ' | '<' | '>' | ')' | '?')
                })
                .unwrap_or(raw.len());
            let url = raw[..end].trim_end_matches(['.', ',', ';']).to_owned();
            if !urls.contains(&url) {
                urls.push(url);
            }
        }
    }
    urls
}

fn percent_decode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = &value[index + 1..index + 3];
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte as char);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index] as char);
        index += 1;
    }
    out
}

/// Ingests listing URLs harvested from an email or any other source.
///
/// # Errors
///
/// Returns an error only when the repository cannot be opened; per-URL failures are collected.
pub async fn ingest_urls(
    database: &DatabaseConnection,
    client: &ScrapeClient,
    analyst: &dyn PriceAnalyst,
    urls: &[String],
) -> Result<CrawlReport, AppError> {
    let repo = Repo::new(database);
    let mut report = CrawlReport::default();
    for url in urls.iter().take(50) {
        report.fetched += 1;
        match store_listing(&repo, client, analyst, url).await {
            Ok((outcome, drop)) => {
                report.details += 1;
                if outcome.inserted {
                    report.inserted += 1;
                } else {
                    report.updated += 1;
                }
                if drop {
                    report.price_drops += 1;
                }
            }
            Err(error) => report.errors.push(format!("{url}: {error}")),
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::extract_listing_urls;

    #[test]
    fn extracts_plain_and_html_links() {
        let text = "Neu: https://www.kleinanzeigen.de/s-anzeige/sony-tv/123-175-3433 und \
                    <a href=\"https://www.kleinanzeigen.de/s-anzeige/laptop/456-278-3331\">x</a>";
        let urls = extract_listing_urls(text);
        assert_eq!(urls.len(), 2);
        assert!(urls[0].ends_with("/s-anzeige/sony-tv/123-175-3433"));
        assert!(urls[1].contains("456-278-3331"));
    }

    #[test]
    fn decodes_tracking_redirects_and_dedupes() {
        let text = "https%3A%2F%2Fwww.kleinanzeigen.de%2Fs-anzeige%2Ftv%2F789-175-3433 \
                    https://www.kleinanzeigen.de/s-anzeige/tv/789-175-3433";
        let urls = extract_listing_urls(text);
        assert_eq!(urls.len(), 1);
        assert!(urls[0].contains("789-175-3433"));
    }

    #[test]
    fn ignores_other_links() {
        assert!(extract_listing_urls("https://www.kleinanzeigen.de/s-multimedia/c161").is_empty());
    }
}
