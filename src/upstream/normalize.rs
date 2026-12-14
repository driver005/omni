//! Raw app-API JSON -> the public upstream shapes.
//!
//! The app API serialises JAXB objects: every element may arrive wrapped as
//! `{"name", "declaredType", "scope", "value": {...}}`, scalars as `{"value": x}`, namespaced keys
//! as `"{http://…/ad/v1}ad"`, booleans and numbers as strings, and absent fields as `{}`. [`unwrap`]
//! flattens all of that first; every parser below then reads the flattened object.
//!
//! This mirrors the reference `kleinanzeigen/parsers.py` field for field.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use chrono::{DateTime, Utc};
use scraper::{Html, Selector};
use serde_json::{json, Map, Value};

/// Site root, used for links the parsers build themselves.
pub const SITE: &str = "https://www.kleinanzeigen.de";

/// Largest image rendition the site serves (XXL).
const IMAGE_RULE_LARGE: &str = "57";
/// Teaser rendition.
const IMAGE_RULE_THUMB: &str = "2";
/// Seller/company logo rendition.
const USER_IMAGE_RULE: &str = "57";

const PRICE_TYPES: &[(&str, &str)] = &[
    ("SPECIFIED_AMOUNT", "fixed"),
    ("PLEASE_CONTACT", "negotiable"),
    ("FREE", "free"),
];

const AD_TYPES: &[(&str, &str)] = &[("OFFERED", "offer"), ("WANTED", "wanted")];

const PROMOTIONS: &[(&str, &str)] = &[
    ("TOPAD", "top_ad"),
    ("HIGHLIGHT", "highlight"),
    ("HP_GALLERY", "gallery"),
    ("PRIORITY_AD", "priority"),
    ("AD_MULTI_BUMP_UP", "bump_up"),
];

const CARRIERS: &[(&str, &str)] = &[("DHL", "DHL"), ("HERMES", "Hermes")];

const ATTRIBUTE_TYPES: &[(&str, &str)] = &[
    ("ENUM", "choice"),
    ("BOOLEAN", "boolean"),
    ("LONG", "number"),
    ("DECIMAL", "number"),
    ("DATE", "date"),
    ("STRING", "text"),
];

/// Listing link for an id.
#[must_use]
pub fn listing_link(id: &str) -> String {
    format!("{SITE}/s-anzeige/{id}")
}

/// Seller inventory link for a user id.
#[must_use]
pub fn seller_link(id: &str) -> String {
    format!("{SITE}/s-bestandsliste.html?userId={id}")
}

/// Store link for a slug.
#[must_use]
pub fn store_link(slug: Option<&str>) -> Option<String> {
    slug.map(|slug| format!("{SITE}/pro/{slug}"))
}

/// Category link for an id.
#[must_use]
pub fn category_link(id: &str) -> String {
    format!("{SITE}/s-kategorie/c{id}")
}

/// Location link for an id.
#[must_use]
pub fn location_link(id: &str) -> String {
    format!("{SITE}/s-ort/l{id}")
}

fn empty_map() -> &'static Map<String, Value> {
    static EMPTY: OnceLock<Map<String, Value>> = OnceLock::new();
    EMPTY.get_or_init(Map::new)
}

/// The object view of `value`; anything else behaves like `{}`.
#[must_use]
pub fn obj(value: &Value) -> &Map<String, Value> {
    match value.as_object() {
        Some(map) => map,
        None => empty_map(),
    }
}

/// Child value of a JSON object, `null` when absent.
#[must_use]
pub fn field<'a>(value: &'a Value, key: &str) -> &'a Value {
    value.get(key).unwrap_or(&Value::Null)
}

/// Child value of an already-object map, `null` when absent.
#[must_use]
pub fn field_map<'a>(map: &'a Map<String, Value>, key: &str) -> &'a Value {
    map.get(key).unwrap_or(&Value::Null)
}

// ---- primitives -----------------------------------------------------------------------------

/// Flattens the JAXB JSON: wrapper objects -> their value, `{"value": x}` -> x, and
/// `"{namespace}key"` -> `"key"`.
#[must_use]
pub fn unwrap(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            if map.contains_key("declaredType") && map.contains_key("value") {
                return unwrap(field_map(map, "value"));
            }
            if map.len() == 1 {
                if let Some(inner) = map.get("value") {
                    return unwrap(inner);
                }
            }
            let mut out = Map::new();
            for (key, item) in map {
                out.insert(short_key(key), unwrap(item));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.iter().map(unwrap).collect()),
        other => other.clone(),
    }
}

fn short_key(key: &str) -> String {
    key.rsplit('}').next().unwrap_or(key).to_owned()
}

/// Non-empty stripped string, else `None` (`{}`, `""` and `null` are all "absent").
#[must_use]
pub fn text(value: &Value) -> Option<String> {
    match value {
        Value::Bool(_) | Value::Null => None,
        Value::Number(number) => Some(number_text(number)),
        Value::String(raw) => {
            let decoded = if raw.contains('&') {
                unescape_html(raw)
            } else {
                raw.clone()
            };
            let trimmed = decoded.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_owned())
            }
        }
        Value::Array(_) | Value::Object(_) => None,
    }
}

fn number_text(number: &serde_json::Number) -> String {
    if let Some(value) = number.as_i64() {
        return value.to_string();
    }
    if let Some(value) = number.as_u64() {
        return value.to_string();
    }
    match number.as_f64() {
        Some(value) if value.fract() == 0.0 && value.abs() < 1e16 => format!("{value:.1}"),
        Some(value) => value.to_string(),
        None => number.to_string(),
    }
}

/// `int` when whole, `float` otherwise, `None` when absent / not numeric.
#[must_use]
pub fn number(value: &Value) -> Option<f64> {
    let parsed = match value {
        Value::Bool(_) | Value::Null => return None,
        Value::Number(number) => number.as_f64()?,
        Value::String(raw) => raw.trim().replace(',', ".").parse::<f64>().ok()?,
        Value::Array(_) | Value::Object(_) => return None,
    };
    parsed.is_finite().then_some(parsed)
}

/// [`number`] as a JSON value: whole numbers stay integers.
#[must_use]
pub fn number_value(value: &Value) -> Option<Value> {
    let parsed = number(value)?;
    Some(if parsed.fract() == 0.0 && parsed.abs() < 9.0e18 {
        Value::from(parsed as i64)
    } else {
        Value::from(parsed)
    })
}

/// Truncating integer view of [`number`].
#[must_use]
pub fn integer(value: &Value) -> Option<i64> {
    number(value).map(|parsed| parsed as i64)
}

