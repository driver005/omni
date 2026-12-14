//! Query extraction and validation for the upstream routes.
//!
//! Mirrors the reference marshmallow schemas: whitespace-collapsed strings, flags
//! (`true/false`, `1/0`, `yes/no`, `on/off`), case-insensitive choices, prices that accept `12,50`,
//! page windows, and rejection of unknown params (a typo must not silently no-op).

use crate::api::pagination::QueryMap;

use super::error::UpstreamError;
use super::links;
use super::refs::{self, CategoryRef, LocationRef, QueryRef, StoreRef};

/// Search sorts, public name -> upstream token.
pub const SORTS: &[(&str, &str)] = &[
    ("newest", "newest"),
    ("price_asc", "price_asc"),
    ("price_desc", "price_desc"),
    ("distance", "distance"),
];

/// Inventory sorts (no distance: a seller's or store's stock has no search origin).
pub const INVENTORY_SORTS: &[(&str, &str)] = &[
    ("newest", "newest"),
    ("price_asc", "price_asc"),
    ("price_desc", "price_desc"),
];

/// Seller types.
pub const SELLER_TYPES: &[(&str, &str)] = &[("private", "private"), ("commercial", "commercial")];

/// Ad types.
pub const AD_TYPES: &[(&str, &str)] = &[("offer", "offer"), ("wanted", "wanted")];

/// Car fuels.
pub const CAR_FUELS: &[(&str, &str)] = &[
    ("petrol", "benzin"),
    ("diesel", "diesel"),
    ("cng", "cng"),
    ("lpg", "lpg"),
    ("hybrid", "hybrid"),
    ("electric", "elektro"),
    ("other", "andere"),
];

/// Car transmissions.
pub const CAR_TRANSMISSIONS: &[(&str, &str)] = &[("automatic", "automatik"), ("manual", "manuell")];

/// Car body types.
pub const CAR_BODY_TYPES: &[(&str, &str)] = &[
    ("small_car", "kleinwagen"),
    ("sedan", "limousine"),
    ("estate", "kombi"),
    ("convertible", "cabrio"),
    ("suv", "suv"),
    ("van", "bus"),
    ("coupe", "coupe"),
    ("other", "andere"),
];

/// Car colours.
pub const CAR_COLORS: &[(&str, &str)] = &[
    ("beige", "beige"),
    ("blue", "blau"),
    ("brown", "braun"),
    ("yellow", "gelb"),
    ("gold", "gold"),
    ("grey", "grau"),
    ("green", "grün"),
    ("orange", "orange"),
    ("red", "rot"),
    ("black", "schwarz"),
    ("silver", "silber"),
    ("purple", "violet"),
    ("white", "weiß"),
    ("other", "sonstige"),
];

/// Car damage states.
pub const CAR_CONDITIONS: &[(&str, &str)] = &[("undamaged", "nein"), ("damaged", "ja")];

/// Real-estate presets.
pub const REAL_ESTATE_TYPES: &[(&str, &str)] = &[
    ("apartment_rent", "apartment_rent"),
    ("apartment_buy", "apartment_buy"),
    ("house_rent", "house_rent"),
    ("house_buy", "house_buy"),
];

/// Real-estate features accepted by the `features` comma list.
pub const REAL_ESTATE_FEATURES: &[&str] = &[
    "furnished",
    "balcony",
    "terrace",
    "built_in_kitchen",
    "bathtub",
    "guest_wc",
    "barrier_free",
    "floor_heating",
    "old_building",
    "new_building",
    "lift",
    "celler_loft",
    "garage",
    "garden",
    "pets_allowed",
    "wg_possible",
    "wbs",
    "grannyflat",
    "historical",
    "rented",
];

/// Job field presets, public name -> category id.
pub const JOB_FIELDS: &[(&str, &str)] = &[
    ("apprenticeship", "118"),
    ("construction_trades", "111"),
    ("office_admin", "114"),
    ("hospitality_tourism", "110"),
    ("customer_service", "105"),
    ("mini_side_jobs", "107"),
    ("internships", "125"),
    ("social_care", "123"),
    ("transport_logistics", "247"),
    ("sales", "117"),
    ("other", "109"),
];

