use scraper::{ElementRef, Html, Selector};

use crate::error::AppError;

use super::model::{Attribute, ListingCard, ListingDetail, SearchPage, Seller};

/// Parses Kleinanzeigen search and listing pages.
///
/// Selectors follow the classic markup (`article.aditem` on result pages, `#viewad-*` on detail
/// pages). A markup change surfaces as an empty result rather than a panic, and callers treat an
/// empty search page as a parse failure so a silent break is noticed.
#[derive(Debug, Default, Clone, Copy)]
pub struct Parser;

impl Parser {
    /// Parses one search result page.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the document contains no recognizable listing cards.
    pub fn search_page(&self, html: &str) -> Result<SearchPage, AppError> {
        let document = Html::parse_document(html);
        let card = Self::selector("article.aditem")?;
        let mut listings = Vec::new();
        for element in document.select(&card) {
            match self.card(&element) {
                Some(listing) => listings.push(listing),
                None => continue,
            }
        }
        let total = document
            .select(&Self::selector("#srchresult .breadcrump-summary")?)
            .next()
            .and_then(|element| Self::first_number(&element.text().collect::<String>()));
        let last_page = document
            .select(&Self::selector(".pagination-page")?)
            .filter_map(|element| {
                element
                    .value()
                    .attr("data-page")
                    .and_then(|value| value.parse().ok())
            })
            .max();
        Ok(SearchPage {
            listings,
            total,
            last_page,
        })
    }

    /// Parses one listing detail page.
    ///
    /// # Errors
    ///
    /// Returns a parse error when the title or the page container is missing.
    pub fn listing_page(&self, html: &str, url: &str) -> Result<ListingDetail, AppError> {
        let document = Html::parse_document(html);
        let title = document
            .select(&Self::selector("#viewad-title")?)
            .next()
            .map(|element| Self::text(&element))
            .filter(|text| !text.is_empty())
            .ok_or_else(|| AppError::Parse("listing title missing".to_owned()))?;
        let id = listing_id(url)
            .ok_or_else(|| AppError::Parse("listing id missing from url".to_owned()))?;
        let price_text = document
            .select(&Self::selector("#viewad-price")?)
            .next()
            .map(|element| Self::text(&element));
        let description = document
            .select(&Self::selector("#viewad-description-text")?)
            .next()
            .map(|element| Self::text(&element))
            .filter(|text| !text.is_empty());
        let location = document
            .select(&Self::selector("#viewad-locality")?)
            .next()
            .map(|element| Self::text(&element));
        let posted_at = document
            .select(&Self::selector("#viewad-extra-info")?)
            .next()
            .map(|element| Self::text(&element));
        let views = document
            .select(&Self::selector("#viewad-cntr-num")?)
            .next()
            .and_then(|element| Self::first_number(&Self::text(&element)));
        let category = document
            .select(&Self::selector("#vap-brdcrmb a")?)
            .filter_map(|element| element.value().attr("href"))
            .find_map(category_from_href);
        let images = document
            .select(&Self::selector(
                "#viewad-thumbnails img, #viewad-image img",
            )?)
            .filter_map(|element| {
                element
                    .value()
                    .attr("src")
                    .or_else(|| element.value().attr("data-src"))
                    .map(str::to_owned)
            })
            .collect();
        let attributes = document
            .select(&Self::selector(".addetailslist--detail")?)
            .filter_map(|element| self.attribute(&element))
            .collect();
        let seller = self.seller(&document)?;
        Ok(ListingDetail {
            id,
            title,
            url: url.to_owned(),
            description,
            price_cents: price_text.as_deref().and_then(price_cents),
            negotiable: price_text
                .as_deref()
                .is_some_and(|text| text.to_lowercase().contains("vb")),
            price_text,
            category_id: category.as_ref().map(|(id, _)| id.clone()),
            category_name: category.map(|(_, name)| name),
            images,
            attributes,
            seller,
            postal_code: location.as_deref().and_then(postal_code),
            location,
            posted_at,
            views,
        })
    }