/// JAXB boolean: `true/1/ja` and `false/0/nein` (case-insensitive), else `None`.
#[must_use]
pub fn boolean(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(value) => Some(*value),
        Value::String(raw) => {
            let low = raw.trim().to_lowercase();
            match low.as_str() {
                "true" | "1" | "ja" => Some(true),
                "false" | "0" | "nein" => Some(false),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A JAXB list field: list -> list, one object -> `[object]`, absent -> `[]`.
#[must_use]
pub fn as_list(value: &Value) -> Vec<Value> {
    match value {
        Value::Array(items) => items.clone(),
        Value::Object(map) if !map.is_empty() => vec![value.clone()],
        _ => Vec::new(),
    }
}

/// `2026-10-05T11:48:12.000+0200` -> `2026-10-05T09:48:12Z`.
#[must_use]
pub fn iso_utc(value: &Value) -> Option<String> {
    let raw = text(value)?;
    for format in ["%Y-%m-%dT%H:%M:%S%.f%z", "%Y-%m-%dT%H:%M:%S%z"] {
        if let Ok(parsed) = DateTime::parse_from_str(&raw, format) {
            return Some(
                parsed
                    .with_timezone(&Utc)
                    .format("%Y-%m-%dT%H:%M:%SZ")
                    .to_string(),
            );
        }
    }
    None
}

/// `2026-04-07`, `2026-04-07T…` -> `2026-04-07` (the calendar date as written).
#[must_use]
pub fn iso_day(value: &Value) -> Option<String> {
    let raw = value.as_str()?.trim();
    let bytes = raw.as_bytes();
    if bytes.len() >= 10
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(u8::is_ascii_digit)
    {
        return Some(raw[..10].to_owned());
    }
    None
}

/// Description / imprint markup -> text: `<br>` and block ends become newlines, `<li>` becomes a
/// bullet, other tags go, entities (`&#x2F;`) are decoded.
#[must_use]
pub fn plain_text(value: &Value) -> Option<String> {
    let raw = match value {
        Value::String(raw) => raw.trim().to_owned(),
        other => text(other)?,
    };
    if raw.is_empty() {
        return None;
    }
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '<' {
            if let Some(offset) = chars[index + 1..].iter().position(|c| *c == '>') {
                let tag: String = chars[index + 1..index + 1 + offset].iter().collect();
                out.push_str(&tag_break(&tag));
                index += offset + 2;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    let decoded = unescape_html(&out);
    let decoded = decoded.replace("\r\n", "\n").replace('\r', "\n");
    let mut cleaned = String::with_capacity(decoded.len());
    let mut pending = String::new();
    for character in decoded.chars() {
        match character {
            ' ' | '\t' => pending.push(character),
            '\n' => {
                pending.clear();
                cleaned.push('\n');
            }
            other => {
                cleaned.push_str(&pending);
                pending.clear();
                cleaned.push(other);
            }
        }
    }
    let mut out = String::with_capacity(cleaned.len());
    let mut blank = 0;
    for character in cleaned.chars() {
        if character == '\n' {
            blank += 1;
            if blank > 2 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push(character);
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// What a tag contributes to [`plain_text`].
fn tag_break(tag: &str) -> String {
    let lower = tag.trim().to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("br") {
        if rest.trim_start().trim_start_matches('/').trim().is_empty() {
            return "\n".to_owned();
        }
        return String::new();
    }
    if let Some(name) = lower.strip_prefix('/') {
        let name = name.trim();
        let heading =
            name.len() == 2 && name.starts_with('h') && name.as_bytes()[1].is_ascii_digit();
        if matches!(name, "p" | "li" | "div" | "ul" | "ol") || heading {
            return "\n".to_owned();
        }
        return String::new();
    }
    if lower == "li" || lower.starts_with("li ") || lower.starts_with("li\t") {
        return "• ".to_owned();
    }
    String::new()
}

/// Any rendition link of an image -> the rendition `rule` of it.
#[must_use]
pub fn image_link(value: &Value, rule: &str) -> Option<String> {
    let href = text(value)?;
    let replacement = format!("$_{rule}.");
    let chars: Vec<char> = href.chars().collect();
    let mut out = String::with_capacity(href.len());
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '$' && chars.get(index + 1) == Some(&'_') {
            let mut end = index + 2;
            let mut digits = false;
            while end < chars.len() && chars[end].is_ascii_digit() {
                digits = true;
                end += 1;
            }
            let image_id = !digits
                && chars[index + 2..].starts_with(&['{', 'i', 'm', 'a', 'g', 'e', 'I', 'd', '}']);
            if image_id {
                end = index + 2 + "{imageId}".len();
            }
            if (digits || image_id) && chars.get(end) == Some(&'.') {
                out.push_str(&replacement);
                index = end + 1;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    Some(out)
}

/// The literal renditions of one `link` array, in document order.
fn link_pairs(value: &Value) -> Vec<(Option<String>, Option<String>)> {
    as_list(value)
        .iter()
        .map(|link| (text(field(link, "rel")), text(field(link, "href"))))
        .collect()
}

fn link_by_rel(pairs: &[(Option<String>, Option<String>)], rel: &str) -> Option<String> {
    pairs
        .iter()
        .find(|(name, _)| name.as_deref() == Some(rel))
        .and_then(|(_, href)| href.clone())
}

// ---- listing --------------------------------------------------------------------------------

/// One ad (search row or detail) -> the public listing. Detail-only fields (seller name / rating,
/// phone, edit date, legal notice) are `null` on search rows.
#[must_use]
pub fn listing(raw: &Value) -> Option<Value> {
    let unwrapped = unwrap(raw);
    let inner = field(&unwrapped, "ad");
    let ad = if obj(inner).is_empty() {
        &unwrapped
    } else {
        inner
    };
    let listing_id = text(field(ad, "id"))?;
    let pictures = images(ad);
    let promotions = promotions(ad);
    let virtual_tours = medias(ad);
    let documents = documents(ad);
    let links = link_pairs(field(ad, "link"));
    let link =
        link_by_rel(&links, "self-public-website").unwrap_or_else(|| listing_link(&listing_id));
    let options = obj(field(ad, "displayoptions"));
    Some(json!({
        "id": listing_id,
        "title": text(field(ad, "title")),
        "link": link,
        "description": plain_text(field(ad, "description")),
        "type": mapped(field(ad, "ad-type"), AD_TYPES),
        "status": lower_opt(text(field(ad, "ad-status"))),
        "is_buy_now": boolean(field_map(obj(field(ad, "buy-now")), "selected")),
        "accepts_offers": boolean(field_map(options, "offer-allowed")),
        "has_secure_payment": boolean(field_map(options, "secure-payment-possible")),
        "is_top_ad": promotions.iter().any(|promotion| promotion == "top_ad"),
        "views": Value::Null,
        "image_count": pictures.len(),
        "price": price(ad),
        "category": category(field(ad, "category")),
        "location": location(ad),
        "shipping": shipping(ad),
        "seller": listing_seller(ad),
        "attributes": attributes(ad),
        "images": pictures,
        "virtual_tours": virtual_tours,
        "documents": documents,
        "promotions": promotions,
        "legal_notice": plain_text(field(ad, "imprint")),
        "posted_at": iso_utc(field(ad, "start-date-time")),
        "updated_at": iso_utc(field(ad, "last-user-edit-date")),
    }))
}

fn mapped(value: &Value, table: &[(&str, &str)]) -> Option<String> {
    let raw = text(value)?;
    table
        .iter()
        .find(|(token, _)| *token == raw)
        .map(|(_, name)| (*name).to_owned())
}

fn lower_opt(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.to_lowercase())
        .filter(|text| !text.is_empty())
}

/// Price block, `None` when the ad carries neither an amount nor a reduction.
#[must_use]
pub fn price(ad: &Value) -> Option<Value> {
    let raw = obj(field(ad, "price"));
    let reduction = obj(field(ad, "price-reduction"));
    let kind = mapped(field_map(raw, "price-type"), PRICE_TYPES);
    let mut amount = number(field_map(raw, "amount"));
    let original = number(field_map(reduction, "starting-price-in-euro"));
    if raw.is_empty() && original.is_none() {
        return None;
    }
    if amount.is_none() && kind.as_deref() == Some("free") {
        amount = Some(0.0);
    }
    let currency = field_map(raw, "currency-iso-code");
    let currency = if currency.is_object() {
        text(field_map(obj(currency), "value"))
    } else {
        text(currency)
    };
    let is_reduced = match (original, amount) {
        (Some(original), Some(amount)) => original > amount,
        _ => false,
    };
    Some(json!({
        "amount": amount.map(whole_or_float),
        "currency": currency.unwrap_or_else(|| "EUR".to_owned()),
        "type": kind,
        "is_negotiable": kind.as_deref().map(|kind| kind == "negotiable"),
        "is_free": kind.as_deref().map(|kind| kind == "free"),
        "original_amount": original.map(whole_or_float),
        "is_reduced": is_reduced,
    }))
}

fn whole_or_float(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9.0e18 {
        Value::from(value as i64)
    } else {
        Value::from(value)
    }
}

/// `{link, thumbnail_link}` for every picture of the ad.
#[must_use]
pub fn images(ad: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    for picture in as_list(field_map(obj(field(ad, "pictures")), "picture")) {
        let links = link_pairs(field(&picture, "link"));
        let base = link_by_rel(&links, "canonicalUrl")
            .or_else(|| link_by_rel(&links, "XXL"))
            .or_else(|| link_by_rel(&links, "large"))
            .or_else(|| links.iter().find_map(|(_, href)| href.clone()));
        if let Some(base) = base {
            if let Some(link) = image_link(&Value::String(base.clone()), IMAGE_RULE_LARGE) {
                out.push(json!({
                    "link": link,
                    "thumbnail_link": image_link(&Value::String(base), IMAGE_RULE_THUMB),
                }));
            }
        }
    }
    out
}

/// `[...virtual tours]`: media links of the ad.
#[must_use]
pub fn medias(ad: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    for item in as_list(field_map(obj(field(ad, "medias")), "media")) {
        let link = obj(field(&item, "media-link"));
        if text(field_map(link, "href")).is_some() {
            out.push(json!({
                "title": text(field(&item, "title")),
                "link": text(field_map(link, "href")),
                "type": text(field_map(link, "type")),
            }));
        }
    }
    out
}

/// `[...documents]`: attached documents of the ad.
#[must_use]
pub fn documents(ad: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    for doc in as_list(field_map(obj(field(ad, "documents")), "document")) {
        let links = link_pairs(field(&doc, "link"));
        let link = text(field(&doc, "href"))
            .or_else(|| text(field(&doc, "url")))
            .or_else(|| links.iter().find_map(|(_, href)| href.clone()));
        if let Some(link) = link {
            out.push(json!({
                "title": text(field(&doc, "title")).or_else(|| text(field(&doc, "name"))),
                "link": link,
            }));
        }
    }
    out
}

/// Active promotion names, mapped to the public tokens.
#[must_use]
pub fn promotions(ad: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for feature in as_list(field_map(
        obj(field(ad, "features-active")),
        "feature-active",
    )) {
        if let Some(name) = text(field(&feature, "name")) {
            out.push(
                PROMOTIONS
                    .iter()
                    .find(|(token, _)| *token == name)
                    .map_or_else(|| name.to_lowercase(), |(_, mapped)| (*mapped).to_owned()),
            );
        }
    }
    out
}

/// `[{key, name, value, raw_value, unit}]` — `value` is typed (number / boolean / the site's
/// label), `raw_value` is the token the `filters` search param takes.
#[must_use]
pub fn attributes(ad: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    for attr in as_list(field_map(obj(field(ad, "attributes")), "attribute")) {
        let Some(key) = text(field(&attr, "name")) else {
            continue;
        };
        let kind = text(field(&attr, "type")).unwrap_or_default();
        let mut values: Vec<(Value, Option<String>)> = Vec::new();
        for item in as_list(field(&attr, "value")) {
            let (raw, label) = if item.is_object() {
                (
                    text(field(&item, "value")),
                    text(field(&item, "localized-label")),
                )
            } else {
                (text(&item), None)
            };
            if raw.is_none() && label.is_none() {
                continue;
            }
            values.push((
                attribute_value(&kind, raw.as_deref(), label.as_deref()),
                raw,
            ));
        }
        if values.is_empty() {
            continue;
        }
        let multi = values.len() > 1;
        let value = if multi {
            Value::Array(values.iter().map(|(value, _)| value.clone()).collect())
        } else {
            values[0].0.clone()
        };
        let raw_value = if multi {
            Value::Array(
                values
                    .iter()
                    .map(|(_, raw)| raw.clone().map_or(Value::Null, Value::String))
                    .collect(),
            )
        } else {
            values[0].1.clone().map_or(Value::Null, Value::String)
        };
        out.push(json!({
            "key": key,
            "name": text(field(&attr, "localized-label")),
            "value": value,
            "raw_value": raw_value,
            "unit": text(field(&attr, "unit")),
        }));
    }
    out
}

fn attribute_value(kind: &str, raw: Option<&str>, label: Option<&str>) -> Value {
    match kind {
        "BOOLEAN" => {
            let value = raw.map_or(Value::Null, |raw| Value::String(raw.to_owned()));
            boolean(&value).map_or(Value::Null, Value::Bool)
        }
        "LONG" | "DECIMAL" => {
            let value = raw.map_or(Value::Null, |raw| Value::String(raw.to_owned()));
            number(&value).map_or_else(
                || label.map_or(Value::Null, |label| Value::String(label.to_owned())),
                whole_or_float,
            )
        }
        "DATE" => raw.map_or(Value::Null, |raw| Value::String(raw.to_owned())),
        _ => label
            .or(raw)
            .map_or(Value::Null, |value| Value::String(value.to_owned())),
    }
}

/// Address / city of the ad.
#[must_use]
pub fn location(ad: &Value) -> Option<Value> {
    let address = obj(field(ad, "ad-address"));
    let rows = as_list(field_map(obj(field(ad, "locations")), "location"));
    let loc = match rows.first() {
        Some(row) => obj(row),
        None => empty_map(),
    };
    if address.is_empty() && loc.is_empty() {
        return None;
    }
    let regions = as_list(field_map(obj(field_map(loc, "regions")), "region"));
    let (latitude, longitude) = if address.is_empty() {
        (
            number(field_map(loc, "latitude")),
            number(field_map(loc, "longitude")),
        )
    } else {
        (
            number(field_map(address, "latitude")),
            number(field_map(address, "longitude")),
        )
    };
    Some(json!({
        "id": text(field_map(loc, "id")),
        "name": text(field_map(loc, "localized-name")),
        "postal_code": text(field_map(address, "zip-code"))
            .or_else(|| postal_code(field_map(loc, "id-name"))),
        "locality": text(field_map(address, "state")),
        "state": regions.first().and_then(|region| text(field(region, "localized-name"))),
        "street": text(field_map(address, "street")),
        "latitude": latitude.map(whole_or_float),
        "longitude": longitude.map(whole_or_float),
    }))
}

/// `{id, name, slug, parent_id}` of the ad's category.
#[must_use]
pub fn category(raw: &Value) -> Option<Value> {
    let raw = obj(raw);
    let id = text(field_map(raw, "id"))?;
    Some(json!({
        "id": id,
        "name": text(field_map(raw, "localized-name")),
        "slug": text(field_map(raw, "id-name")),
        "parent_id": text(field_map(raw, "parent-id")),
    }))
}

/// `{is_available, carriers}`. Search rows carry no shipping attribute, so there the answer comes
/// from the carrier options and the site's "Versand möglich" chip.
#[must_use]
pub fn shipping(ad: &Value) -> Value {
    let options = as_list(field_map(
        obj(field(ad, "shipping-options")),
        "shipping-option",
    ));
    let mut carriers: Vec<String> = Vec::new();
    for option in options {
        let Some(option) = text(field(&option, "id")) else {
            continue;
        };
        let head = option.split('_').next().unwrap_or_default();
        let carrier = CARRIERS
            .iter()
            .find(|(token, _)| token.eq_ignore_ascii_case(head))
            .map_or_else(|| title_case(head), |(_, name)| (*name).to_owned());
        if !carriers.iter().any(|known| known == &carrier) {
            carriers.push(carrier);
        }
    }
    let mut available = if carriers.is_empty() {
        None
    } else {
        Some(true)
    };
    if available.is_none() {
        for attr in as_list(field_map(obj(field(ad, "attributes")), "attribute")) {
            if (text(field(&attr, "name")).unwrap_or_default()).ends_with(".versand") {
                let first = as_list(field(&attr, "value")).into_iter().next();
                available = first.and_then(|first| {
                    let raw = if first.is_object() {
                        field(&first, "value").clone()
                    } else {
                        first
                    };
                    boolean(&raw)
                });
            }
        }
    }
    if available.is_none() {
        if let Some(labels) = ad.get("labels") {
            let chips: Vec<Option<String>> = as_list(field(labels, "label"))
                .iter()
                .map(|label| text(field(label, "name")))
                .collect();
            available = Some(chips.iter().any(|chip| chip.as_deref() == Some("versand")));
        }
    }
    json!({"is_available": available, "carriers": carriers})
}

fn title_case(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
        None => String::new(),
    }
}

/// One badge: its level and its raw value.
type Level = (Option<i64>, Option<String>);

/// Badge name -> level and raw value.
type Levels = Vec<(String, Level)>;

const BADGE_LABELS: &[(&str, [&str; 3])] = &[
    ("rating", ["Na ja", "OK", "TOP"]),
    (
        "friendliness",
        ["Freundlich", "Sehr freundlich", "Besonders freundlich"],
    ),
    (
        "reliability",
        ["Zuverlässig", "Sehr zuverlässig", "Besonders zuverlässig"],
    ),
];

/// Seller reputation: the 0-1 satisfaction score plus the three site badges (`{level, label}`);
/// reply rate / speed when the seller has them. Also returns the badge follower count.
#[must_use]
pub fn rating(average: &Value, badges: &Value) -> (Value, Option<i64>) {
    let mut levels: Levels = Vec::new();
    for badge in as_list(badges) {
        let Some(name) = text(field(&badge, "name")) else {
            continue;
        };
        let entry = (
            integer(field(&badge, "level")),
            text(field(&badge, "value")),
        );
        if let Some(slot) = levels.iter_mut().find(|(known, _)| *known == name) {
            slot.1 = entry;
        } else {
            levels.push((name, entry));
        }
    }
    let score = if average.is_object() {
        number(field_map(obj(average), "averageRating"))
    } else {
        number(average)
    };
    let reply_rate = level_value(&levels, "replyRate");
    let reply_rate_percent = reply_rate.as_deref().and_then(|raw| {
        let digits = raw.trim_end_matches('%');
        integer(&Value::String(digits.to_owned()))
    });
    let reply_time = level_value(&levels, "replySpeed");
    let followers = level_value(&levels, "followers").and_then(|raw| integer(&Value::String(raw)));
    let reputation = json!({
        "score": score.map(|score| (score * 100.0).round() / 100.0),
        "satisfaction": badge_block(&levels, "rating"),
        "friendliness": badge_block(&levels, "friendliness"),
        "reliability": badge_block(&levels, "reliability"),
        "reply_rate_percent": reply_rate_percent,
        "reply_time": reply_time,
    });
    (reputation, followers)
}

fn level_value(levels: &Levels, name: &str) -> Option<String> {
    levels
        .iter()
        .find(|(known, _)| known == name)
        .and_then(|(_, (_, value))| value.clone())
}

fn badge_block(levels: &Levels, name: &str) -> Value {
    let Some((level, _)) = levels
        .iter()
        .find(|(known, _)| known == name)
        .map(|(_, l)| l)
    else {
        return Value::Null;
    };
    let Some(level) = level else {
        return Value::Null;
    };
    let Some((_, labels)) = BADGE_LABELS.iter().find(|(known, _)| *known == name) else {
        return Value::Null;
    };
    let label = if *level >= 0 && (*level as usize) < labels.len() {
        Some(labels[*level as usize])
    } else {
        None
    };
    json!({"level": level, "label": label})
}

fn store_ref(store_id: &Value, title: &Value, slug: &Value) -> Option<Value> {
    let store_id = text(store_id)?;
    let slug = text(slug);
    Some(json!({
        "id": store_id,
        "name": text(title),
        "slug": slug,
        "link": store_link(slug.as_deref()),
    }))
}

/// The listing's seller block.
#[must_use]
pub fn listing_seller(ad: &Value) -> Value {
    let user_id = text(field(ad, "user-id"));
    let (reputation, _) = rating(
        field(ad, "user-rating"),
        field_map(obj(field(ad, "userBadges")), "badges"),
    );
    let has_reputation = reputation
        .as_object()
        .is_some_and(|rating| rating.values().any(|value| !value.is_null()));
    let company = obj(field(ad, "company"));
    let name = text(field(ad, "contact-name")).or_else(|| text(field_map(company, "name")));
    let logo = image_link(field_map(company, "logo"), USER_IMAGE_RULE);
    json!({
        "id": user_id,
        "name": name,
        "link": user_id.as_deref().map(seller_link),
        "type": lower_opt(text(field(ad, "poster-type"))),
        "account_type": lower_opt(text(field(ad, "seller-account-type"))),
        "member_since": iso_day(field(ad, "user-since-date-time")),
        "phone": text(field(ad, "phone")),
        "logo": logo,
        "rating": if has_reputation { reputation } else { Value::Null },
        "store": store_ref(
            field(ad, "store-id"),
            field(ad, "store-title"),
            field(ad, "store-url-extension"),
        ),
    })
}

/// One `ads.json` page -> rows, total count and the category histogram (`[{id, count}]`, most
/// frequent first).
#[derive(Debug, Clone)]
pub struct SearchRows {
    /// The normalized listings of the page.
    pub rows: Vec<Value>,
    /// Upstream `numFound`.
    pub total: i64,
    /// Category histogram of the page.
    pub histogram: Vec<Value>,
}

/// Parses one `ads.json` answer.
#[must_use]
pub fn search_page(raw: &Value) -> SearchRows {
    let data = unwrap(raw);
    let ads = obj(field(&data, "ads"));
    let rows: Vec<Value> = as_list(field_map(ads, "ad"))
        .iter()
        .filter_map(listing)
        .collect();
    let total = integer(field_map(obj(field_map(ads, "paging")), "numFound")).unwrap_or(0);
    let mut histogram = Vec::new();
    let buckets = as_list(field_map(
        obj(field_map(
            obj(field_map(ads, "ads-search-histograms")),
            "ads-category-histogram",
        )),
        "ads-category",
    ));
    for bucket in buckets {
        let count = integer(field(&bucket, "value"));
        if let (Some(id), Some(count)) = (text(field(&bucket, "id")), count) {
            histogram.push(json!({"id": id, "count": count}));
        }
    }
    histogram.sort_by_key(|bucket| -bucket.get("count").and_then(Value::as_i64).unwrap_or(0));
    SearchRows {
        rows,
        total,
        histogram,
    }
}

/// Reachable pages: the API only serves the first `window` results of any search.
#[must_use]
pub fn total_pages(total: i64, page_size: i64, window: i64) -> i64 {
    if page_size <= 0 {
        return 0;
    }
    let reachable = total.min(window).max(0);
    (reachable + page_size - 1) / page_size
}

/// `v2/counters/ads/vip` -> `{listing id: views}`.
#[must_use]
pub fn view_counts(raw: &Value) -> BTreeMap<String, i64> {
    let data = unwrap(raw);
    let rows = if data.get("counters").is_some() {
        as_list(field(&data, "counters"))
    } else {
        vec![data]
    };
    let mut out = BTreeMap::new();
    for row in rows {
        if let (Some(id), Some(count)) = (text(field(&row, "adId")), integer(field(&row, "value")))
        {
            out.insert(id, count);
        }
    }
    out
}

// ---- seller / store -------------------------------------------------------------------------

/// A seller's public profile, `None` when the payload carries no id.
#[must_use]
pub fn seller(raw: &Value) -> Option<Value> {
    let data = unwrap(raw);
    let user_id = text(field(&data, "id"))?;
    let counters = obj(field(&data, "counters"));
    let (mut reputation, badge_followers) = rating(
        field(&data, "userRatings"),
        field_map(obj(field(&data, "userBadges")), "badges"),
    );
    let reply = obj(field(&data, "replyIndicators"));
    if let Some(reputation_map) = reputation.as_object_mut() {
        if reputation_map.get("reply_time").is_some_and(Value::is_null) {
            reputation_map.insert(
                "reply_time".to_owned(),
                field_map(reply, "replySpeed").clone(),
            );
        }
        if reputation_map
            .get("reply_rate_percent")
            .is_some_and(Value::is_null)
        {
            if let Some(rate) = text(field_map(reply, "replyRate")) {
                let digits = rate.trim_end_matches('%');
                reputation_map.insert(
                    "reply_rate_percent".to_owned(),
                    integer(&Value::String(digits.to_owned())).map_or(Value::Null, Value::from),
                );
            }
        }
    }
    let brand = obj(field(&data, "bizBranding"));
    let web_url = text(field_map(brand, "webUrl"));
    let slug = web_url
        .as_deref()
        .filter(|url| url.contains("/pro/"))
        .map(|url| url.rsplit("/pro/").next().unwrap_or_default().to_owned());
    let store = text(field_map(brand, "id")).map(|store_id| {
        json!({
            "id": store_id,
            "name": text(field_map(brand, "title")),
            "slug": slug,
            "link": web_url.clone().or_else(|| store_link(slug.as_deref())),
            "logo": image_link(field_map(brand, "logoUrl"), USER_IMAGE_RULE),
            "contact_person": text(field_map(brand, "contactPerson")),
        })
    });
    let followers = integer(field_map(counters, "followers"));
    Some(json!({
        "id": user_id,
        "name": text(field(&data, "contactName")),
        "link": seller_link(&user_id),
        "type": lower_opt(text(field(&data, "posterType"))),
        "account_type": lower_opt(text(field(&data, "sellerAccountType"))),
        "member_since": iso_day(field(&data, "userSince")),
        "has_secure_payment": boolean(field(&data, "securePayment")),
        "active_listings": integer(field_map(counters, "onlineAds")),
        "total_listings": integer(field_map(counters, "historicalAds")),
        "followers": followers.or(badge_followers),
        "rating": reputation,
        "store": store,
    }))
}

/// A commercial store page, `None` when the payload carries no id.
#[must_use]
pub fn store(raw: &Value) -> Option<Value> {
    let data = unwrap(raw);
    let store_id = text(field(&data, "id"))?;
    let slug = text(field(&data, "urlExtension"));
    let mut opening_hours = Vec::new();
    for row in as_list(field(&data, "openingHours")) {
        let days = text(field(&row, "days"))
            .map(|days| days.trim_end_matches(':').trim().to_owned())
            .filter(|days| !days.is_empty());
        let hours = match field(&row, "hours") {
            Value::Array(items) => items.iter().filter_map(text).collect::<Vec<_>>(),
            other => text(other).into_iter().collect::<Vec<_>>(),
        };
        if days.is_some() || !hours.is_empty() {
            opening_hours.push(json!({"days": days, "hours": hours}));
        }
    }
    let phones: Vec<String> = [
        text(field(&data, "phoneNumber")),
        text(field(&data, "phoneNumber2")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let location_name = text(field(&data, "locationName")).unwrap_or_default();
    let (state, city) = match location_name.split_once(" - ") {
        Some((state, city)) => (Some(state.to_owned()), city.to_owned()),
        None => (None, location_name),
    };
    let images = as_list(field(&data, "imageUrls"))
        .iter()
        .filter(|url| text(url).is_some())
        .filter_map(|url| image_link(url, USER_IMAGE_RULE))
        .collect::<Vec<_>>();
    Some(json!({
        "id": store_id,
        "name": text(field(&data, "title")),
        "slug": slug,
        "link": text(field(&data, "webUrl")).or_else(|| store_link(slug.as_deref())),
        "seller_id": text(field(&data, "userId")),
        "summary": plain_text(field(&data, "summary")),
        "description": plain_text(field(&data, "description")),
        "highlights": as_list(field(&data, "usps")).iter().filter_map(text).collect::<Vec<_>>(),
        "website": text(field(&data, "externalUrl")),
        "phones": phones,
        "account_type": lower_opt(text(field(&data, "userAccountType"))),
        "is_active": boolean(field(&data, "active")),
        "is_commercial": boolean(field(&data, "commercial")),
        "has_showcase": boolean(field(&data, "hasAdShowcase")),
        "logo": image_link(field(&data, "logoUrl"), USER_IMAGE_RULE),
        "header_image": image_link(field(&data, "headerImageUrl"), USER_IMAGE_RULE),
        "images": images,
        "address": {
            "street": text(field(&data, "street")),
            "postal_code": text(field(&data, "zipCode")),
            "city": if city.is_empty() { Value::Null } else { Value::String(city) },
            "state": state,
            "location_id": text(field(&data, "locationId")),
            "latitude": number(field(&data, "latitude")).map(whole_or_float),
            "longitude": number(field(&data, "longitude")).map(whole_or_float),
        },
        "opening_hours": opening_hours,
        "legal_notice": plain_text(field(&data, "imprint")),
    }))
}

// ---- categories -----------------------------------------------------------------------------

/// One `categories.json` node -> `{id, name, slug, parent_id, link, children}`.
#[must_use]
pub fn category_tree(raw_node: &Value) -> Option<Value> {
    let raw_node = obj(raw_node);
    let category_id = text(field_map(raw_node, "id"))?;
    let children: Vec<Value> = as_list(field_map(raw_node, "category"))
        .iter()
        .filter_map(category_tree)
        .collect();
    let link = if category_id == "0" {
        SITE.to_owned()
    } else {
        category_link(&category_id)
    };
    Some(json!({
        "id": category_id,
        "name": text(field_map(raw_node, "localized-name")),
        "slug": text(field_map(raw_node, "id-name")),
        "parent_id": text(field_map(raw_node, "parent-id")),
        "link": link,
        "children": children,
    }))
}

/// `categories.json` -> the root node ("Alle Kategorien", id 0) as a tree.
#[must_use]
pub fn categories(raw: &Value) -> Option<Value> {
    let data = unwrap(raw);
    let root = as_list(field_map(obj(field(&data, "categories")), "category"))
        .into_iter()
        .next()?;
    category_tree(&root)
}

/// One flattened category row: `{id, name, slug, parent_id, path}`.
#[derive(Debug, Clone)]
pub struct CategoryRow {
    /// Category id.
    pub id: String,
    /// Localized name.
    pub name: Option<String>,
    /// URL slug.
    pub slug: Option<String>,
    /// Parent category id.
    pub parent_id: Option<String>,
    /// Names from the root down to this category.
    pub path: Vec<String>,
}

/// Tree -> flattened rows, depth first.
#[must_use]
pub fn flatten_categories(tree: &Value) -> Vec<CategoryRow> {
    let mut out = Vec::new();
    flatten_into(tree, &[], &mut out);
    out
}

fn flatten_into(tree: &Value, path: &[String], out: &mut Vec<CategoryRow>) {
    let id = tree
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let name = tree.get("name").and_then(Value::as_str).map(str::to_owned);
    let mut here = path.to_vec();
    if id != "0" {
        here.push(name.clone().unwrap_or_default());
    }
    out.push(CategoryRow {
        id,
        name,
        slug: tree.get("slug").and_then(Value::as_str).map(str::to_owned),
        parent_id: tree
            .get("parent_id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        path: here.clone(),
    });
    for child in tree
        .get("children")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
    {
        flatten_into(child, &here, out);
    }
}

/// `attributes/metadata/<category>.json` -> the filter list. `key` plus an option `value` (or a
/// min-max range) is what the `filters` search param takes.
#[must_use]
pub fn filters(raw: &Value) -> Vec<Value> {
    let data = unwrap(raw);
    let attrs = as_list(field_map(obj(field(&data, "attributes")), "attribute"));
    let mut parents: Vec<(String, String)> = Vec::new();
    for attr in &attrs {
        if let (Some(dependent), Some(name)) = (
            text(field(attr, "dependent-name")),
            text(field(attr, "name")),
        ) {
            if let Some(slot) = parents.iter_mut().find(|(key, _)| *key == dependent) {
                slot.1 = name;
            } else {
                parents.push((dependent, name));
            }
        }
    }
    let mut out = Vec::new();
    for attr in &attrs {
        let Some(key) = text(field(attr, "name")) else {
            continue;
        };
        let kind = text(field(attr, "type")).unwrap_or_default();
        let mut options = Vec::new();
        for option in as_list(field(attr, "supported-value")) {
            if let Some(value) = text(field(&option, "value")) {
                options.push(json!({
                    "value": value,
                    "label": text(field(&option, "localized-label")),
                }));
            }
        }
        let depends_on = text(field(attr, "parent-name")).or_else(|| {
            parents
                .iter()
                .find(|(child, _)| *child == key)
                .map(|(_, parent)| parent.clone())
        });
        let suggested_values = as_list(field(attr, "suggested-value"))
            .iter()
            .filter(|value| text(value).is_some())
            .map(|value| number_value(value).or_else(|| text(value).map(Value::String)))
            .map(|value| value.unwrap_or(Value::Null))
            .collect::<Vec<_>>();
        out.push(json!({
            "key": key,
            "name": text(field(attr, "localized-label")),
            "type": attribute_type(&kind),
            "is_searchable": !matches!(
                text(field(attr, "search-param")).as_deref(),
                None | Some("unsupported")
            ),
            "is_range": text(field(attr, "search-style")).as_deref() == Some("range"),
            "is_multi_select": boolean(field(attr, "search-multi-select")),
            "unit": text(field(attr, "unit")),
            "min": number(field(attr, "min-value")).map(whole_or_float),
            "max": number(field(attr, "max-value")).map(whole_or_float),
            "group": text(field(attr, "group-localized-label")),
            "depends_on": depends_on,
            "child_filter": text(field(attr, "dependent-name")),
            "options": options,
            "suggested_values": suggested_values,
        }));
    }
    out
}

fn attribute_type(kind: &str) -> Value {
    if let Some((_, name)) = ATTRIBUTE_TYPES.iter().find(|(token, _)| *token == kind) {
        return Value::String((*name).to_owned());
    }
    let lowered = kind.to_lowercase();
    if lowered.is_empty() {
        Value::Null
    } else {
        Value::String(lowered)
    }
}

// ---- locations ------------------------------------------------------------------------------

/// A five-digit postal code, else `None`.
#[must_use]
pub fn postal_code(value: &Value) -> Option<String> {
    let value = text(value)?;
    let digits = value.len() == 5 && value.bytes().all(|byte| byte.is_ascii_digit());
    digits.then_some(value)
}

/// One location node. `children` is added only when `with_children` is set.
#[must_use]
pub fn location_node(raw_node: &Value, with_children: bool) -> Option<Value> {
    let raw_node = obj(raw_node);
    let location_id = text(field_map(raw_node, "id"))?;
    let regions = as_list(field_map(obj(field_map(raw_node, "regions")), "region"));
    let mut out = json!({
        "id": location_id,
        "name": text(field_map(raw_node, "localized-name")),
        "link": location_link(&location_id),
        "postal_code": postal_code(field_map(raw_node, "id-name")),
        "state": regions.first().and_then(|region| text(field(region, "localized-name"))),
        "latitude": number(field_map(raw_node, "latitude")).map(whole_or_float),
        "longitude": number(field_map(raw_node, "longitude")).map(whole_or_float),
        "radius_km": number(field_map(raw_node, "radius")).map(whole_or_float),
        "parent_id": text(field_map(raw_node, "parent-id")),
        "children_count": integer(field_map(raw_node, "children-count")),
    });
    if with_children {
        let children: Vec<Value> = as_list(field_map(raw_node, "location"))
            .iter()
            .filter_map(|child| location_node(child, true))
            .collect();
        if let Some(map) = out.as_object_mut() {
            map.insert("children".to_owned(), Value::Array(children));
        }
    }
    Some(out)
}

/// `locations.json` -> location nodes in the site's ranking.
#[must_use]
pub fn locations(raw: &Value, with_children: bool) -> Vec<Value> {
    let data = unwrap(raw);
    as_list(field_map(obj(field(&data, "locations")), "location"))
        .iter()
        .filter_map(|row| location_node(row, with_children))
        .collect()
}

/// One `locations/<id>.json` answer -> a location node with its direct children.
#[must_use]
pub fn location_detail(raw: &Value) -> Option<Value> {
    let data = unwrap(raw);
    location_node(field(&data, "location"), true)
}

// ---- site page / suggestions ----------------------------------------------------------------

/// Listing ids of the ad page's "Das könnte dich auch interessieren" block.
#[must_use]
pub fn similar_ids(markup: &str) -> Vec<String> {
    let Ok(selector) = Selector::parse("article.aditem[data-adid]") else {
        return Vec::new();
    };
    let document = Html::parse_document(markup);
    let mut ids: Vec<String> = Vec::new();
    for element in document.select(&selector) {
        if let Some(ad_id) = element.value().attr("data-adid") {
            let ad_id = ad_id.trim();
            if !ad_id.is_empty()
                && ad_id.bytes().all(|byte| byte.is_ascii_digit())
                && !ids.iter().any(|known| known == ad_id)
            {
                ids.push(ad_id.to_owned());
            }
        }
    }
    ids
}

/// Algolia answer -> `[{text, search_frequency, categories: [{id, name}]}]`.
#[must_use]
pub fn suggestions(raw: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    for hit in as_list(field(raw, "hits")) {
        let Some(completion) = text(field(&hit, "completion")) else {
            continue;
        };
        let mut cats = Vec::new();
        for cat in as_list(field(&hit, "categories")) {
            if let Some(cat_id) = text(field(&cat, "id")) {
                if cat_id != "0" {
                    cats.push(json!({
                        "id": cat_id,
                        "name": text(field_map(obj(field(&cat, "localizedNames")), "de_DE")),
                    }));
                }
            }
        }
        out.push(json!({
            "text": completion,
            "search_frequency": integer(field(&hit, "frequency")),
            "categories": cats,
        }));
    }
    out
}

// ---- html entities --------------------------------------------------------------------------

fn unescape_html(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '&' {
            let start = index + 1;
            let mut end = start;
            while end < chars.len() && end - start <= 10 && chars[end] != ';' {
                end += 1;
            }
            if end < chars.len() && chars[end] == ';' {
                let name: String = chars[start..end].iter().collect();
                if let Some(decoded) = decode_entity(&name) {
                    out.push_str(&decoded);
                    index = end + 1;
                    continue;
                }
            }
        }
        out.push(chars[index]);
        index += 1;
    }
    out
}

/// Named HTML entities, decoded like the reference's `html.unescape`: the Latin-1, punctuation,
/// letterlike, arrow, mathematical, technical and symbol names, sorted by name for
/// [`slice::binary_search_by`]. Numeric references (`&#x2F;`, `&#47;`) are decoded separately.
const NAMED_ENTITIES: &[(&str, &str)] = &[
    ("AElig", "Æ"),
    ("Aacute", "Á"),
    ("Acirc", "Â"),
    ("Agrave", "À"),
    ("ApplyFunction", "\u{2061}"),
    ("Aring", "Å"),
    ("Assign", "≔"),
    ("Atilde", "Ã"),
    ("Auml", "Ä"),
    ("Backslash", "∖"),
    ("Barwed", "⌆"),
    ("Because", "∵"),
    ("Bernoullis", "ℬ"),
    ("Bscr", "ℬ"),
    ("Bumpeq", "≎"),
    ("COPY", "©"),
    ("Cap", "⋒"),
    ("CapitalDifferentialD", "ⅅ"),
    ("Cayleys", "ℭ"),
    ("Ccedil", "Ç"),
    ("Cconint", "∰"),
    ("Cedilla", "¸"),
    ("CenterDot", "·"),
    ("Cfr", "ℭ"),
    ("CircleDot", "⊙"),
    ("CircleMinus", "⊖"),
    ("CirclePlus", "⊕"),
    ("CircleTimes", "⊗"),
    ("ClockwiseContourIntegral", "∲"),
    ("CloseCurlyDoubleQuote", "”"),
    ("CloseCurlyQuote", "’"),
    ("Colon", "∷"),
    ("Congruent", "≡"),
    ("Conint", "∯"),
    ("ContourIntegral", "∮"),
    ("Copf", "ℂ"),
    ("Coproduct", "∐"),
    ("CounterClockwiseContourIntegral", "∳"),
    ("Cup", "⋓"),
    ("CupCap", "≍"),
    ("DD", "ⅅ"),
    ("Dagger", "‡"),
    ("Darr", "↡"),
    ("Del", "∇"),
    ("DiacriticalAcute", "´"),
    ("Diamond", "⋄"),
    ("DifferentialD", "ⅆ"),
    ("Dot", "¨"),
    ("DotEqual", "≐"),
    ("DoubleContourIntegral", "∯"),
    ("DoubleDot", "¨"),
    ("DoubleDownArrow", "⇓"),
    ("DoubleLeftArrow", "⇐"),
    ("DoubleLeftRightArrow", "⇔"),
    ("DoubleRightArrow", "⇒"),
    ("DoubleRightTee", "⊨"),
    ("DoubleUpArrow", "⇑"),
    ("DoubleUpDownArrow", "⇕"),
    ("DoubleVerticalBar", "∥"),
    ("DownArrow", "↓"),
    ("DownArrowUpArrow", "⇵"),
    ("DownLeftVector", "↽"),
    ("DownRightVector", "⇁"),
    ("DownTee", "⊤"),
    ("DownTeeArrow", "↧"),
    ("Downarrow", "⇓"),
    ("ETH", "Ð"),
    ("Eacute", "É"),
    ("Ecirc", "Ê"),
    ("Egrave", "È"),
    ("Element", "∈"),
    ("EmptySmallSquare", "◻"),
    ("EmptyVerySmallSquare", "▫"),
    ("EqualTilde", "≂"),
    ("Equilibrium", "⇌"),
    ("Escr", "ℰ"),
    ("Euml", "Ë"),
    ("Exists", "∃"),
    ("ExponentialE", "ⅇ"),
    ("FilledSmallSquare", "◼"),
    ("FilledVerySmallSquare", "▪"),
    ("ForAll", "∀"),
    ("Fouriertrf", "ℱ"),
    ("Fscr", "ℱ"),
    ("Gg", "⋙"),
    ("GreaterEqual", "≥"),
    ("GreaterEqualLess", "⋛"),
    ("GreaterFullEqual", "≧"),
    ("GreaterLess", "≷"),
    ("GreaterTilde", "≳"),
    ("Gt", "≫"),
    ("Hfr", "ℌ"),
    ("HilbertSpace", "ℋ"),
    ("Hopf", "ℍ"),
    ("Hscr", "ℋ"),
    ("HumpDownHump", "≎"),
    ("HumpEqual", "≏"),
    ("Iacute", "Í"),
    ("Icirc", "Î"),
    ("Ifr", "ℑ"),
    ("Igrave", "Ì"),
    ("Im", "ℑ"),
    ("ImaginaryI", "ⅈ"),
    ("Implies", "⇒"),
    ("Int", "∬"),
    ("Integral", "∫"),
    ("Intersection", "⋂"),
    ("InvisibleComma", "\u{2063}"),
    ("InvisibleTimes", "\u{2062}"),
    ("Iscr", "ℐ"),
    ("Iuml", "Ï"),
    ("Laplacetrf", "ℒ"),
    ("Larr", "↞"),
    ("LeftArrow", "←"),
    ("LeftArrowBar", "⇤"),
    ("LeftArrowRightArrow", "⇆"),
    ("LeftCeiling", "⌈"),
    ("LeftDownVector", "⇃"),
    ("LeftFloor", "⌊"),
    ("LeftRightArrow", "↔"),
    ("LeftTee", "⊣"),
    ("LeftTeeArrow", "↤"),
    ("LeftTriangle", "⊲"),
    ("LeftTriangleEqual", "⊴"),
    ("LeftUpVector", "↿"),
    ("LeftVector", "↼"),
    ("Leftarrow", "⇐"),
    ("Leftrightarrow", "⇔"),
    ("LessEqualGreater", "⋚"),
    ("LessFullEqual", "≦"),
    ("LessGreater", "≶"),
    ("LessTilde", "≲"),
    ("Ll", "⋘"),
    ("Lleftarrow", "⇚"),
    ("LowerLeftArrow", "↙"),
    ("LowerRightArrow", "↘"),
    ("Lscr", "ℒ"),
    ("Lsh", "↰"),
    ("Lt", "≪"),
    ("MediumSpace", "\u{205f}"),
    ("Mellintrf", "ℳ"),
    ("MinusPlus", "∓"),
    ("Mscr", "ℳ"),
    ("NegativeMediumSpace", "\u{200b}"),
    ("NegativeThickSpace", "\u{200b}"),
    ("NegativeThinSpace", "\u{200b}"),
    ("NegativeVeryThinSpace", "\u{200b}"),
    ("NestedGreaterGreater", "≫"),
    ("NestedLessLess", "≪"),
    ("NoBreak", "\u{2060}"),
    ("NonBreakingSpace", "\u{a0}"),
    ("Nopf", "ℕ"),
    ("NotCongruent", "≢"),
    ("NotCupCap", "≭"),
    ("NotDoubleVerticalBar", "∦"),
    ("NotElement", "∉"),
    ("NotEqual", "≠"),
    ("NotExists", "∄"),
    ("NotGreater", "≯"),
    ("NotGreaterEqual", "≱"),
    ("NotGreaterLess", "≹"),
    ("NotGreaterTilde", "≵"),
    ("NotLeftTriangle", "⋪"),
    ("NotLeftTriangleEqual", "⋬"),
    ("NotLess", "≮"),
    ("NotLessEqual", "≰"),
    ("NotLessGreater", "≸"),
    ("NotLessTilde", "≴"),
    ("NotPrecedes", "⊀"),
    ("NotPrecedesSlantEqual", "⋠"),
    ("NotReverseElement", "∌"),
    ("NotRightTriangle", "⋫"),
    ("NotRightTriangleEqual", "⋭"),
    ("NotSquareSubsetEqual", "⋢"),
    ("NotSquareSupersetEqual", "⋣"),
    ("NotSubsetEqual", "⊈"),
    ("NotSucceeds", "⊁"),
    ("NotSucceedsSlantEqual", "⋡"),
    ("NotSupersetEqual", "⊉"),
    ("NotTilde", "≁"),
    ("NotTildeEqual", "≄"),
    ("NotTildeFullEqual", "≇"),
    ("NotTildeTilde", "≉"),
    ("NotVerticalBar", "∤"),
    ("Ntilde", "Ñ"),
    ("Oacute", "Ó"),
    ("Ocirc", "Ô"),
    ("Ograve", "Ò"),
    ("OpenCurlyDoubleQuote", "“"),
    ("OpenCurlyQuote", "‘"),
    ("Oslash", "Ø"),
    ("Otilde", "Õ"),
    ("Ouml", "Ö"),
    ("OverBar", "‾"),
    ("OverBrace", "⏞"),
    ("OverBracket", "⎴"),
    ("OverParenthesis", "⏜"),
    ("PartialD", "∂"),
    ("PlusMinus", "±"),
    ("Poincareplane", "ℌ"),
    ("Popf", "ℙ"),
    ("Precedes", "≺"),
    ("PrecedesSlantEqual", "≼"),
    ("PrecedesTilde", "≾"),
    ("Prime", "″"),
    ("Product", "∏"),
    ("Proportion", "∷"),
    ("Proportional", "∝"),
    ("Qopf", "ℚ"),
    ("REG", "®"),
    ("Rarr", "↠"),
    ("Re", "ℜ"),
    ("ReverseElement", "∋"),
    ("ReverseEquilibrium", "⇋"),
    ("Rfr", "ℜ"),
    ("RightArrow", "→"),
    ("RightArrowBar", "⇥"),
    ("RightArrowLeftArrow", "⇄"),
    ("RightCeiling", "⌉"),
    ("RightDownVector", "⇂"),
    ("RightFloor", "⌋"),
    ("RightTee", "⊢"),
    ("RightTeeArrow", "↦"),
    ("RightTriangle", "⊳"),
    ("RightTriangleEqual", "⊵"),
    ("RightUpVector", "↾"),
    ("RightVector", "⇀"),
    ("Rightarrow", "⇒"),
    ("Ropf", "ℝ"),
    ("Rrightarrow", "⇛"),
    ("Rscr", "ℛ"),
    ("Rsh", "↱"),
    ("ShortDownArrow", "↓"),
    ("ShortLeftArrow", "←"),
    ("ShortRightArrow", "→"),
    ("ShortUpArrow", "↑"),
    ("SmallCircle", "∘"),
    ("Sqrt", "√"),
    ("Square", "□"),
    ("SquareIntersection", "⊓"),
    ("SquareSubset", "⊏"),
    ("SquareSubsetEqual", "⊑"),
    ("SquareSuperset", "⊐"),
    ("SquareSupersetEqual", "⊒"),
    ("SquareUnion", "⊔"),
    ("Star", "⋆"),
    ("Sub", "⋐"),
    ("Subset", "⋐"),
    ("SubsetEqual", "⊆"),
    ("Succeeds", "≻"),
    ("SucceedsSlantEqual", "≽"),
    ("SucceedsTilde", "≿"),
    ("SuchThat", "∋"),
    ("Sum", "∑"),
    ("Sup", "⋑"),
    ("Superset", "⊃"),
    ("SupersetEqual", "⊇"),
    ("Supset", "⋑"),
    ("THORN", "Þ"),
    ("TRADE", "™"),
    ("Therefore", "∴"),
    ("ThinSpace", "\u{2009}"),
    ("Tilde", "∼"),
    ("TildeEqual", "≃"),
    ("TildeFullEqual", "≅"),
    ("TildeTilde", "≈"),
    ("Uacute", "Ú"),
    ("Uarr", "↟"),
    ("Ucirc", "Û"),
    ("Ugrave", "Ù"),
    ("UnderBrace", "⏟"),
    ("UnderBracket", "⎵"),
    ("UnderParenthesis", "⏝"),
    ("Union", "⋃"),
    ("UnionPlus", "⊎"),
    ("UpArrow", "↑"),
    ("UpArrowDownArrow", "⇅"),
    ("UpDownArrow", "↕"),
    ("UpTee", "⊥"),
    ("UpTeeArrow", "↥"),
    ("Uparrow", "⇑"),
    ("Updownarrow", "⇕"),
    ("UpperLeftArrow", "↖"),
    ("UpperRightArrow", "↗"),
    ("Uuml", "Ü"),
    ("VDash", "⊫"),
    ("Vdash", "⊩"),
    ("Vee", "⋁"),
    ("Verbar", "‖"),
    ("Vert", "‖"),
    ("VerticalBar", "∣"),
    ("VerticalSeparator", "❘"),
    ("VerticalTilde", "≀"),
    ("VeryThinSpace", "\u{200a}"),
    ("Vvdash", "⊪"),
    ("Wedge", "⋀"),
    ("Yacute", "Ý"),
    ("ZeroWidthSpace", "\u{200b}"),
    ("Zfr", "ℨ"),
    ("Zopf", "ℤ"),
    ("aacute", "á"),
    ("ac", "∾"),
    ("acd", "∿"),
    ("acirc", "â"),
    ("acute", "´"),
    ("aelig", "æ"),
    ("af", "\u{2061}"),
    ("agrave", "à"),
    ("alefsym", "ℵ"),
    ("aleph", "ℵ"),
    ("amp", "&"),
    ("and", "∧"),
    ("ang", "∠"),
    ("angle", "∠"),
    ("angmsd", "∡"),
    ("angrt", "∟"),
    ("angrtvb", "⊾"),
    ("angsph", "∢"),
    ("angst", "Å"),
    ("angzarr", "⍼"),
    ("ap", "≈"),
    ("ape", "≊"),
    ("apid", "≋"),
    ("apos", "'"),
    ("approx", "≈"),
    ("approxeq", "≊"),
    ("aring", "å"),
    ("asymp", "≈"),
    ("asympeq", "≍"),
    ("atilde", "ã"),
    ("auml", "ä"),
    ("awconint", "∳"),
    ("backcong", "≌"),
    ("backprime", "‵"),
    ("backsim", "∽"),
    ("backsimeq", "⋍"),
    ("barvee", "⊽"),
    ("barwed", "⌅"),
    ("barwedge", "⌅"),
    ("bbrk", "⎵"),
    ("bbrktbrk", "⎶"),
    ("bcong", "≌"),
    ("bdquo", "„"),
    ("becaus", "∵"),
    ("because", "∵"),
    ("bernou", "ℬ"),
    ("beth", "ℶ"),
    ("between", "≬"),
    ("bigcap", "⋂"),
    ("bigcirc", "◯"),
    ("bigcup", "⋃"),
    ("bigstar", "★"),
    ("bigtriangledown", "▽"),
    ("bigtriangleup", "△"),
    ("bigvee", "⋁"),
    ("bigwedge", "⋀"),
    ("blacksquare", "▪"),
    ("blacktriangle", "▴"),
    ("blacktriangledown", "▾"),
    ("blacktriangleleft", "◂"),
    ("blacktriangleright", "▸"),
    ("bnot", "⌐"),
    ("bot", "⊥"),
    ("bottom", "⊥"),
    ("bowtie", "⋈"),
    ("boxminus", "⊟"),
    ("boxplus", "⊞"),
    ("boxtimes", "⊠"),
    ("bprime", "‵"),
    ("brvbar", "¦"),
    ("bsemi", "⁏"),
    ("bsim", "∽"),
    ("bsime", "⋍"),
    ("bull", "•"),
    ("bullet", "•"),
    ("bump", "≎"),
    ("bumpe", "≏"),
    ("bumpeq", "≏"),
    ("cap", "∩"),
    ("caret", "⁁"),
    ("ccedil", "ç"),
    ("cedil", "¸"),
    ("cent", "¢"),
    ("centerdot", "·"),
    ("check", "✓"),
    ("checkmark", "✓"),
    ("cir", "○"),
    ("circeq", "≗"),
    ("circlearrowleft", "↺"),
    ("circlearrowright", "↻"),
    ("circledR", "®"),
    ("circledast", "⊛"),
    ("circledcirc", "⊚"),
    ("circleddash", "⊝"),
    ("cire", "≗"),
    ("clubs", "♣"),
    ("clubsuit", "♣"),
    ("colone", "≔"),
    ("coloneq", "≔"),
    ("comp", "∁"),
    ("compfn", "∘"),
    ("complement", "∁"),
    ("complexes", "ℂ"),
    ("cong", "≅"),
    ("conint", "∮"),
    ("coprod", "∐"),
    ("copy", "©"),
    ("copysr", "℗"),
    ("crarr", "↵"),
    ("cross", "✗"),
    ("ctdot", "⋯"),
    ("cuepr", "⋞"),
    ("cuesc", "⋟"),
    ("cularr", "↶"),
    ("cup", "∪"),
    ("cupdot", "⊍"),
    ("curarr", "↷"),
    ("curlyeqprec", "⋞"),
    ("curlyeqsucc", "⋟"),
    ("curlyvee", "⋎"),
    ("curlywedge", "⋏"),
    ("curren", "¤"),
    ("curvearrowleft", "↶"),
    ("curvearrowright", "↷"),
    ("cuvee", "⋎"),
    ("cuwed", "⋏"),
    ("cwconint", "∲"),
    ("cwint", "∱"),
    ("cylcty", "⌭"),
    ("dArr", "⇓"),
    ("dagger", "†"),
    ("daleth", "ℸ"),
    ("darr", "↓"),
    ("dash", "‐"),
    ("dashv", "⊣"),
    ("dd", "ⅆ"),
    ("ddagger", "‡"),
    ("ddarr", "⇊"),
    ("deg", "°"),
    ("dharl", "⇃"),
    ("dharr", "⇂"),
    ("diam", "⋄"),
    ("diamond", "⋄"),
    ("diamondsuit", "♦"),
    ("diams", "♦"),
    ("die", "¨"),
    ("disin", "⋲"),
    ("div", "÷"),
    ("divide", "÷"),
    ("divideontimes", "⋇"),
    ("divonx", "⋇"),
    ("dlcorn", "⌞"),
    ("dlcrop", "⌍"),
    ("doteq", "≐"),
    ("doteqdot", "≑"),
    ("dotminus", "∸"),
    ("dotplus", "∔"),
    ("dotsquare", "⊡"),
    ("doublebarwedge", "⌆"),
    ("downarrow", "↓"),
    ("downdownarrows", "⇊"),
    ("downharpoonleft", "⇃"),
    ("downharpoonright", "⇂"),
    ("drcorn", "⌟"),
    ("drcrop", "⌌"),
    ("dtdot", "⋱"),
    ("dtri", "▿"),
    ("dtrif", "▾"),
    ("duarr", "⇵"),
    ("eDot", "≑"),
    ("eacute", "é"),
    ("ecir", "≖"),
    ("ecirc", "ê"),
    ("ecolon", "≕"),
    ("ee", "ⅇ"),
    ("efDot", "≒"),
    ("egrave", "è"),
    ("elinters", "⏧"),
    ("ell", "ℓ"),
    ("empty", "∅"),
    ("emptyset", "∅"),
    ("emptyv", "∅"),
    ("emsp", "\u{2003}"),
    ("emsp13", "\u{2004}"),
    ("emsp14", "\u{2005}"),
    ("ensp", "\u{2002}"),
    ("epar", "⋕"),
    ("eqcirc", "≖"),
    ("eqcolon", "≕"),
    ("eqsim", "≂"),
    ("equest", "≟"),
    ("equiv", "≡"),
    ("erDot", "≓"),
    ("escr", "ℯ"),
    ("esdot", "≐"),
    ("esim", "≂"),
    ("eth", "ð"),
    ("euml", "ë"),
    ("euro", "€"),
    ("exist", "∃"),
    ("expectation", "ℰ"),
    ("exponentiale", "ⅇ"),
    ("fallingdotseq", "≒"),
    ("female", "♀"),
    ("flat", "♭"),
    ("fltns", "▱"),
    ("forall", "∀"),
    ("fork", "⋔"),
    ("frac12", "½"),
    ("frac14", "¼"),
    ("frac34", "¾"),
    ("frasl", "⁄"),
    ("frown", "⌢"),
    ("gE", "≧"),
    ("ge", "≥"),
    ("gel", "⋛"),
    ("geq", "≥"),
    ("geqq", "≧"),
    ("gg", "≫"),
    ("ggg", "⋙"),
    ("gimel", "ℷ"),
    ("gl", "≷"),
    ("gnE", "≩"),
    ("gneqq", "≩"),
    ("gnsim", "⋧"),
    ("gscr", "ℊ"),
    ("gsim", "≳"),
    ("gt", ">"),
    ("gtdot", "⋗"),
    ("gtrdot", "⋗"),
    ("gtreqless", "⋛"),
    ("gtrless", "≷"),
    ("gtrsim", "≳"),
    ("hArr", "⇔"),
    ("hairsp", "\u{200a}"),
    ("half", "½"),
    ("hamilt", "ℋ"),
    ("harr", "↔"),
    ("harrw", "↭"),
    ("hbar", "ℏ"),
    ("hearts", "♥"),
    ("heartsuit", "♥"),
    ("hellip", "…"),
    ("hercon", "⊹"),
    ("hoarr", "⇿"),
    ("homtht", "∻"),
    ("hookleftarrow", "↩"),
    ("hookrightarrow", "↪"),
    ("horbar", "―"),
    ("hslash", "ℏ"),
    ("hybull", "⁃"),
    ("hyphen", "‐"),
    ("iacute", "í"),
    ("ic", "\u{2063}"),
    ("icirc", "î"),
    ("iexcl", "¡"),
    ("iff", "⇔"),
    ("igrave", "ì"),
    ("ii", "ⅈ"),
    ("iiint", "∭"),
    ("iiota", "℩"),
    ("image", "ℑ"),
    ("imagline", "ℐ"),
    ("imagpart", "ℑ"),
    ("imof", "⊷"),
    ("in", "∈"),
    ("incare", "℅"),
    ("infin", "∞"),
    ("int", "∫"),
    ("intcal", "⊺"),
    ("integers", "ℤ"),
    ("intercal", "⊺"),
    ("iquest", "¿"),
    ("isin", "∈"),
    ("isinE", "⋹"),
    ("isindot", "⋵"),
    ("isins", "⋴"),
    ("isinsv", "⋳"),
    ("isinv", "∈"),
    ("it", "\u{2062}"),
    ("iuml", "ï"),
    ("lAarr", "⇚"),
    ("lArr", "⇐"),
    ("lE", "≦"),
    ("lagran", "ℒ"),
    ("laquo", "«"),
    ("larr", "←"),
    ("larrb", "⇤"),
    ("larrhk", "↩"),
    ("larrlp", "↫"),
    ("larrtl", "↢"),
    ("lbbrk", "❲"),
    ("lceil", "⌈"),
    ("ldquo", "“"),
    ("ldquor", "„"),
    ("ldsh", "↲"),
    ("le", "≤"),
    ("leftarrow", "←"),
    ("leftarrowtail", "↢"),
    ("leftharpoondown", "↽"),
    ("leftharpoonup", "↼"),
    ("leftleftarrows", "⇇"),
    ("leftrightarrow", "↔"),
    ("leftrightarrows", "⇆"),
    ("leftrightharpoons", "⇋"),
    ("leftrightsquigarrow", "↭"),
    ("leftthreetimes", "⋋"),
    ("leg", "⋚"),
    ("leq", "≤"),
    ("leqq", "≦"),
    ("lessdot", "⋖"),
    ("lesseqgtr", "⋚"),
    ("lessgtr", "≶"),
    ("lesssim", "≲"),
    ("lfloor", "⌊"),
    ("lg", "≶"),
    ("lhard", "↽"),
    ("lharu", "↼"),
    ("ll", "≪"),
    ("llarr", "⇇"),
    ("llcorner", "⌞"),
    ("lltri", "◺"),
    ("lmoust", "⎰"),
    ("lmoustache", "⎰"),
    ("lnE", "≨"),
    ("lneqq", "≨"),
    ("lnsim", "⋦"),
    ("loarr", "⇽"),
    ("looparrowleft", "↫"),
    ("looparrowright", "↬"),
    ("lowast", "∗"),
    ("loz", "◊"),
    ("lozenge", "◊"),
    ("lrarr", "⇆"),
    ("lrcorner", "⌟"),
    ("lrhar", "⇋"),
    ("lrm", "\u{200e}"),
    ("lrtri", "⊿"),
    ("lsaquo", "‹"),
    ("lsh", "↰"),
    ("lsim", "≲"),
    ("lsquo", "‘"),
    ("lsquor", "‚"),
    ("lt", "<"),
    ("ltdot", "⋖"),
    ("lthree", "⋋"),
    ("ltimes", "⋉"),
    ("ltri", "◃"),
    ("ltrie", "⊴"),
    ("ltrif", "◂"),
    ("mDDot", "∺"),
    ("macr", "¯"),
    ("male", "♂"),
    ("malt", "✠"),
    ("maltese", "✠"),
    ("map", "↦"),
    ("mapsto", "↦"),
    ("mapstodown", "↧"),
    ("mapstoleft", "↤"),
    ("mapstoup", "↥"),
    ("marker", "▮"),
    ("mdash", "—"),
    ("measuredangle", "∡"),
    ("mho", "℧"),
    ("micro", "µ"),
    ("mid", "∣"),
    ("middot", "·"),
    ("minus", "−"),
    ("minusb", "⊟"),
    ("minusd", "∸"),
    ("mldr", "…"),
    ("mnplus", "∓"),
    ("models", "⊧"),
    ("mp", "∓"),
    ("mstpos", "∾"),
    ("multimap", "⊸"),
    ("mumap", "⊸"),
    ("nLeftarrow", "⇍"),
    ("nLeftrightarrow", "⇎"),
    ("nRightarrow", "⇏"),
    ("nVDash", "⊯"),
    ("nVdash", "⊮"),
    ("nabla", "∇"),
    ("nap", "≉"),
    ("napprox", "≉"),
    ("natur", "♮"),
    ("natural", "♮"),
    ("naturals", "ℕ"),
    ("nbsp", "\u{a0}"),
    ("ncong", "≇"),
    ("ndash", "–"),
    ("ne", "≠"),
    ("neArr", "⇗"),
    ("nearr", "↗"),
    ("nearrow", "↗"),
    ("nequiv", "≢"),
    ("nexist", "∄"),
    ("nexists", "∄"),
    ("nge", "≱"),
    ("ngeq", "≱"),
    ("ngsim", "≵"),
    ("ngt", "≯"),
    ("ngtr", "≯"),
    ("nhArr", "⇎"),
    ("nharr", "↮"),
    ("ni", "∋"),
    ("nis", "⋼"),
    ("nisd", "⋺"),
    ("niv", "∋"),
    ("nlArr", "⇍"),
    ("nlarr", "↚"),
    ("nldr", "‥"),
    ("nle", "≰"),
    ("nleftarrow", "↚"),
    ("nleftrightarrow", "↮"),
    ("nleq", "≰"),
    ("nless", "≮"),
    ("nlsim", "≴"),
    ("nlt", "≮"),
    ("nltri", "⋪"),
    ("nltrie", "⋬"),
    ("nmid", "∤"),
    ("not", "¬"),
    ("notin", "∉"),
    ("notinva", "∉"),
    ("notinvb", "⋷"),
    ("notinvc", "⋶"),
    ("notni", "∌"),
    ("notniva", "∌"),
    ("notnivb", "⋾"),
    ("notnivc", "⋽"),
    ("npar", "∦"),
    ("nparallel", "∦"),
    ("npr", "⊀"),
    ("nprcue", "⋠"),
    ("nprec", "⊀"),
    ("nrArr", "⇏"),
    ("nrarr", "↛"),
    ("nrightarrow", "↛"),
    ("nrtri", "⋫"),
    ("nrtrie", "⋭"),
    ("nsc", "⊁"),
    ("nsccue", "⋡"),
    ("nshortmid", "∤"),
    ("nshortparallel", "∦"),
    ("nsim", "≁"),
    ("nsime", "≄"),
    ("nsimeq", "≄"),
    ("nsmid", "∤"),
    ("nspar", "∦"),
    ("nsqsube", "⋢"),
    ("nsqsupe", "⋣"),
    ("nsub", "⊄"),
    ("nsube", "⊈"),
    ("nsubseteq", "⊈"),
    ("nsucc", "⊁"),
    ("nsup", "⊅"),
    ("nsupe", "⊉"),
    ("nsupseteq", "⊉"),
    ("ntgl", "≹"),
    ("ntilde", "ñ"),
    ("ntlg", "≸"),
    ("ntriangleleft", "⋪"),
    ("ntrianglelefteq", "⋬"),
    ("ntriangleright", "⋫"),
    ("ntrianglerighteq", "⋭"),
    ("numero", "№"),
    ("numsp", "\u{2007}"),
    ("nvDash", "⊭"),
    ("nvdash", "⊬"),
    ("nwArr", "⇖"),
    ("nwarr", "↖"),
    ("nwarrow", "↖"),
    ("oacute", "ó"),
    ("oast", "⊛"),
    ("ocir", "⊚"),
    ("ocirc", "ô"),
    ("odash", "⊝"),
    ("odot", "⊙"),
    ("ograve", "ò"),
    ("oint", "∮"),
    ("olarr", "↺"),
    ("oline", "‾"),
    ("ominus", "⊖"),
    ("oplus", "⊕"),
    ("or", "∨"),
    ("orarr", "↻"),
    ("order", "ℴ"),
    ("orderof", "ℴ"),
    ("ordf", "ª"),
    ("ordm", "º"),
    ("origof", "⊶"),
    ("oscr", "ℴ"),
    ("oslash", "ø"),
    ("osol", "⊘"),
    ("otilde", "õ"),
    ("otimes", "⊗"),
    ("ouml", "ö"),
    ("ovbar", "⌽"),
    ("par", "∥"),
    ("para", "¶"),
    ("parallel", "∥"),
    ("part", "∂"),
    ("permil", "‰"),
    ("perp", "⊥"),
    ("pertenk", "‱"),
    ("phmmat", "ℳ"),
    ("phone", "☎"),
    ("pitchfork", "⋔"),
    ("planck", "ℏ"),
    ("planckh", "ℎ"),
    ("plankv", "ℏ"),
    ("plusb", "⊞"),
    ("plusdo", "∔"),
    ("plusmn", "±"),
    ("pm", "±"),
    ("pound", "£"),
    ("pr", "≺"),
    ("prcue", "≼"),
    ("prec", "≺"),
    ("preccurlyeq", "≼"),
    ("precnsim", "⋨"),
    ("precsim", "≾"),
    ("prime", "′"),
    ("primes", "ℙ"),
    ("prnsim", "⋨"),
    ("prod", "∏"),
    ("profalar", "⌮"),
    ("profline", "⌒"),
    ("profsurf", "⌓"),
    ("prop", "∝"),
    ("propto", "∝"),
    ("prsim", "≾"),
    ("prurel", "⊰"),
    ("puncsp", "\u{2008}"),
    ("qprime", "⁗"),
    ("quaternions", "ℍ"),
    ("questeq", "≟"),
    ("quot", "\""),
    ("rAarr", "⇛"),
    ("rArr", "⇒"),
    ("radic", "√"),
    ("raquo", "»"),
    ("rarr", "→"),
    ("rarrb", "⇥"),
    ("rarrhk", "↪"),
    ("rarrlp", "↬"),
    ("rarrtl", "↣"),
    ("rarrw", "↝"),
    ("ratio", "∶"),
    ("rationals", "ℚ"),
    ("rbbrk", "❳"),
    ("rceil", "⌉"),
    ("rdquo", "”"),
    ("rdquor", "”"),
    ("rdsh", "↳"),
    ("real", "ℜ"),
    ("realine", "ℛ"),
    ("realpart", "ℜ"),
    ("reals", "ℝ"),
    ("rect", "▭"),
    ("reg", "®"),
    ("rfloor", "⌋"),
    ("rhard", "⇁"),
    ("rharu", "⇀"),
    ("rightarrow", "→"),
    ("rightarrowtail", "↣"),
    ("rightharpoondown", "⇁"),
    ("rightharpoonup", "⇀"),
    ("rightleftarrows", "⇄"),
    ("rightleftharpoons", "⇌"),
    ("rightrightarrows", "⇉"),
    ("rightsquigarrow", "↝"),
    ("rightthreetimes", "⋌"),
    ("risingdotseq", "≓"),
    ("rlarr", "⇄"),
    ("rlhar", "⇌"),
    ("rlm", "\u{200f}"),
    ("rmoust", "⎱"),
    ("rmoustache", "⎱"),
    ("roarr", "⇾"),
    ("rrarr", "⇉"),
    ("rsaquo", "›"),
    ("rsh", "↱"),
    ("rsquo", "’"),
    ("rsquor", "’"),
    ("rthree", "⋌"),
    ("rtimes", "⋊"),
    ("rtri", "▹"),
    ("rtrie", "⊵"),
    ("rtrif", "▸"),
    ("rx", "℞"),
    ("sbquo", "‚"),
    ("sc", "≻"),
    ("sccue", "≽"),
    ("scnsim", "⋩"),
    ("scsim", "≿"),
    ("sdot", "⋅"),
    ("sdotb", "⊡"),
    ("seArr", "⇘"),
    ("searr", "↘"),
    ("searrow", "↘"),
    ("sect", "§"),
    ("setminus", "∖"),
    ("setmn", "∖"),
    ("sext", "✶"),
    ("sfrown", "⌢"),
    ("sharp", "♯"),
    ("shortmid", "∣"),
    ("shortparallel", "∥"),
    ("shy", "\u{ad}"),
    ("sim", "∼"),
    ("sime", "≃"),
    ("simeq", "≃"),
    ("simne", "≆"),
    ("slarr", "←"),
    ("smallsetminus", "∖"),
    ("smid", "∣"),
    ("smile", "⌣"),
    ("solbar", "⌿"),
    ("spades", "♠"),
    ("spadesuit", "♠"),
    ("spar", "∥"),
    ("sqcap", "⊓"),
    ("sqcup", "⊔"),
    ("sqsub", "⊏"),
    ("sqsube", "⊑"),
    ("sqsubset", "⊏"),
    ("sqsubseteq", "⊑"),
    ("sqsup", "⊐"),
    ("sqsupe", "⊒"),
    ("sqsupset", "⊐"),
    ("sqsupseteq", "⊒"),
    ("squ", "□"),
    ("square", "□"),
    ("squarf", "▪"),
    ("squf", "▪"),
    ("srarr", "→"),
    ("ssetmn", "∖"),
    ("ssmile", "⌣"),
    ("sstarf", "⋆"),
    ("star", "☆"),
    ("starf", "★"),
    ("strns", "¯"),
    ("sub", "⊂"),
    ("sube", "⊆"),
    ("subne", "⊊"),
    ("subset", "⊂"),
    ("subseteq", "⊆"),
    ("subsetneq", "⊊"),
    ("succ", "≻"),
    ("succcurlyeq", "≽"),
    ("succnsim", "⋩"),
    ("succsim", "≿"),
    ("sum", "∑"),
    ("sung", "♪"),
    ("sup", "⊃"),
    ("sup1", "¹"),
    ("sup2", "²"),
    ("sup3", "³"),
    ("supe", "⊇"),
    ("supne", "⊋"),
    ("supset", "⊃"),
    ("supseteq", "⊇"),
    ("supsetneq", "⊋"),
    ("swArr", "⇙"),
    ("swarr", "↙"),
    ("swarrow", "↙"),
    ("szlig", "ß"),
    ("target", "⌖"),
    ("tbrk", "⎴"),
    ("telrec", "⌕"),
    ("there4", "∴"),
    ("therefore", "∴"),
    ("thickapprox", "≈"),
    ("thicksim", "∼"),
    ("thinsp", "\u{2009}"),
    ("thkap", "≈"),
    ("thksim", "∼"),
    ("thorn", "þ"),
    ("times", "×"),
    ("timesb", "⊠"),
    ("tint", "∭"),
    ("top", "⊤"),
    ("topbot", "⌶"),
    ("tprime", "‴"),
    ("trade", "™"),
    ("triangle", "▵"),
    ("triangledown", "▿"),
    ("triangleleft", "◃"),
    ("trianglelefteq", "⊴"),
    ("triangleq", "≜"),
    ("triangleright", "▹"),
    ("trianglerighteq", "⊵"),
    ("tridot", "◬"),
    ("trie", "≜"),
    ("trpezium", "⏢"),
    ("twixt", "≬"),
    ("twoheadleftarrow", "↞"),
    ("twoheadrightarrow", "↠"),
    ("uArr", "⇑"),
    ("uacute", "ú"),
    ("uarr", "↑"),
    ("ucirc", "û"),
    ("udarr", "⇅"),
    ("ugrave", "ù"),
    ("uharl", "↿"),
    ("uharr", "↾"),
    ("ulcorn", "⌜"),
    ("ulcorner", "⌜"),
    ("ulcrop", "⌏"),
    ("ultri", "◸"),
    ("uml", "¨"),
    ("uparrow", "↑"),
    ("updownarrow", "↕"),
    ("upharpoonleft", "↿"),
    ("upharpoonright", "↾"),
    ("uplus", "⊎"),
    ("upuparrows", "⇈"),
    ("urcorn", "⌝"),
    ("urcorner", "⌝"),
    ("urcrop", "⌎"),
    ("urtri", "◹"),
    ("utdot", "⋰"),
    ("utri", "▵"),
    ("utrif", "▴"),
    ("uuarr", "⇈"),
    ("uuml", "ü"),
    ("vArr", "⇕"),
    ("vDash", "⊨"),
    ("varnothing", "∅"),
    ("varpropto", "∝"),
    ("varr", "↕"),
    ("vartriangleleft", "⊲"),
    ("vartriangleright", "⊳"),
    ("vdash", "⊢"),
    ("vee", "∨"),
    ("veebar", "⊻"),
    ("veeeq", "≚"),
    ("vellip", "⋮"),
    ("vltri", "⊲"),
    ("vprop", "∝"),
    ("vrtri", "⊳"),
    ("wedge", "∧"),
    ("wedgeq", "≙"),
    ("weierp", "℘"),
    ("wp", "℘"),
    ("wr", "≀"),
    ("wreath", "≀"),
    ("xcap", "⋂"),
    ("xcirc", "◯"),
    ("xcup", "⋃"),
    ("xdtri", "▽"),
    ("xnis", "⋻"),
    ("xutri", "△"),
    ("xvee", "⋁"),
    ("xwedge", "⋀"),
    ("yacute", "ý"),
    ("yen", "¥"),
    ("yuml", "ÿ"),
    ("zeetrf", "ℨ"),
    ("zigrarr", "⇝"),
    ("zwj", "\u{200d}"),
    ("zwnj", "\u{200c}"),
];

fn decode_entity(name: &str) -> Option<String> {
    if let Some(number) = name.strip_prefix('#') {
        let code = if let Some(hex) = number.strip_prefix(['x', 'X']) {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            number.parse::<u32>().ok()?
        };
        return char::from_u32(code).map(String::from);
    }
    NAMED_ENTITIES
        .binary_search_by(|(known, _)| (*known).cmp(name))
        .ok()
        .map(|index| NAMED_ENTITIES[index].1.to_owned())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{attributes, image_link, iso_day, iso_utc, number, plain_text, text, unwrap};

    #[test]
    fn unwraps_the_jaxb_wrappers() {
        let raw = json!({
            "{http://x/ad/v1}ad": {
                "name": "n",
                "declaredType": "t",
                "scope": "s",
                "value": {"id": "1", "title": {"value": "T"}, "phone": {}}
            }
        });
        assert_eq!(
            unwrap(&raw),
            json!({"ad": {"id": "1", "title": "T", "phone": {}}})
        );
    }

    #[test]
    fn reads_scalars_like_the_reference() {
        assert_eq!(text(&json!({})), None);
        assert_eq!(text(&json!("  ")), None);
        assert_eq!(text(&json!("a &#x2F; b")).as_deref(), Some("a / b"));
        assert_eq!(number(&json!("150000")), Some(150000.0));
        assert_eq!(number(&json!("65,5")), Some(65.5));
        assert_eq!(number(&json!({})), None);
        assert_eq!(
            iso_utc(&json!("2026-10-05T11:48:12.000+0200")).as_deref(),
            Some("2026-10-05T09:48:12Z")
        );
        assert_eq!(
            iso_utc(&json!("2025-12-16T08:18:47.000+0100")).as_deref(),
            Some("2025-12-16T07:18:47Z")
        );
        assert_eq!(
            iso_day(&json!("2023-08-19T17:08:19.000+0200")).as_deref(),
            Some("2023-08-19")
        );
        assert_eq!(
            plain_text(&json!("a<br />b&#x2F;c<b>d</b>")).as_deref(),
            Some("a\nb/cd")
        );
        assert_eq!(
            image_link(&json!("https://img/x?rule=$_{imageId}.JPG"), "57").as_deref(),
            Some("https://img/x?rule=$_57.JPG")
        );
        assert_eq!(
            image_link(&json!("https://img/x?rule=$_2.AUTO"), "57").as_deref(),
            Some("https://img/x?rule=$_57.AUTO")
        );
    }

    #[test]
    fn decodes_named_entities_like_the_reference() {
        // Live ad descriptions carry named entities beyond the HTML 4 core set; the reference
        // decodes them with `html.unescape`, so every name it knows must decode the same way.
        assert_eq!(
            text(&json!(
                "24 &sect; &lowast; &euml; &rarr; &euro; &ndash; &le; &check; &quot;"
            ))
            .as_deref(),
            Some("24 § ∗ ë → € – ≤ ✓ \"")
        );
        assert_eq!(
            plain_text(&json!("Garten&nbsp;&hellip;")).as_deref(),
            Some("Garten\u{a0}…")
        );
        // Unknown names stay as written, numeric references keep working.
        assert_eq!(
            text(&json!("&nope; &#x2F; &#47;")).as_deref(),
            Some("&nope; / /")
        );
    }

    #[test]
    fn multi_valued_attributes_stay_arrays() {
        // No live ad in the 2026-12-14 sample carried more than one value, so this pins the
        // schema-shaped branch: `value` and `raw_value` become arrays of the same length.
        let ad = json!({
            "attributes": {"attribute": [{
                "name": "unterricht.sprachen",
                "localized-label": "Sprachen",
                "type": "ENUM",
                "unit": "",
                "value": [
                    {"value": "englisch", "localized-label": "Englisch"},
                    {"value": "spanisch", "localized-label": "Spanisch"},
                    {"value": ""}
                ]
            }]}
        });
        assert_eq!(
            attributes(&ad),
            vec![json!({
                "key": "unterricht.sprachen",
                "name": "Sprachen",
                "value": ["Englisch", "Spanisch"],
                "raw_value": ["englisch", "spanisch"],
                "unit": null
            })]
        );
    }
}