/// Hard page-size cap.
pub const PAGE_SIZE_MAX: i64 = 100;
/// Highest reachable result offset of any search.
pub const WINDOW: i64 = 10_000;
/// Maximum listings a batch call accepts.
pub const BATCH_MAX: usize = 20;
/// Maximum listings a views call accepts.
pub const VIEWS_MAX: usize = 50;
/// Default page size.
pub const DEFAULT_PAGE_SIZE: i64 = 25;

/// Upper bound for free-text values whose schema sets no explicit cap.
const TEXT_MAX: usize = 10_000;

/// The query string of one request, as unicode strings (first value wins).
#[derive(Debug, Clone, Default)]
pub struct Params {
    values: QueryMap,
}

impl Params {
    /// Parses a raw query string; `+` and `%xx` are decoded.
    #[must_use]
    pub fn parse(raw: Option<&str>) -> Self {
        let mut values = QueryMap::new();
        if let Some(raw) = raw {
            for (key, value) in url::form_urlencoded::parse(raw.as_bytes()) {
                values
                    .entry(key.into_owned())
                    .or_insert_with(|| value.into_owned());
            }
        }
        Self { values }
    }

    /// Builds params from an already-parsed map.
    #[must_use]
    pub fn from_map(values: QueryMap) -> Self {
        Self { values }
    }

    /// The raw values, in key order.
    #[must_use]
    pub fn map(&self) -> &QueryMap {
        &self.values
    }

    /// Raw values without the empty ones, for the pagination links.
    #[must_use]
    pub fn links_map(&self) -> QueryMap {
        self.values
            .iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }

    /// Rejects every param the endpoint does not know.
    ///
    /// # Errors
    ///
    /// Returns a validation error naming the first unknown param.
    pub fn only(&self, allowed: &[&str]) -> Result<(), UpstreamError> {
        for key in self.values.keys() {
            if !allowed.contains(&key.as_str()) {
                return Err(UpstreamError::invalid(key, "Unknown field."));
            }
        }
        Ok(())
    }

    fn raw(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    /// Optional stripped, whitespace-collapsed string.
    ///
    /// # Errors
    ///
    /// Returns a validation error when the value is longer than `max` characters.
    pub fn text(&self, key: &str, max: usize) -> Result<Option<String>, UpstreamError> {
        let Some(raw) = self.raw(key) else {
            return Ok(None);
        };
        let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if collapsed.is_empty() {
            return Ok(None);
        }
        if collapsed.chars().count() > max {
            return Err(UpstreamError::invalid(
                key,
                format!("Longer than {max} characters."),
            ));
        }
        Ok(Some(collapsed))
    }

    /// Required stripped string.
    ///
    /// # Errors
    ///
    /// Returns a validation error when the value is missing, blank or too long.
    pub fn required_text(&self, key: &str, max: usize) -> Result<String, UpstreamError> {
        if self.raw(key).is_none() {
            return Err(UpstreamError::invalid(
                key,
                "Missing data for required field.",
            ));
        }
        self.text(key, max)?
            .ok_or_else(|| UpstreamError::invalid(key, "Must not be empty."))
    }

    /// Optional integer in `min..=max`.
    ///
    /// # Errors
    ///
    /// Returns a validation error for a non-integer or an out-of-range value.
    pub fn integer(&self, key: &str, min: i64, max: i64) -> Result<Option<i64>, UpstreamError> {
        let Some(raw) = self.raw(key) else {
            return Ok(None);
        };
        let trimmed = raw.trim();
        let parsed = trimmed.parse::<i64>().ok().or_else(|| {
            trimmed
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite() && value.fract() == 0.0)
                .map(|value| value as i64)
        });
        let Some(value) = parsed else {
            return Err(UpstreamError::invalid(key, "Not a valid integer."));
        };
        if value < min || value > max {
            return Err(UpstreamError::invalid(key, range_message(min, Some(max))));
        }
        Ok(Some(value))
    }

    /// Required integer in `min..=max`.
    ///
    /// # Errors
    ///
    /// Returns a validation error when the value is missing or invalid.
    pub fn required_integer(&self, key: &str, min: i64, max: i64) -> Result<i64, UpstreamError> {
        self.integer(key, min, max)?
            .ok_or_else(|| UpstreamError::invalid(key, "Missing data for required field."))
    }