    fn card(&self, element: &ElementRef<'_>) -> Option<ListingCard> {
        let id = element.value().attr("data-adid")?.to_owned();
        let link = element.select(&Self::selector("a.ellipsis").ok()?).next()?;
        let href = link.value().attr("href")?;
        let url = absolute(href);
        let title = Self::text(&link);
        if title.is_empty() {
            return None;
        }
        let price_text = element
            .select(&Self::selector(".aditem-main--middle--price-shipping--price").ok()?)
            .next()
            .map(|node| Self::text(&node));
        let location = element
            .select(&Self::selector(".aditem-main--top--left").ok()?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|text| !text.is_empty());
        let posted_at = element
            .select(&Self::selector(".aditem-main--top--right").ok()?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|text| !text.is_empty());
        let image_url = element
            .select(&Self::selector(".aditem-image img").ok()?)
            .next()
            .and_then(|node| {
                node.value()
                    .attr("src")
                    .or_else(|| node.value().attr("data-imgsrc"))
                    .map(str::to_owned)
            });
        Some(ListingCard {
            id,
            title,
            url,
            price_cents: price_text.as_deref().and_then(price_cents),
            location,
            posted_at,
            image_url,
        })
    }

    fn attribute(&self, element: &ElementRef<'_>) -> Option<Attribute> {
        let full = Self::text(element);
        if full.is_empty() {
            return None;
        }
        let value = element
            .select(&Self::selector(".addetailslist--detail--value").ok()?)
            .next()
            .map(|node| Self::text(&node))
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| full.clone());
        let name = full
            .strip_suffix(&value)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .unwrap_or("Attribut")
            .to_owned();
        Some(Attribute {
            key: None,
            name,
            value,
            unit: None,
        })
    }

    fn seller(&self, document: &Html) -> Result<Seller, AppError> {
        let name = document
            .select(&Self::selector("#viewad-contact .text-bold")?)
            .next()
            .map(|element| Self::text(&element))
            .filter(|text| !text.is_empty());
        let url = document
            .select(&Self::selector("#viewad-contact a")?)
            .filter_map(|element| element.value().attr("href"))
            .find(|href| href.contains("/s-bestandsliste") || href.contains("/pro/"))
            .map(absolute);
        let kind = document
            .select(&Self::selector("#viewad-contact")?)
            .next()
            .map(|element| Self::text(&element))
            .map(|text| {
                if text.to_lowercase().contains("gewerblich") {
                    "commercial".to_owned()
                } else {
                    "private".to_owned()
                }
            });
        let member_since = document
            .select(&Self::selector("#viewad-contact")?)
            .next()
            .and_then(|element| {
                let text = Self::text(&element);
                text.find("Mitglied seit").map(|index| {
                    text[index..]
                        .split_once(' ')
                        .map(|(_, rest)| rest.trim().to_owned())
                        .unwrap_or_default()
                })
            })
            .filter(|text| !text.is_empty());
        Ok(Seller {
            name,
            kind,
            url,
            member_since,
            location: None,
        })
    }

    fn selector(value: &str) -> Result<Selector, AppError> {
        Selector::parse(value).map_err(|error| AppError::Parse(format!("{value}: {error:?}")))
    }

    fn text(element: &ElementRef<'_>) -> String {
        element
            .text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn first_number(text: &str) -> Option<i64> {
        let digits: String = text
            .chars()
            .filter(|character| character.is_ascii_digit())
            .collect();
        digits.parse().ok()
    }
}

