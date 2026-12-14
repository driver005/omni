//! Search-link and attribute-filter parsing for the upstream params.
//!
//! Both forms are accepted by the reference API: `filters` as `key:value` pairs
//! (`autos.marke:bmw,autos.ez:2015-2020`) and `query` as a full kleinanzeigen.de search link, whose
//! keyword, category, location, radius, price range, sort and filters become the search input.

use url::Url;

use crate::error::AppError;

/// Hosts a link may belong to.
const HOSTS: &[&str] = &["kleinanzeigen.de", "ebay-kleinanzeigen.de"];

const SITE_SORTS: &[(&str, &str)] = &[
    ("preis", "price_asc"),
    ("preis-absteigend", "price_desc"),
    ("entfernung", "distance"),
    ("SORTING_DATE", "newest"),
    ("PRICE_AMOUNT", "price_asc"),
];

/// Everything a kleinanzeigen.de search link encodes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchLink {
    /// Keyword.
    pub query: Option<String>,
    /// Category id.
    pub category_id: Option<String>,
    /// Location id.
    pub location_id: Option<String>,
    /// Radius in kilometres.
    pub radius: Option<f64>,
    /// Minimum price.
    pub min_price: Option<f64>,
    /// Maximum price.
    pub max_price: Option<f64>,
    /// Sort token (`newest`, `price_asc`, …).
    pub sort: Option<String>,
    /// `private` or `commercial`.
    pub seller_type: Option<String>,
    /// `offer` or `wanted`.
    pub ad_type: Option<String>,
    /// Shipping filter.
    pub has_shipping: Option<bool>,
    /// Buy-now filter.
    pub buy_now_only: Option<bool>,
    /// One-based page.
    pub page: Option<u32>,
    /// Attribute filters, `(key, raw value)`.
    pub filters: Vec<(String, String)>,
}

impl SearchLink {
    fn is_empty(&self) -> bool {
        self.query.is_none()
            && self.category_id.is_none()
            && self.location_id.is_none()
            && self.radius.is_none()
            && self.min_price.is_none()
            && self.max_price.is_none()
            && self.sort.is_none()
            && self.seller_type.is_none()
            && self.ad_type.is_none()
            && self.has_shipping.is_none()
            && self.buy_now_only.is_none()
            && self.page.is_none()
            && self.filters.is_empty()
    }
}

/// Whether a value looks like a link rather than a bare id or keyword.
#[must_use]
pub fn is_link(value: &str) -> bool {
    let lower = value.to_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("//")
        || lower.starts_with("www.")
}

/// Parses a kleinanzeigen.de link, rejecting every other host.
///
/// # Errors
///
/// Returns a bad-request error for a non-Kleinanzeigen or unparsable link.
pub fn parse_link(value: &str) -> Result<Url, AppError> {
    let mut url = value.trim().to_owned();
    if url.starts_with("//") {
        url = format!("https:{url}");
    } else if !url.to_lowercase().starts_with("http://")
        && !url.to_lowercase().starts_with("https://")
    {
        url = format!("https://{url}");
    }
    let parsed = Url::parse(&url)
        .map_err(|_| AppError::BadRequest("Must be a kleinanzeigen.de link.".to_owned()))?;
    let host = parsed.host_str().unwrap_or_default().to_lowercase();
    let allowed = HOSTS
        .iter()
        .any(|known| host == *known || host.ends_with(&format!(".{known}")));
    if !allowed {
        return Err(AppError::BadRequest(
            "Must be a kleinanzeigen.de link.".to_owned(),
        ));
    }
    Ok(parsed)
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::BadRequest(message.into())
}

fn is_digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

/// Decodes `%xx` escapes (path segments).
#[must_use]
pub fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or_default();
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The trailing search code of a site path (`k0c217l3331r50+attr:…`).
struct SearchCode {
    has_keyword: bool,
    category: Option<String>,
    location: Option<String>,
    radius: Option<String>,
    suffix: String,
}

