//! Reference parsing for the upstream params: ONE param per input, each accepting a bare id OR a
//! kleinanzeigen.de link.
//!
//! ```text
//! listing    3439651996 | …/s-anzeige/<slug>/3439651996-217-3377
//! seller     133032271 | …/s-bestandsliste.html?userId=133032271
//! store      202135 | holz--naturstein | …/pro/<slug>
//! category   217 | Fahrräder & Zubehör | Fahrraeder | any category / search link (…/c217…)
//! location   Berlin | 10115 | id:3331 | l3331 | any search link (…l3331…)
//! query      free text | a search link — its keyword, category, location, radius, price range and
//!            filters are read from the link
//! ```
//!
//! Every resolver returns the reference module's user-facing message on failure.

use crate::error::AppError;

use super::links::{self, SearchLink};

/// A `query` param: keywords, or a search link whose params are the starting point.
#[derive(Debug, Clone, PartialEq)]
pub enum QueryRef {
    /// Free-text keywords.
    Keywords(String),
    /// A parsed search link.
    Link(Box<SearchLink>),
}

/// A `category` param: an id, or a name matched against the category tree later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CategoryRef {
    /// Category id.
    Id(String),
    /// Category name or slug.
    Name(String),
}

/// A `location` param: an id, a five-digit postal code, or a name to look up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocationRef {
    /// Explicit location id.
    Id(String),
    /// Five-digit postal code.
    PostalCode(String),
    /// City or district name to look up.
    Name(String),
}

/// A `store` param: an id, or a slug matched against the store lookup later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreRef {
    /// Store id.
    Id(String),
    /// Store slug (`…/pro/<slug>`).
    Slug(String),
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::BadRequest(message.into())
}

fn is_digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn query_pair(url: &url::Url, key: &str) -> Option<String> {
    url.query_pairs()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.into_owned())
}

/// Resolves a listing reference to its id.
///
/// # Errors
///
/// Returns a bad-request error when neither form yields an id.
pub fn listing(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if is_digits(value) {
        return Ok(value.to_owned());
    }
    if links::is_link(value) {
        let parsed = links::parse_link(value)?;
        let path = parsed.path();
        if let Some(index) = path.find("/s-anzeige/") {
            let tail = path[index + "/s-anzeige/".len()..].trim_end_matches('/');
            let segment = tail.split('/').next_back().unwrap_or_default();
            let id = segment.split('-').next().unwrap_or_default();
            if is_digits(id) {
                return Ok(id.to_owned());
            }
        }
        if let Some(ad_id) = query_pair(&parsed, "adId") {
            if is_digits(&ad_id) {
                return Ok(ad_id);
            }
        }
        return Err(invalid(
            "Not a listing link (expected …/s-anzeige/<title>/<id>-…).",
        ));
    }
    Err(invalid(
        "Must be a listing id (digits) or a kleinanzeigen.de listing link.",
    ))
}

/// Resolves a seller reference to its user id.
///
/// # Errors
///
/// Returns a bad-request error when no user id can be extracted.
pub fn seller(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    if is_digits(value) {
        return Ok(value.to_owned());
    }
    if links::is_link(value) {
        let parsed = links::parse_link(value)?;
        if let Some(user_id) = query_pair(&parsed, "userId") {
            if is_digits(&user_id) {
                return Ok(user_id);
            }
        }
        return Err(invalid(
            "Not a seller link (expected …/s-bestandsliste.html?userId=<id>). For a /pro/ store page use the stores endpoints.",
        ));
    }
    Err(invalid(
        "Must be a seller (user) id or a kleinanzeigen.de seller link.",
    ))
}

/// Resolves a store reference to an id or a slug.
///
/// # Errors
///
/// Returns a bad-request error for an empty or unusable value.
pub fn store(value: &str) -> Result<StoreRef, AppError> {
    let value = value.trim();
    if is_digits(value) {
        return Ok(StoreRef::Id(value.to_owned()));
    }
    if links::is_link(value) {
        let parsed = links::parse_link(value)?;
        if let Some(index) = parsed.path().find("/pro/") {
            let slug = parsed.path()[index + "/pro/".len()..]
                .split(['/', '?', '#'])
                .next()
                .unwrap_or_default();
            if !slug.is_empty() {
                return Ok(StoreRef::Slug(links::percent_decode(slug)));
            }
        }
        return Err(invalid("Not a store link (expected …/pro/<store-name>)."));
    }
    if !value.is_empty()
        && value
            .chars()
            .all(|character| character.is_alphanumeric() || matches!(character, '.' | '-' | '_'))
    {
        return Ok(StoreRef::Slug(value.to_owned()));
    }
    Err(invalid(
        "Must be a store id, a store slug or a kleinanzeigen.de/pro/ link.",
    ))
}