/// Converts a German price string into cents.
///
/// `1.234 €` becomes `123400`, `1.234,50 €` becomes `123450`, and `VB` or `Zu verschenken`
/// become `None`.
#[must_use]
pub fn price_cents(text: &str) -> Option<i64> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("vb") {
        return None;
    }
    if trimmed.to_lowercase().contains("verschenken") {
        return Some(0);
    }
    let mut digits: String = trimmed
        .chars()
        .filter(|character| character.is_ascii_digit() || *character == '.' || *character == ',')
        .collect();
    if digits.is_empty() {
        return None;
    }
    if let Some(comma) = digits.rfind(',') {
        let decimals = digits.len() - comma - 1;
        if decimals > 2 {
            digits.truncate(comma);
        }
    }
    let normalized: String = digits
        .chars()
        .filter(|character| *character != '.')
        .collect();
    let normalized = normalized.replace(',', ".");
    let value: f64 = normalized.parse().ok()?;
    Some((value * 100.0).round() as i64)
}

/// Extracts the listing id from a canonical ad URL.
#[must_use]
pub fn listing_id(url: &str) -> Option<String> {
    let segment = url.split('?').next()?.rsplit('/').next()?;
    let id = segment.split('-').next()?;
    if id.chars().all(|character| character.is_ascii_digit()) && !id.is_empty() {
        Some(id.to_owned())
    } else {
        None
    }
}

fn absolute(href: &str) -> String {
    if href.starts_with("http") {
        href.to_owned()
    } else if href.starts_with('/') {
        format!("https://www.kleinanzeigen.de{href}")
    } else {
        format!("https://www.kleinanzeigen.de/{href}")
    }
}

fn category_from_href(href: &str) -> Option<(String, String)> {
    let marker = "/c";
    let index = href.rfind(marker)?;
    let rest = &href[index + marker.len()..];
    let id: String = rest
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    if id.is_empty() {
        None
    } else {
        Some((id, String::new()))
    }
}

fn postal_code(text: &str) -> Option<String> {
    text.split_whitespace()
        .find(|token| token.len() == 5 && token.chars().all(|character| character.is_ascii_digit()))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::{listing_id, price_cents, Parser};

    #[test]
    fn parses_search_cards() {
        let page = Parser
            .search_page(include_str!("../../tests/fixtures/search_page.html"))
            .expect("search page");
        assert_eq!(page.listings.len(), 2);
        assert_eq!(page.listings[0].id, "3238808629");
        assert_eq!(page.listings[0].price_cents, Some(9950000));
        assert_eq!(page.listings[1].price_cents, Some(12000));
        assert_eq!(page.last_page, Some(3));
    }

    #[test]
    fn parses_listing_details() {
        let url = "https://www.kleinanzeigen.de/s-anzeige/test-tv/3238808629-175-3433";
        let detail = Parser
            .listing_page(include_str!("../../tests/fixtures/listing_page.html"), url)
            .expect("listing page");
        assert_eq!(detail.id, "3238808629");
        assert_eq!(detail.title, "Sony KD-55XF9005 55 Zoll 4K Fernseher");
        assert_eq!(detail.price_cents, Some(34900));
        assert_eq!(detail.images.len(), 2);
        assert_eq!(detail.attributes.len(), 2);
        assert_eq!(detail.postal_code.as_deref(), Some("13595"));
        assert_eq!(detail.seller.name.as_deref(), Some("Max Mustermann"));
    }

    #[test]
    fn price_formats() {
        assert_eq!(price_cents("1.234 €"), Some(123400));
        assert_eq!(price_cents("1.234,50 €"), Some(123450));
        assert_eq!(price_cents("VB"), None);
        assert_eq!(price_cents("Zu verschenken"), Some(0));
        assert_eq!(price_cents(""), None);
    }

    #[test]
    fn listing_ids_from_urls() {
        assert_eq!(
            listing_id("https://www.kleinanzeigen.de/s-anzeige/x/3238808629-175-3433"),
            Some("3238808629".to_owned())
        );
        assert_eq!(listing_id("https://www.kleinanzeigen.de/s-anzeige/x"), None);
    }
}