    /// Optional number (accepts `12,50`) within the given bounds.
    ///
    /// # Errors
    ///
    /// Returns a validation error for a non-number or an out-of-range value.
    pub fn float(
        &self,
        key: &str,
        min: Option<f64>,
        max: Option<f64>,
    ) -> Result<Option<f64>, UpstreamError> {
        let Some(raw) = self.raw(key) else {
            return Ok(None);
        };
        let parsed = raw.trim().replace(',', ".").parse::<f64>().ok();
        let Some(value) = parsed.filter(|value| value.is_finite()) else {
            return Err(UpstreamError::invalid(key, "Not a valid number."));
        };
        let below = min.is_some_and(|min| value < min);
        let above = max.is_some_and(|max| value > max);
        if below || above {
            return Err(UpstreamError::invalid(key, float_range_message(min, max)));
        }
        Ok(Some(value))
    }

    /// Required number within the given bounds.
    ///
    /// # Errors
    ///
    /// Returns a validation error when the value is missing or invalid.
    pub fn required_float(
        &self,
        key: &str,
        min: Option<f64>,
        max: Option<f64>,
    ) -> Result<f64, UpstreamError> {
        self.float(key, min, max)?
            .ok_or_else(|| UpstreamError::invalid(key, "Missing data for required field."))
    }

    /// Optional price bound (non-negative).
    ///
    /// # Errors
    ///
    /// Returns a validation error for a negative or non-numeric value.
    pub fn price(&self, key: &str) -> Result<Option<f64>, UpstreamError> {
        self.float(key, Some(0.0), None)
    }

    /// Optional boolean flag.
    ///
    /// # Errors
    ///
    /// Returns a validation error for a value that is not a flag.
    pub fn flag(&self, key: &str) -> Result<Option<bool>, UpstreamError> {
        let Some(raw) = self.raw(key) else {
            return Ok(None);
        };
        match raw.trim().to_lowercase().as_str() {
            "true" | "1" | "yes" | "y" | "on" => Ok(Some(true)),
            "false" | "0" | "no" | "n" | "off" | "" => Ok(Some(false)),
            _ => Err(UpstreamError::invalid(key, "Must be true or false.")),
        }
    }

    /// Optional case-insensitive choice, returned as its upstream token.
    ///
    /// # Errors
    ///
    /// Returns a validation error listing the accepted values.
    pub fn choice(
        &self,
        key: &str,
        table: &[(&str, &str)],
    ) -> Result<Option<String>, UpstreamError> {
        let Some(value) = self.text(key, TEXT_MAX)? else {
            return Ok(None);
        };
        let lower = value.to_lowercase();
        match table.iter().find(|(name, _)| name.to_lowercase() == lower) {
            Some((_, token)) => Ok(Some((*token).to_owned())),
            None => {
                let allowed = table
                    .iter()
                    .map(|(name, _)| name.to_lowercase())
                    .collect::<Vec<_>>()
                    .join(", ");
                Err(UpstreamError::invalid(
                    key,
                    format!("Must be one of: {allowed}."),
                ))
            }
        }
    }