/// Resolves a category reference to an id or a name.
///
/// # Errors
///
/// Returns a bad-request error for a link that carries no category.
pub fn category(value: &str) -> Result<CategoryRef, AppError> {
    let value = value.trim();
    if is_digits(value) {
        return Ok(CategoryRef::Id(value.to_owned()));
    }
    if links::is_link(value) {
        let parsed = links::parse_link(value)?;
        if let Some(id) = links::category_from_path(parsed.path()) {
            return Ok(CategoryRef::Id(id));
        }
        if let Some(id) = query_pair(&parsed, "categoryId") {
            if is_digits(&id) {
                return Ok(CategoryRef::Id(id));
            }
        }
        return Err(invalid("That link carries no category (expected …/c<id>)."));
    }
    Ok(CategoryRef::Name(value.to_owned()))
}

/// Resolves a location reference to an id, postal code or name.
///
/// # Errors
///
/// Returns a bad-request error for a link that carries no location.
pub fn location(value: &str) -> Result<LocationRef, AppError> {
    let value = value.trim();
    let lower = value.to_lowercase();
    if let Some(rest) = lower.strip_prefix("id:") {
        if is_digits(rest) {
            return Ok(LocationRef::Id(rest.to_owned()));
        }
    }
    if let Some(rest) = lower.strip_prefix('l') {
        if is_digits(rest) {
            return Ok(LocationRef::Id(rest.to_owned()));
        }
    }
    if value.len() == 5 && is_digits(value) {
        return Ok(LocationRef::PostalCode(value.to_owned()));
    }
    if is_digits(value) {
        return Ok(LocationRef::Id(value.to_owned()));
    }
    if links::is_link(value) {
        let parsed = links::parse_link(value)?;
        if let Some(id) = links::location_from_path(parsed.path()) {
            return Ok(LocationRef::Id(id));
        }
        if let Some(id) = query_pair(&parsed, "locationId") {
            if is_digits(&id) {
                return Ok(LocationRef::Id(id));
            }
        }
        return Err(invalid("That link carries no location (expected …/l<id>)."));
    }
    Ok(LocationRef::Name(value.to_owned()))
}

/// Resolves a `query` param: collapsed keywords, or the params a search link encodes.
///
/// # Errors
///
/// Returns a bad-request error when a link carries no search.
pub fn query(value: &str) -> Result<QueryRef, AppError> {
    let collapsed = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if links::is_link(&collapsed) {
        return Ok(QueryRef::Link(Box::new(links::parse_search_link(
            &collapsed,
        )?)));
    }
    Ok(QueryRef::Keywords(collapsed))
}

#[cfg(test)]
mod tests {
    use super::{
        category, listing, location, query, seller, store, CategoryRef, LocationRef, QueryRef,
        StoreRef,
    };

    #[test]
    fn resolves_listing_seller_store_refs() {
        assert_eq!(listing("3439651996").expect("id"), "3439651996");
        assert_eq!(
            listing("https://www.kleinanzeigen.de/s-anzeige/fahrrad-abo/3439651996-217-3377")
                .expect("link"),
            "3439651996"
        );
        assert_eq!(
            listing("https://www.kleinanzeigen.de/s-anzeige/3439651996").expect("short link"),
            "3439651996"
        );
        assert_eq!(
            seller("https://www.kleinanzeigen.de/s-bestandsliste.html?userId=133032271")
                .expect("seller link"),
            "133032271"
        );
        assert_eq!(
            store("202135").expect("id"),
            StoreRef::Id("202135".to_owned())
        );
        assert_eq!(
            store("hol-z--naturstein").expect("slug"),
            StoreRef::Slug("hol-z--naturstein".to_owned())
        );
        assert!(listing("abc").is_err());
        assert!(listing("https://www.ebay.de/itm/1").is_err());
        assert!(seller("https://www.kleinanzeigen.de/pro/x").is_err());
    }

    #[test]
    fn resolves_category_and_location_refs() {
        assert_eq!(
            category("217").expect("id"),
            CategoryRef::Id("217".to_owned())
        );
        assert_eq!(
            category("Fahrräder & Zubehör").expect("name"),
            CategoryRef::Name("Fahrräder & Zubehör".to_owned())
        );
        assert_eq!(
            category("https://www.kleinanzeigen.de/s-fahrraeder/berlin/c217l3331").expect("link"),
            CategoryRef::Id("217".to_owned())
        );
        assert_eq!(
            location("Berlin").expect("name"),
            LocationRef::Name("Berlin".to_owned())
        );
        assert_eq!(
            location("10115").expect("postal"),
            LocationRef::PostalCode("10115".to_owned())
        );
        assert_eq!(
            location("id:16777").expect("id"),
            LocationRef::Id("16777".to_owned())
        );
        assert_eq!(
            location("l3331").expect("short id"),
            LocationRef::Id("3331".to_owned())
        );
        assert_eq!(
            location("929").expect("digits"),
            LocationRef::Id("929".to_owned())
        );
        assert_eq!(
            location("https://www.kleinanzeigen.de/s-berlin/fahrrad/k0l3331").expect("link"),
            LocationRef::Id("3331".to_owned())
        );
    }

    #[test]
    fn resolves_queries() {
        assert_eq!(
            query("  iphone   15 ").expect("keywords"),
            QueryRef::Keywords("iphone 15".to_owned())
        );
        assert!(matches!(
            query("https://www.kleinanzeigen.de/s-fahrrad-24-zoll/k0").expect("link"),
            QueryRef::Link(_)
        ));
    }
}