/// The trailing search code of a site path (`k0c217l3331r50`), or `None`.
fn search_code(path: &str) -> Option<SearchCode> {
    let trimmed = path.trim_end_matches('/');
    let last = trimmed.rsplit('/').next()?;
    let decoded = percent_decode(last).replace(' ', "+");
    let (code, suffix) = decoded.split_once('+').unwrap_or((decoded.as_str(), ""));
    if code.is_empty() {
        return None;
    }
    let mut rest = code;
    let has_keyword = rest.starts_with("k0");
    if has_keyword {
        rest = &rest[2..];
    }
    let mut category = None;
    let mut location = None;
    let mut radius = None;
    if let Some(after) = rest.strip_prefix('c') {
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            return None;
        }
        rest = &after[digits.len()..];
        category = Some(digits);
    }
    if let Some(after) = rest.strip_prefix('l') {
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            return None;
        }
        rest = &after[digits.len()..];
        location = Some(digits);
    }
    if let Some(after) = rest.strip_prefix('r') {
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        if digits.is_empty() {
            return None;
        }
        rest = &after[digits.len()..];
        radius = Some(digits);
    }
    if !rest.is_empty() {
        return None;
    }
    Some(SearchCode {
        has_keyword,
        category,
        location,
        radius,
        suffix: suffix.to_owned(),
    })
}

/// The category id of a site path's trailing search code (`…/c217…`).
#[must_use]
pub fn category_from_path(path: &str) -> Option<String> {
    search_code(path).and_then(|code| code.category)
}

/// The location id of a site path's trailing search code (`…/l3331…`).
#[must_use]
pub fn location_from_path(path: &str) -> Option<String> {
    search_code(path).and_then(|code| code.location)
}

/// `'autos.marke:bmw,autos.ez:2015-2020'` -> `[("autos.marke", "bmw"), ("autos.ez", "2015,2020")]`.
/// A range is `min-max` with either side optional; the site's own spelling
/// (`autos.marke_s:bmw`, `autos.ez_i:2015,2020` joined by `+`) is accepted too.
///
/// # Errors
///
/// Returns a bad-request error for a part that is not `<filter>:<value>` or a key that is not a
/// filter name.
pub fn parse_filters(value: &str) -> Result<Vec<(String, String)>, AppError> {
    let text = value.trim().replace('+', ";");
    let mut out: Vec<(String, String)> = Vec::new();
    for part in split_filter_parts(&text) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some((key, raw_value)) = part.split_once(':') else {
            return Err(invalid(format!(
                "'{part}' is not <filter>:<value> (e.g. autos.marke:bmw, autos.ez:2015-2020)."
            )));
        };
        let mut key = key.trim().to_lowercase();
        let raw_value = raw_value.trim();
        if key.is_empty() || raw_value.is_empty() {
            return Err(invalid(format!(
                "'{part}' is not <filter>:<value> (e.g. autos.marke:bmw, autos.ez:2015-2020)."
            )));
        }
        key = strip_suffix(&key);
        if !is_filter_name(&key) {
            return Err(invalid(format!(
                "'{key}' is not a filter name (see /kleinanzeigen/categories/filters)."
            )));
        }
        let value = if let Some((low, high)) = split_range(raw_value) {
            format!("{low},{high}")
        } else {
            raw_value.to_owned()
        };
        if let Some(slot) = out.iter_mut().find(|(known, _)| *known == key) {
            slot.1 = value;
        } else {
            out.push((key, value));
        }
    }
    Ok(out)
}

fn split_filter_parts(text: &str) -> Vec<&str> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut parts = Vec::new();
    let mut start = 0;
    for (position, character) in chars.iter().copied() {
        let split = match character {
            ';' => true,
            ',' => {
                let mut index = chars
                    .iter()
                    .position(|(index, _)| *index > position)
                    .unwrap_or(chars.len());
                while index < chars.len() && chars[index].1 == ' ' {
                    index += 1;
                }
                let mut end = index;
                while end < chars.len()
                    && (chars[end].1.is_alphanumeric()
                        || chars[end].1 == '_'
                        || chars[end].1 == '.')
                {
                    end += 1;
                }
                let mut colon = end;
                while colon < chars.len() && chars[colon].1 == ' ' {
                    colon += 1;
                }
                end > index && colon < chars.len() && chars[colon].1 == ':'
            }
            _ => false,
        };
        if split {
            parts.push(&text[start..position]);
            start = position + character.len_utf8();
        }
    }
    parts.push(&text[start..]);
    parts
}

fn strip_suffix(key: &str) -> String {
    let mut chars: Vec<char> = key.chars().collect();
    if chars.len() >= 3 {
        let last = chars[chars.len() - 1];
        if matches!(last, 's' | 'i' | 'd' | 'b' | 'l') && chars[chars.len() - 2] == '_' {
            chars.truncate(chars.len() - 2);
            return chars.into_iter().collect();
        }
    }
    key.to_owned()
}