    /// A comma-separated list of allowed values (trimmed, deduped, order kept).
    ///
    /// # Errors
    ///
    /// Returns a validation error for a value outside `allowed` or more than `max_items` values.
    pub fn comma_list(
        &self,
        key: &str,
        allowed: &[&str],
        max_items: usize,
    ) -> Result<Option<Vec<String>>, UpstreamError> {
        let Some(raw) = self.raw(key) else {
            return Ok(None);
        };
        let mut items: Vec<String> = Vec::new();
        for part in raw.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let Some(canonical) = allowed
                .iter()
                .find(|value| value.eq_ignore_ascii_case(part))
            else {
                return Err(UpstreamError::invalid(
                    key,
                    format!("'{part}' is not one of: {}.", allowed.join(", ")),
                ));
            };
            if !items.iter().any(|known| known == canonical) {
                items.push((*canonical).to_owned());
            }
        }
        if items.is_empty() {
            return Ok(None);
        }
        if items.len() > max_items {
            return Err(UpstreamError::invalid(
                key,
                format!("At most {max_items} values."),
            ));
        }
        Ok(Some(items))
    }

    /// The `filters` param: `key:value` pairs, ranges as `low,high`.
    ///
    /// # Errors
    ///
    /// Returns a validation error for a malformed pair or filter name.
    pub fn filters(&self, key: &str) -> Result<Vec<(String, String)>, UpstreamError> {
        match self.raw(key) {
            Some(raw) if !raw.is_empty() => links::parse_filters(raw).map_err(UpstreamError::from),
            _ => Ok(Vec::new()),
        }
    }

    /// A comma-separated list of listing ids / links, deduped, order kept.
    ///
    /// # Errors
    ///
    /// Returns a validation error for a bad entry, an empty list or too many listings.
    pub fn listings(&self, key: &str, max_items: usize) -> Result<Vec<String>, UpstreamError> {
        let raw = self.required_text(key, TEXT_MAX)?;
        let mut ids: Vec<String> = Vec::new();
        for part in raw.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let id = refs::listing(part).map_err(|error| {
                UpstreamError::invalid(key, format!("'{part}': {}", message_of(&error)))
            })?;
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        if ids.is_empty() {
            return Err(UpstreamError::invalid(key, "Must not be empty."));
        }
        if ids.len() > max_items {
            return Err(UpstreamError::invalid(
                key,
                format!("At most {max_items} listings per call."),
            ));
        }
        Ok(ids)
    }

    /// Required `listing` reference.
    ///
    /// # Errors
    ///
    /// Returns a validation error when the value does not resolve to a listing id.
    pub fn listing(&self, key: &str) -> Result<String, UpstreamError> {
        let value = self.required_text(key, TEXT_MAX)?;
        refs::listing(&value).map_err(|error| UpstreamError::invalid(key, message_of(&error)))
    }

    /// Required `seller` reference.
    ///
    /// # Errors
    ///
    /// Returns a validation error when the value does not resolve to a user id.
    pub fn seller(&self, key: &str) -> Result<String, UpstreamError> {
        let value = self.required_text(key, TEXT_MAX)?;
        refs::seller(&value).map_err(|error| UpstreamError::invalid(key, message_of(&error)))
    }

    /// Required `store` reference.
    ///
    /// # Errors
    ///
    /// Returns a validation error when the value is not an id, slug or store link.
    pub fn store(&self, key: &str) -> Result<StoreRef, UpstreamError> {
        let value = self.required_text(key, TEXT_MAX)?;
        refs::store(&value).map_err(|error| UpstreamError::invalid(key, message_of(&error)))
    }

    /// Optional `category` reference.
    ///
    /// # Errors
    ///
    /// Returns a validation error for a link that carries no category.
    pub fn category(&self, key: &str) -> Result<Option<CategoryRef>, UpstreamError> {
        let Some(value) = self.text(key, TEXT_MAX)? else {
            return Ok(None);
        };
        refs::category(&value)
            .map(Some)
            .map_err(|error| UpstreamError::invalid(key, message_of(&error)))
    }

    /// Optional `location` reference.
    ///
    /// # Errors
    ///
    /// Returns a validation error for a link that carries no location.
    pub fn location(&self, key: &str) -> Result<Option<LocationRef>, UpstreamError> {
        let Some(value) = self.text(key, TEXT_MAX)? else {
            return Ok(None);
        };
        refs::location(&value)
            .map(Some)
            .map_err(|error| UpstreamError::invalid(key, message_of(&error)))
    }

    /// Optional `query` that also accepts a search link.
    ///
    /// # Errors
    ///
    /// Returns a validation error for a link that carries no search.
    pub fn search_query(&self, key: &str, max: usize) -> Result<Option<QueryRef>, UpstreamError> {
        let Some(value) = self.text(key, max)? else {
            return Ok(None);
        };
        refs::query(&value)
            .map(Some)
            .map_err(|error| UpstreamError::invalid(key, message_of(&error)))
    }

    /// Enforces `page * page_size <= WINDOW`.
    ///
    /// # Errors
    ///
    /// Returns a client error when the window is exceeded.
    pub fn check_window(&self, page: i64, page_size: i64) -> Result<(), UpstreamError> {
        if page * page_size > WINDOW {
            return Err(UpstreamError::client(format!(
                "Kleinanzeigen serves the first {WINDOW} results of a search: \
                 page x page_size must stay at or below {WINDOW}."
            )));
        }
        Ok(())
    }
}

/// The user-facing text of an internal error.
#[must_use]
pub fn message_of(error: &crate::error::AppError) -> String {
    match error {
        crate::error::AppError::BadRequest(message)
        | crate::error::AppError::NotFound(message)
        | crate::error::AppError::Parse(message)
        | crate::error::AppError::Blocked(message)
        | crate::error::AppError::Ai(message) => message.clone(),
        other => other.to_string(),
    }
}

fn range_message(min: i64, max: Option<i64>) -> String {
    match max {
        Some(max) => {
            format!("Must be greater than or equal to {min} and less than or equal to {max}.")
        }
        None => format!("Must be greater than or equal to {min}."),
    }
}

fn float_range_message(min: Option<f64>, max: Option<f64>) -> String {
    match (min, max) {
        (Some(min), Some(max)) => {
            format!("Must be greater than or equal to {min} and less than or equal to {max}.")
        }
        (Some(min), None) => format!("Must be greater than or equal to {min}."),
        (None, Some(max)) => format!("Must be less than or equal to {max}."),
        (None, None) => "Invalid value.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::Params;

    #[test]
    fn rejects_unknown_and_out_of_range_params() {
        let params = Params::parse(Some("foo=1&page_size=101"));
        assert!(params.only(&["page_size"]).is_err());
        let params = Params::parse(Some("page_size=101"));
        assert!(params.integer("page_size", 1, 100).is_err());
        let params = Params::parse(Some("page=101&page_size=100"));
        assert!(params.check_window(101, 100).is_err());
        let params = Params::parse(Some("latitude=52"));
        assert_eq!(
            params
                .float("latitude", Some(-90.0), Some(90.0))
                .expect("range"),
            Some(52.0)
        );
    }

    #[test]
    fn reads_flags_choices_and_prices() {
        let params = Params::parse(Some("has_shipping=1&sort=PRICE_ASC&min_price=12,50"));
        assert_eq!(params.flag("has_shipping").expect("flag"), Some(true));
        assert_eq!(
            params
                .choice("sort", super::SORTS)
                .expect("choice")
                .as_deref(),
            Some("price_asc")
        );
        assert_eq!(params.price("min_price").expect("price"), Some(12.5));
    }

    #[test]
    fn maps_every_choice_table() {
        let params = Params::parse(Some(
            "fuel=Electric&transmission=automatic&body_type=estate&color=green&condition=undamaged",
        ));
        assert_eq!(
            params
                .choice("fuel", super::CAR_FUELS)
                .expect("fuel")
                .as_deref(),
            Some("elektro")
        );
        assert_eq!(
            params
                .choice("transmission", super::CAR_TRANSMISSIONS)
                .expect("transmission")
                .as_deref(),
            Some("automatik")
        );
        assert_eq!(
            params
                .choice("body_type", super::CAR_BODY_TYPES)
                .expect("body")
                .as_deref(),
            Some("kombi")
        );
        assert_eq!(
            params
                .choice("color", super::CAR_COLORS)
                .expect("color")
                .as_deref(),
            Some("grün")
        );
        assert_eq!(
            params
                .choice("condition", super::CAR_CONDITIONS)
                .expect("condition")
                .as_deref(),
            Some("nein")
        );
        let params = Params::parse(Some("field=sales&type=house_buy"));
        assert_eq!(
            params
                .choice("field", super::JOB_FIELDS)
                .expect("field")
                .as_deref(),
            Some("117")
        );
        assert_eq!(
            params
                .choice("type", super::REAL_ESTATE_TYPES)
                .expect("type")
                .as_deref(),
            Some("house_buy")
        );
    }

    #[test]
    fn parses_listing_lists() {
        let params = Params::parse(Some("listings=1,%202,2"));
        assert_eq!(
            params.listings("listings", 20).expect("ids"),
            vec!["1".to_owned(), "2".to_owned()]
        );
        let too_many = (1..=21)
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let params = Params::parse(Some(&format!("listings={too_many}")));
        assert!(params.listings("listings", 20).is_err());
    }
}