fn is_filter_name(key: &str) -> bool {
    let Some((prefix, rest)) = key.split_once('.') else {
        return false;
    };
    let prefix_ok = !prefix.is_empty()
        && prefix.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        });
    let rest_ok = !rest.is_empty()
        && rest.chars().all(|character| {
            character.is_ascii_lowercase()
                || character.is_ascii_digit()
                || character == '_'
                || character == '.'
        });
    prefix_ok && rest_ok
}

fn split_range(value: &str) -> Option<(String, String)> {
    let (low, high) = value.split_once('-')?;
    let low = low.trim();
    let high = high.trim();
    if !range_bound(low) || !range_bound(high) || (low.is_empty() && high.is_empty()) {
        return None;
    }
    Some((low.to_owned(), high.to_owned()))
}

fn range_bound(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    match value.split_once('.') {
        Some((whole, fraction)) => {
            !whole.is_empty()
                && whole.bytes().all(|byte| byte.is_ascii_digit())
                && !fraction.is_empty()
                && fraction.bytes().all(|byte| byte.is_ascii_digit())
        }
        None => value.bytes().all(|byte| byte.is_ascii_digit()),
    }
}

/// A kleinanzeigen.de search link -> the search params it encodes. Both the path form
/// (`/s-autos/berlin/preis:100:500/bmw/k0c216l3331r50+autos.marke_s:bmw`) and the form-post form
/// (`/s-suchanfrage.html?keywords=…`) are read.
///
/// # Errors
///
/// Returns a bad-request error for a non-search link.
pub fn parse_search_link(value: &str) -> Result<SearchLink, AppError> {
    let parsed = parse_link(value)?;
    let pairs: Vec<(String, String)> =
        url::form_urlencoded::parse(parsed.query().unwrap_or_default().as_bytes())
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect();
    let first = |key: &str| {
        pairs
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    let mut out = SearchLink {
        query: first("keywords"),
        ..SearchLink::default()
    };
    for (source, target) in [
        ("categoryId", &mut out.category_id),
        ("locationId", &mut out.location_id),
    ] {
        if let Some(value) = first(source) {
            if is_digits(&value) {
                *target = Some(value);
            }
        }
    }
    for (source, target) in [
        ("radius", &mut out.radius),
        ("minPrice", &mut out.min_price),
        ("maxPrice", &mut out.max_price),
    ] {
        if let Some(value) = first(source) {
            if let Ok(number) = value.parse::<f64>() {
                *target = Some(number);
            }
        }
    }
    if let Some(field) = first("sortingField") {
        if let Some((_, sort)) = SITE_SORTS.iter().find(|(token, _)| *token == field) {
            out.sort = Some((*sort).to_owned());
        }
    }

    let segments: Vec<String> = parsed
        .path()
        .split('/')
        .filter(|segment| !segment.is_empty())
        .map(percent_decode)
        .collect();
    let head_ok = segments
        .first()
        .is_some_and(|segment| segment.starts_with("s-"));
    if !head_ok
        || matches!(
            segments.first().map(String::as_str),
            Some("s-anzeige" | "s-bestandsliste.html")
        )
    {
        if !out.is_empty() {
            return Ok(out);
        }
        return Err(invalid(
            "Not a search link (expected …/s-<…>/k0… or …/s-suchanfrage.html?keywords=…).",
        ));
    }
    let code = search_code(parsed.path());
    let mut body = if code.is_some() {
        segments[..segments.len() - 1].to_vec()
    } else {
        segments.clone()
    };
    if let Some(segment) = body.first_mut() {
        if let Some(stripped) = segment.strip_prefix("s-") {
            *segment = stripped.to_owned();
        }
    }
    if let Some(code) = code {
        if let Some(category_id) = code.category {
            out.category_id = Some(category_id);
        }
        if let Some(location_id) = code.location {
            out.location_id = Some(location_id);
        }
        if let Some(radius) = code.radius.and_then(|radius| radius.parse::<f64>().ok()) {
            out.radius = Some(radius);
        }
        if !code.suffix.is_empty() {
            let filters: Vec<(String, String)> = parse_filters(&code.suffix)?
                .into_iter()
                .filter(|(key, _)| !key.starts_with("global."))
                .collect();
            if !filters.is_empty() {
                out.filters = filters;
            }
        }
        let plain: Vec<&String> = body
            .iter()
            .filter(|segment| !segment.contains(':'))
            .collect();
        if code.has_keyword {
            if let Some(last) = plain.last() {
                out.query = Some(last.replace('-', " ").trim().to_owned());
            }
        }
    }
    for segment in &body {
        let Some((key, value)) = segment.split_once(':') else {
            continue;
        };
        match key {
            "seite" if is_digits(value) => {
                out.page = value.parse::<u32>().ok();
            }
            "preis" => {
                let (low, high) = value.split_once(':').unwrap_or((value, ""));
                if is_digits(low) {
                    out.min_price = low.parse::<f64>().ok();
                }
                if is_digits(high) {
                    out.max_price = high.parse::<f64>().ok();
                }
            }
            "sortierung" => {
                if let Some((_, sort)) = SITE_SORTS.iter().find(|(token, _)| *token == value) {
                    out.sort = Some((*sort).to_owned());
                }
            }
            "anbieter" => match value {
                "privat" => out.seller_type = Some("private".to_owned()),
                "gewerblich" => out.seller_type = Some("commercial".to_owned()),
                _ => {}
            },
            "anzeige" => match value {
                "angebote" => out.ad_type = Some("offer".to_owned()),
                "gesuche" => out.ad_type = Some("wanted".to_owned()),
                _ => {}
            },
            "versand" if value == "ja" => out.has_shipping = Some(true),
            "direktkaufen" if value == "aktiv" => out.buy_now_only = Some(true),
            _ => {}
        }
    }
    if out.is_empty() {
        return Err(invalid(
            "That link carries no search (no keyword, category, location or filter).",
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{parse_filters, parse_search_link, SearchLink};

    #[test]
    fn parses_filters_with_ranges_and_site_suffixes() {
        assert_eq!(
            parse_filters("autos.marke:bmw,autos.ez:2015-2020, autos.navi:true").expect("filters"),
            vec![
                ("autos.marke".to_owned(), "bmw".to_owned()),
                ("autos.ez".to_owned(), "2015,2020".to_owned()),
                ("autos.navi".to_owned(), "true".to_owned()),
            ]
        );
        assert_eq!(
            parse_filters("autos.km:-100000").expect("open range"),
            vec![("autos.km".to_owned(), ",100000".to_owned())]
        );
        assert_eq!(
            parse_filters("autos.marke_s:bmw+autos.ez_i:2015,2020").expect("site spelling"),
            vec![
                ("autos.marke".to_owned(), "bmw".to_owned()),
                ("autos.ez".to_owned(), "2015,2020".to_owned()),
            ]
        );
        assert!(parse_filters("bmw").is_err());
        assert!(parse_filters("marke:bmw").is_err());
        assert!(parse_filters("autos.marke:").is_err());
    }

    #[test]
    fn parses_search_links() {
        let link =
            "https://www.kleinanzeigen.de/s-autos/berlin/preis:5000:20000/anbieter:privat/bmw/\
                    k0c216l3331r50+autos.marke_s:bmw+autos.ez_i:2015%2C2020";
        assert_eq!(
            parse_search_link(link).expect("path form"),
            SearchLink {
                query: Some("bmw".to_owned()),
                category_id: Some("216".to_owned()),
                location_id: Some("3331".to_owned()),
                radius: Some(50.0),
                min_price: Some(5000.0),
                max_price: Some(20000.0),
                seller_type: Some("private".to_owned()),
                filters: vec![
                    ("autos.marke".to_owned(), "bmw".to_owned()),
                    ("autos.ez".to_owned(), "2015,2020".to_owned()),
                ],
                ..SearchLink::default()
            }
        );
        assert_eq!(
            parse_search_link("https://www.kleinanzeigen.de/s-fahrrad-24-zoll/k0")
                .expect("keyword"),
            SearchLink {
                query: Some("fahrrad 24 zoll".to_owned()),
                ..SearchLink::default()
            }
        );
        assert_eq!(
            parse_search_link(
                "https://www.kleinanzeigen.de/s-suchanfrage.html?keywords=sofa&categoryId=88\
                 &locationId=3331&radius=10&minPrice=5&maxPrice=50"
            )
            .expect("form post"),
            SearchLink {
                query: Some("sofa".to_owned()),
                category_id: Some("88".to_owned()),
                location_id: Some("3331".to_owned()),
                radius: Some(10.0),
                min_price: Some(5.0),
                max_price: Some(50.0),
                ..SearchLink::default()
            }
        );
        assert!(parse_search_link("https://www.ebay.de/sch/x").is_err());
    }
}
