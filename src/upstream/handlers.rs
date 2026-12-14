//! The nineteen upstream endpoints.
//!
//! Every handler follows the reference shape: validate the query, resolve the refs, fetch the app
//! API through [`ApiSource`], normalize, and lift the pagination block to the top level. The
//! `route_*` functions are the axum entry points; the plain functions are the testable core.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::extract::{RawQuery, State};
use axum::http::{HeaderMap, Uri};
use axum::Json;
use serde_json::{json, Map, Value};

use crate::api::pagination::Pagination;
use crate::error::AppError;
use crate::state::AppState;

use super::error::UpstreamError;
use super::fetch;
use super::links::SearchLink;
use super::lookup;
use super::normalize;
use super::params::{
    Errors, Params, AD_TYPES, BATCH_MAX, CAR_BODY_TYPES, CAR_COLORS, CAR_CONDITIONS, CAR_FUELS,
    CAR_TRANSMISSIONS, DEFAULT_PAGE_SIZE, INVENTORY_SORTS, JOB_FIELDS, PAGE_SIZE_MAX,
    REAL_ESTATE_FEATURES, REAL_ESTATE_TYPES, SELLER_TYPES, SORTS, VIEWS_MAX, WINDOW,
};
use super::refs::{LocationRef, QueryRef};
use super::source::{ApiSource, ClientSource};

/// Maximum similar listings the site's block is trimmed to.
const SIMILAR_MAX: usize = 12;
/// Cars category.
const CARS_CATEGORY: &str = "216";
/// All-jobs category.
const JOBS_CATEGORY: &str = "102";
/// Public real-estate type -> (category id, attribute prefix).
const REAL_ESTATE: &[(&str, &str, &str)] = &[
    ("apartment_rent", "203", "wohnung_mieten"),
    ("apartment_buy", "196", "wohnung_kaufen"),
    ("house_rent", "205", "haus_mieten"),
    ("house_buy", "208", "haus_kaufen"),
];

const SEARCH_ALLOWED: &[&str] = &[
    "query",
    "category",
    "location",
    "radius",
    "latitude",
    "longitude",
    "min_price",
    "max_price",
    "free_only",
    "sort",
    "seller_type",
    "ad_type",
    "has_shipping",
    "has_photos",
    "buy_now_only",
    "include_top_ads",
    "filters",
    "page",
    "page_size",
];

const SELLER_LISTINGS_ALLOWED: &[&str] = &[
    "seller",
    "query",
    "category",
    "min_price",
    "max_price",
    "sort",
    "page",
    "page_size",
];

const STORE_LISTINGS_ALLOWED: &[&str] = &[
    "store",
    "query",
    "category",
    "min_price",
    "max_price",
    "sort",
    "page",
    "page_size",
];

const CARS_ALLOWED: &[&str] = &[
    "query",
    "location",
    "radius",
    "seller_type",
    "sort",
    "page",
    "page_size",
    "make",
    "model",
    "fuel",
    "transmission",
    "body_type",
    "color",
    "condition",
    "min_year",
    "max_year",
    "min_mileage",
    "max_mileage",
    "min_power",
    "max_power",
    "min_price",
    "max_price",
    "has_photos",
    "filters",
];

const REAL_ESTATE_ALLOWED: &[&str] = &[
    "query",
    "location",
    "radius",
    "seller_type",
    "sort",
    "page",
    "page_size",
    "type",
    "min_price",
    "max_price",
    "min_rooms",
    "max_rooms",
    "min_area",
    "max_area",
    "min_plot_area",
    "max_plot_area",
    "min_year_built",
    "max_year_built",
    "property_type",
    "features",
    "has_photos",
    "filters",
];

const JOBS_ALLOWED: &[&str] = &[
    "query",
    "location",
    "radius",
    "seller_type",
    "sort",
    "page",
    "page_size",
    "field",
    "ad_type",
];

// ---- shared plumbing ------------------------------------------------------------------------

/// One `ads.json` page plus the numbers the pagination block needs.
struct SearchOutcome {
    rows: Vec<Value>,
    histogram: Vec<Value>,
    total: i64,
    page: i64,
    page_size: i64,
}

/// The resolved inputs of one `run_search` call.
#[derive(Default)]
struct SearchArgs {
    keywords: Option<String>,
    category_id: Option<String>,
    location_id: Option<String>,
    radius: Option<f64>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    min_price: Option<f64>,
    max_price: Option<f64>,
    free_only: Option<bool>,
    sort: Option<String>,
    seller_type: Option<String>,
    ad_type: Option<String>,
    has_shipping: Option<bool>,
    has_photos: Option<bool>,
    buy_now_only: Option<bool>,
    include_top_ads: Option<bool>,
    attrs: Vec<(String, String)>,
    user_id: Option<String>,
    store_id: Option<String>,
    page: i64,
    page_size: i64,
    label: &'static str,
}

fn number_text(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 9.0e18 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

fn push_text(params: &mut Vec<(String, String)>, key: &str, value: Option<String>) {
    if let Some(value) = value {
        params.push((key.to_owned(), value));
    }
}

fn push_number(params: &mut Vec<(String, String)>, key: &str, value: Option<f64>) {
    if let Some(value) = value {
        params.push((key.to_owned(), number_text(value)));
    }
}

fn push_flag(params: &mut Vec<(String, String)>, key: &str, value: Option<bool>) {
    if value == Some(true) {
        params.push((key.to_owned(), "true".to_owned()));
    }
}

fn token_of(value: &Option<String>, table: &[(&str, &str)]) -> Option<String> {
    let value = value.as_deref()?;
    table
        .iter()
        .find(|(name, _)| *name == value)
        .map(|(_, token)| (*token).to_owned())
}

/// One `ads.json` search: validates the search rules, builds the upstream params and normalizes the
/// page.
async fn run_search<S: ApiSource + ?Sized>(
    source: &S,
    args: SearchArgs,
) -> Result<SearchOutcome, UpstreamError> {
    if args.page * args.page_size > WINDOW {
        return Err(UpstreamError::client(format!(
            "Kleinanzeigen serves the first {WINDOW} results of a search: \
             page x page_size must stay at or below {WINDOW}."
        )));
    }
    if args.latitude.is_none() != args.longitude.is_none() {
        return Err(UpstreamError::client(
            "Pass latitude and longitude together.".to_owned(),
        ));
    }
    let has_place = args.location_id.is_some() || args.latitude.is_some();
    if args.radius.is_some() && !has_place {
        return Err(UpstreamError::client(
            "radius needs a location (or latitude + longitude).".to_owned(),
        ));
    }
    if args.sort.as_deref() == Some("distance") && !has_place {
        return Err(UpstreamError::client(
            "sort=distance needs a location (or latitude + longitude).".to_owned(),
        ));
    }
    if let (Some(min), Some(max)) = (args.min_price, args.max_price) {
        if min > max {
            return Err(UpstreamError::client(
                "min_price is above max_price.".to_owned(),
            ));
        }
    }
    let (min_price, max_price) = if args.free_only == Some(true) {
        (Some(0.0), Some(0.0))
    } else {
        (args.min_price, args.max_price)
    };
    let radius = match (args.latitude, args.radius) {
        (Some(_), None) => Some(10.0),
        _ => args.radius,
    };
    let mut params: Vec<(String, String)> = Vec::new();
    push_text(&mut params, "q", args.keywords);
    push_text(&mut params, "categoryId", args.category_id);
    push_text(&mut params, "locationId", args.location_id);
    push_number(&mut params, "distance", radius);
    push_number(&mut params, "latitude", args.latitude);
    push_number(&mut params, "longitude", args.longitude);
    push_number(&mut params, "minPrice", min_price);
    push_number(&mut params, "maxPrice", max_price);
    push_text(
        &mut params,
        "adType",
        token_of(&args.ad_type, &[("offer", "OFFERED"), ("wanted", "WANTED")]),
    );
    push_text(
        &mut params,
        "posterType",
        token_of(
            &args.seller_type,
            &[("private", "PRIVATE"), ("commercial", "COMMERCIAL")],
        ),
    );
    if args.sort.as_deref() != Some("newest") {
        push_text(
            &mut params,
            "sortType",
            token_of(
                &args.sort,
                &[
                    ("newest", "DATE_DESCENDING"),
                    ("price_asc", "PRICE_ASCENDING"),
                    ("price_desc", "PRICE_DESCENDING"),
                    ("distance", "DISTANCE_ASCENDING"),
                ],
            ),
        );
    }
    push_flag(&mut params, "pictureRequired", args.has_photos);
    push_flag(&mut params, "buyNowOnly", args.buy_now_only);
    push_flag(&mut params, "shippable", args.has_shipping);
    push_flag(&mut params, "includeTopAds", args.include_top_ads);
    push_text(&mut params, "userIds", args.user_id);
    push_text(&mut params, "storeIds", args.store_id);
    params.push(("page".to_owned(), (args.page - 1).to_string()));
    params.push(("size".to_owned(), args.page_size.to_string()));
    for (key, value) in &args.attrs {
        params.push((format!("attr[{key}]"), value.clone()));
    }
    let raw = fetch::api(source, args.label, "ads.json", params).await?;
    let page = normalize::search_page(&raw);
    Ok(SearchOutcome {
        rows: page.rows,
        histogram: page.histogram,
        total: page.total,
        page: args.page,
        page_size: args.page_size,
    })
}

fn pagination_block(
    path: &str,
    params: &Params,
    page: i64,
    page_size: i64,
    total: i64,
    origin: &str,
) -> Pagination {
    let mut pagination = Pagination::build(
        Some(total),
        Some(page_size),
        page,
        normalize::total_pages(total, page_size, WINDOW),
        path,
        &params.links_ordered(),
    );
    pagination.next = pagination.next.map(|link| format!("{origin}{link}"));
    pagination.previous = pagination.previous.map(|link| format!("{origin}{link}"));
    pagination
}

fn merge_pagination(out: &mut Map<String, Value>, pagination: Pagination) {
    if let Value::Object(map) = pagination.to_value() {
        out.extend(map);
    }
}

/// Adds each category histogram bucket's name from the tree (missing names stay null).
async fn name_categories<S: ApiSource + ?Sized>(source: &S, histogram: &[Value]) -> Vec<Value> {
    let index = lookup::category_index(source).await.unwrap_or_default();
    histogram
        .iter()
        .map(|bucket| {
            let id = bucket.get("id").and_then(Value::as_str).unwrap_or_default();
            let name = index
                .iter()
                .find(|row| row.id == id)
                .and_then(|row| row.name.clone());
            json!({
                "id": id,
                "name": name,
                "count": bucket.get("count").cloned().unwrap_or(Value::Null),
            })
        })
        .collect()
}

/// One listing, 404 when it is gone.
async fn ad<S: ApiSource + ?Sized>(source: &S, id: &str) -> Result<Value, UpstreamError> {
    let raw = fetch::api_missing(
        source,
        "listing",
        &format!("ads/{id}.json"),
        Vec::new(),
        &format!("Listing {id} not found on Kleinanzeigen (deleted or expired)"),
    )
    .await?;
    normalize::listing(&raw)
        .ok_or_else(|| UpstreamError::not_found(format!("Listing {id} not found on Kleinanzeigen")))
}

/// View counts for a batch of ids; a failure propagates (`/listings/views` contract).
async fn view_counts<S: ApiSource + ?Sized>(
    source: &S,
    ids: &[String],
) -> Result<BTreeMap<String, i64>, UpstreamError> {
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let raw = fetch::api(
        source,
        "view counts",
        "v2/counters/ads/vip",
        vec![("adIds".to_owned(), ids.join(","))],
    )
    .await?;
    Ok(normalize::view_counts(&raw))
}

/// View counts for an enrichment call; failures are ignored, like the reference.
async fn views_quiet<S: ApiSource + ?Sized>(source: &S, ids: &[String]) -> BTreeMap<String, i64> {
    view_counts(source, ids).await.unwrap_or_default()
}

fn set_views(item: &mut Value, views: Option<i64>) {
    if let Some(map) = item.as_object_mut() {
        map.insert("views".to_owned(), views.map_or(Value::Null, Value::from));
    }
}

/// A seller's public profile, 404 when unknown.
async fn seller_item<S: ApiSource + ?Sized>(source: &S, id: &str) -> Result<Value, UpstreamError> {
    let missing = format!("Seller {id} not found on Kleinanzeigen");
    let raw = match source
        .api_json(&format!("users/public/{id}/profile"), Vec::new())
        .await
    {
        Ok(raw) => raw,
        Err(AppError::BadRequest(_)) => return Err(UpstreamError::not_found(missing)),
        Err(error) => return Err(fetch::failure("seller profile", error)),
    };
    normalize::seller(&raw).ok_or_else(|| UpstreamError::not_found(missing))
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(value) => *value,
        Value::Number(number) => number.as_f64().is_some_and(|value| value != 0.0),
        Value::String(value) => !value.is_empty(),
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

/// Folds the public profile into the listing's seller block.
fn merge_seller(item: &mut Value, profile: &Value) {
    let Some(seller) = item.get_mut("seller").and_then(Value::as_object_mut) else {
        return;
    };
    for key in [
        "active_listings",
        "total_listings",
        "followers",
        "has_secure_payment",
    ] {
        seller.insert(
            key.to_owned(),
            profile.get(key).cloned().unwrap_or(Value::Null),
        );
    }
    for key in ["name", "member_since", "account_type"] {
        let current = seller.get(key).cloned().unwrap_or(Value::Null);
        if !truthy(&current) {
            seller.insert(
                key.to_owned(),
                profile.get(key).cloned().unwrap_or(Value::Null),
            );
        }
    }
    if let Some(rating) = profile.get("rating") {
        let meaningful = rating
            .as_object()
            .is_some_and(|rating| rating.values().any(|value| !value.is_null()));
        if meaningful {
            seller.insert("rating".to_owned(), rating.clone());
        }
    }
    if let Some(store) = profile.get("store") {
        if truthy(store) {
            let mut merged = seller
                .get("store")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            if let Some(map) = store.as_object() {
                for (key, value) in map {
                    if !value.is_null() {
                        merged.insert(key.clone(), value.clone());
                    }
                }
            }
            seller.insert("store".to_owned(), Value::Object(merged));
        }
    }
}

fn attr_value(attrs: &[(String, String)], key: &str) -> Option<String> {
    attrs
        .iter()
        .find(|(known, _)| known == key)
        .map(|(_, value)| value.clone())
}

fn range(low: Option<f64>, high: Option<f64>) -> Option<String> {
    if low.is_none() && high.is_none() {
        return None;
    }
    Some(format!(
        "{},{}",
        low.map_or_else(String::new, number_text),
        high.map_or_else(String::new, number_text)
    ))
}

/// Named params + raw `filters` of the same category, validated against the metadata.
async fn attrs_for<S: ApiSource + ?Sized>(
    source: &S,
    category_id: &str,
    named: Vec<(String, String)>,
    extra: Vec<(String, String)>,
) -> Result<Vec<(String, String)>, UpstreamError> {
    let mut attrs = named;
    for (key, value) in extra {
        if !attrs.iter().any(|(known, _)| *known == key) {
            attrs.push((key, value));
        }
    }
    lookup::validate_filters(source, category_id, &attrs).await
}

/// The shared inputs of the three vertical presets.
struct Vertical {
    query: Option<String>,
    location: Option<LocationRef>,
    radius: Option<f64>,
    seller_type: Option<String>,
    sort: String,
    page: i64,
    page_size: i64,
}

impl Default for Vertical {
    fn default() -> Self {
        Self {
            query: None,
            location: None,
            radius: None,
            seller_type: None,
            sort: "newest".to_owned(),
            page: 1,
            page_size: DEFAULT_PAGE_SIZE,
        }
    }
}

fn vertical_fields(params: &Params) -> Result<Vertical, UpstreamError> {
    Ok(Vertical {
        query: params.text("query", 200)?,
        location: params.location("location")?,
        radius: params.float("radius", Some(0.0), Some(500.0))?,
        seller_type: params.choice("seller_type", SELLER_TYPES)?,
        sort: params
            .choice("sort", SORTS)?
            .unwrap_or_else(|| "newest".to_owned()),
        page: params.integer("page", 1, WINDOW)?.unwrap_or(1),
        page_size: params
            .integer("page_size", 1, PAGE_SIZE_MAX)?
            .unwrap_or(DEFAULT_PAGE_SIZE),
    })
}

/// Runs one up-front schema pass and answers every field it rejected.
///
/// After a pass succeeds the extraction below it cannot fail, so it keeps using `?`.
fn schema(pass: impl FnOnce(&mut Errors)) -> Result<(), UpstreamError> {
    let mut errors = Errors::new();
    pass(&mut errors);
    errors.finish()
}

/// Records the place rules of a vertical: `radius` and `sort=distance` need a location.
fn check_place(vertical: &Vertical, errors: &mut Errors) {
    if vertical.location.is_some() {
        return;
    }
    if vertical.radius.is_some() {
        errors.field("radius", "radius needs a location.");
    }
    if vertical.sort == "distance" {
        errors.field("sort", "sort=distance needs a location.");
    }
}

/// Shared schema of the three verticals: the place rules and the page window.
fn vertical_schema(params: &Params, errors: &mut Errors) -> Vertical {
    let vertical = Vertical {
        query: errors.optional(params.text("query", 200)),
        location: errors.optional(params.location("location")),
        radius: errors.optional(params.float("radius", Some(0.0), Some(500.0))),
        seller_type: errors.optional(params.choice("seller_type", SELLER_TYPES)),
        sort: errors
            .optional(params.choice("sort", SORTS))
            .unwrap_or_else(|| "newest".to_owned()),
        page: errors
            .optional(params.integer("page", 1, WINDOW))
            .unwrap_or(1),
        page_size: errors
            .optional(params.integer("page_size", 1, PAGE_SIZE_MAX))
            .unwrap_or(DEFAULT_PAGE_SIZE),
    };
    check_place(&vertical, errors);
    errors.check(params.check_window(vertical.page, vertical.page_size));
    vertical
}

/// Schema of the two listing filters of `seller_listings` / `store_listings`.
fn inventory_schema(params: &Params, errors: &mut Errors) {
    let _ = errors.optional(params.text("query", 200));
    let _ = errors.optional(params.category("category"));
    let _ = errors.optional(params.price("min_price"));
    let _ = errors.optional(params.price("max_price"));
    let _ = errors.optional(params.choice("sort", INVENTORY_SORTS));
    let page = errors
        .optional(params.integer("page", 1, WINDOW))
        .unwrap_or(1);
    let page_size = errors
        .optional(params.integer("page_size", 1, PAGE_SIZE_MAX))
        .unwrap_or(DEFAULT_PAGE_SIZE);
    errors.check(params.check_window(page, page_size));
}

/// Schema of one required ref: `field` must be present and resolvable.
fn required_ref<T>(
    params: &Params,
    errors: &mut Errors,
    field: &str,
    resolve: impl FnOnce(&Params, &str) -> Result<Option<T>, UpstreamError>,
) {
    if params.present(field) {
        let _ = errors.optional(resolve(params, field));
    } else {
        errors.field(field, "Missing data for required field.");
    }
}

// ---- listings -------------------------------------------------------------------------------

/// Schema of `/listings/details`: one required listing ref.
fn details_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["listing"]));
        let _ = errors.record(params.listing("listing"));
    })
}

/// `/listings/details`: everything about one listing, including views and the seller profile.
///
/// # Errors
///
/// Returns a validation, not-found or upstream error.
pub async fn details<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    details_schema(params)?;
    let listing_id = params.listing("listing")?;
    let mut item = ad(source, &listing_id).await?;
    let user_id = item
        .get("seller")
        .and_then(|seller| seller.get("id"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let views = views_quiet(source, std::slice::from_ref(&listing_id)).await;
    let profile = match user_id.as_deref() {
        Some(id) => seller_item(source, id).await.ok(),
        None => None,
    };
    set_views(&mut item, views.get(&listing_id).copied());
    if let Some(profile) = profile {
        merge_seller(&mut item, &profile);
    }
    Ok(item)
}

/// Schema of `/search/suggestions`: a required keyword and an optional size.
fn suggestions_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["query", "limit"]));
        let _ = errors.record(params.required_text("query", 100));
        let _ = errors.optional(params.integer("limit", 1, 20));
    })
}

/// `/search/suggestions`: search-box completions for a partial keyword.
///
/// # Errors
///
/// Returns a validation or upstream error.
pub async fn suggestions<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    suggestions_schema(params)?;
    let query = params.required_text("query", 100)?;
    let limit = params.integer("limit", 1, 20)?.unwrap_or(10);
    let raw = source
        .suggestions(&query, u32::try_from(limit).unwrap_or(10))
        .await
        .map_err(UpstreamError::from)?;
    Ok(json!({
        "query": query,
        "suggestions": normalize::suggestions(&raw),
    }))
}

/// Schema of `/search`: every field rule plus the place rules a search link can invalidate.
fn search_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(SEARCH_ALLOWED));
        let link = match errors.optional(params.search_query("query", 600)) {
            Some(QueryRef::Link(link)) => *link,
            _ => SearchLink::default(),
        };
        let _ = errors.optional(params.category("category"));
        let location = errors.optional(params.location("location"));
        let _ = errors.record(params.filters("filters"));
        let page = errors
            .optional(params.integer("page", 1, WINDOW))
            .or_else(|| link.page.map(i64::from))
            .unwrap_or(1);
        let page_size = errors
            .optional(params.integer("page_size", 1, PAGE_SIZE_MAX))
            .unwrap_or(DEFAULT_PAGE_SIZE);
        let sort = errors
            .optional(params.choice("sort", SORTS))
            .or_else(|| link.sort.clone())
            .unwrap_or_else(|| "newest".to_owned());
        let radius = errors
            .optional(params.float("radius", Some(0.0), Some(500.0)))
            .or(link.radius);
        let _ = errors.optional(params.price("min_price"));
        let _ = errors.optional(params.price("max_price"));
        let _ = errors.optional(params.flag("free_only"));
        let _ = errors.optional(params.choice("seller_type", SELLER_TYPES));
        let _ = errors.optional(params.choice("ad_type", AD_TYPES));
        let _ = errors.optional(params.flag("has_shipping"));
        let _ = errors.optional(params.flag("has_photos"));
        let _ = errors.optional(params.flag("buy_now_only"));
        let _ = errors.optional(params.flag("include_top_ads"));
        let latitude = errors.optional(params.float("latitude", Some(-90.0), Some(90.0)));
        let longitude = errors.optional(params.float("longitude", Some(-180.0), Some(180.0)));
        if latitude.is_none() != longitude.is_none() {
            errors.field("latitude", "Pass latitude and longitude together.");
        }
        let has_place = location.is_some() || link.location_id.is_some() || latitude.is_some();
        if location.is_some() && latitude.is_some() {
            errors.field("location", "Pass either location or latitude + longitude.");
        }
        if radius.is_some() && !has_place {
            errors.field(
                "radius",
                "radius needs a location (or latitude + longitude).",
            );
        }
        if sort == "distance" && !has_place {
            errors.field(
                "sort",
                "sort=distance needs a location (or latitude + longitude).",
            );
        }
        errors.check(params.check_window(page, page_size));
    })
}

/// `/search`: listings matching keywords and / or filters. `query` also takes a search link.
///
/// # Errors
///
/// Returns a validation, not-found or upstream error.
pub async fn search<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
    path: &str,
    origin: &str,
) -> Result<Value, UpstreamError> {
    search_schema(params)?;
    let (keywords, link) = match params.search_query("query", 600)? {
        Some(QueryRef::Keywords(text)) => (Some(text), SearchLink::default()),
        Some(QueryRef::Link(link)) => (link.query.clone(), *link),
        None => (None, SearchLink::default()),
    };
    let category = params.category("category")?;
    let category_id = match &category {
        Some(reference) => Some(lookup::category_id(source, reference).await?),
        None => link.category_id.clone(),
    };
    let location = params.location("location")?;
    let location_id = match &location {
        Some(reference) => Some(lookup::location_id(source, reference).await?),
        None => link.location_id.clone(),
    };
    let mut filters = link.filters.clone();
    for (key, value) in params.filters("filters")? {
        if let Some(slot) = filters.iter_mut().find(|(known, _)| *known == key) {
            slot.1 = value;
        } else {
            filters.push((key, value));
        }
    }
    let (category_id, attrs) = lookup::resolve_filters(source, category_id, &filters).await?;
    let page = params
        .integer("page", 1, WINDOW)?
        .or_else(|| link.page.map(i64::from))
        .unwrap_or(1);
    let page_size = params
        .integer("page_size", 1, PAGE_SIZE_MAX)?
        .unwrap_or(DEFAULT_PAGE_SIZE);
    let sort = params
        .choice("sort", SORTS)?
        .or_else(|| link.sort.clone())
        .unwrap_or_else(|| "newest".to_owned());
    let radius = params
        .float("radius", Some(0.0), Some(500.0))?
        .or(link.radius);
    let min_price = params.price("min_price")?.or(link.min_price);
    let max_price = params.price("max_price")?.or(link.max_price);
    let free_only = params.flag("free_only")?;
    let seller_type = params
        .choice("seller_type", SELLER_TYPES)?
        .or_else(|| link.seller_type.clone());
    let ad_type = params
        .choice("ad_type", AD_TYPES)?
        .or_else(|| link.ad_type.clone());
    let has_shipping = params.flag("has_shipping")?.or(link.has_shipping);
    let has_photos = params.flag("has_photos")?;
    let buy_now_only = params.flag("buy_now_only")?.or(link.buy_now_only);
    let include_top_ads = params.flag("include_top_ads")?;
    let latitude = params.float("latitude", Some(-90.0), Some(90.0))?;
    let longitude = params.float("longitude", Some(-180.0), Some(180.0))?;
    if latitude.is_none() != longitude.is_none() {
        return Err(UpstreamError::client(
            "Pass latitude and longitude together.".to_owned(),
        ));
    }
    if location.is_some() && latitude.is_some() {
        return Err(UpstreamError::client(
            "Pass either location or latitude + longitude.".to_owned(),
        ));
    }
    params.check_window(page, page_size)?;
    let outcome = run_search(
        source,
        SearchArgs {
            keywords: keywords.clone(),
            category_id: category_id.clone(),
            location_id: location_id.clone(),
            radius,
            latitude,
            longitude,
            min_price,
            max_price,
            free_only,
            sort: Some(sort.clone()),
            seller_type,
            ad_type,
            has_shipping,
            has_photos,
            buy_now_only,
            include_top_ads,
            attrs,
            page,
            page_size,
            label: "search",
            ..SearchArgs::default()
        },
    )
    .await?;
    let card = match &category_id {
        Some(id) => lookup::category_card(source, id)
            .await?
            .unwrap_or(Value::Null),
        None => Value::Null,
    };
    let mut out = Map::new();
    out.insert("query".to_owned(), json!(keywords));
    out.insert("category".to_owned(), card);
    out.insert("location_id".to_owned(), json!(location_id));
    out.insert("sort".to_owned(), json!(sort));
    out.insert("results".to_owned(), Value::Array(outcome.rows));
    out.insert(
        "category_counts".to_owned(),
        Value::Array(name_categories(source, &outcome.histogram).await),
    );
    merge_pagination(
        &mut out,
        pagination_block(
            path,
            params,
            outcome.page,
            outcome.page_size,
            outcome.total,
            origin,
        ),
    );
    Ok(Value::Object(out))
}

/// Schema of `/cars/search`: the shared vertical rules plus the car fields.
fn cars_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(CARS_ALLOWED));
        let _ = vertical_schema(params, errors);
        let _ = errors.optional(params.text("make", 60));
        let _ = errors.optional(params.text("model", 60));
        let _ = errors.optional(params.choice("fuel", CAR_FUELS));
        let _ = errors.optional(params.choice("transmission", CAR_TRANSMISSIONS));
        let _ = errors.optional(params.choice("body_type", CAR_BODY_TYPES));
        let _ = errors.optional(params.choice("color", CAR_COLORS));
        let _ = errors.optional(params.choice("condition", CAR_CONDITIONS));
        let _ = errors.optional(params.integer("min_year", 1910, 2100));
        let _ = errors.optional(params.integer("max_year", 1910, 2100));
        let _ = errors.optional(params.integer("min_mileage", 0, 2_000_000));
        let _ = errors.optional(params.integer("max_mileage", 0, 2_000_000));
        let _ = errors.optional(params.integer("min_power", 0, 20_000));
        let _ = errors.optional(params.integer("max_power", 0, 20_000));
        let _ = errors.optional(params.price("min_price"));
        let _ = errors.optional(params.price("max_price"));
        let _ = errors.optional(params.flag("has_photos"));
        let _ = errors.record(params.filters("filters"));
    })
}

/// `/cars/search`: used cars by make, model, year, mileage, power, fuel and condition.
///
/// # Errors
///
/// Returns a validation, not-found or upstream error.
pub async fn cars<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
    path: &str,
    origin: &str,
) -> Result<Value, UpstreamError> {
    cars_schema(params)?;
    let vertical = vertical_fields(params)?;
    let make = params.text("make", 60)?;
    let model = params.text("model", 60)?;
    let fuel = params.choice("fuel", CAR_FUELS)?;
    let transmission = params.choice("transmission", CAR_TRANSMISSIONS)?;
    let body_type = params.choice("body_type", CAR_BODY_TYPES)?;
    let color = params.choice("color", CAR_COLORS)?;
    let condition = params.choice("condition", CAR_CONDITIONS)?;
    let min_year = params.integer("min_year", 1910, 2100)?;
    let max_year = params.integer("max_year", 1910, 2100)?;
    let min_mileage = params.integer("min_mileage", 0, 2_000_000)?;
    let max_mileage = params.integer("max_mileage", 0, 2_000_000)?;
    let min_power = params.integer("min_power", 0, 20_000)?;
    let max_power = params.integer("max_power", 0, 20_000)?;
    let min_price = params.price("min_price")?;
    let max_price = params.price("max_price")?;
    let has_photos = params.flag("has_photos")?;
    let extra = params.filters("filters")?;
    if model.is_some() && make.is_none() {
        return Err(UpstreamError::client(
            "model needs make (e.g. make=bmw&model=3er).".to_owned(),
        ));
    }
    let mut named = Vec::new();
    push_text(&mut named, "autos.marke", make);
    push_text(&mut named, "autos.model", model);
    push_text(&mut named, "autos.fuel", fuel);
    push_text(&mut named, "autos.shift", transmission);
    push_text(&mut named, "autos.typ", body_type);
    push_text(&mut named, "autos.aussenfarbe", color);
    push_text(&mut named, "autos.schaden", condition);
    for (key, low, high) in [
        ("autos.ez", min_year, max_year),
        ("autos.km", min_mileage, max_mileage),
        ("autos.power", min_power, max_power),
    ] {
        push_text(
            &mut named,
            key,
            range(
                low.map(|value| value as f64),
                high.map(|value| value as f64),
            ),
        );
    }
    let attrs = attrs_for(source, CARS_CATEGORY, named, extra).await?;
    let mut args = SearchArgs {
        keywords: vertical.query.clone(),
        category_id: Some(CARS_CATEGORY.to_owned()),
        radius: vertical.radius,
        seller_type: vertical.seller_type,
        sort: Some(vertical.sort.clone()),
        min_price,
        max_price,
        has_photos,
        attrs: attrs.clone(),
        page: vertical.page,
        page_size: vertical.page_size,
        label: "cars/search",
        ..SearchArgs::default()
    };
    if let Some(reference) = &vertical.location {
        args.location_id = Some(lookup::location_id(source, reference).await?);
    }
    let outcome = run_search(source, args).await?;
    let mut out = Map::new();
    out.insert("query".to_owned(), json!(vertical.query));
    out.insert(
        "make".to_owned(),
        attr_value(&attrs, "autos.marke").map_or(Value::Null, Value::String),
    );
    out.insert(
        "model".to_owned(),
        attr_value(&attrs, "autos.model").map_or(Value::Null, Value::String),
    );
    out.insert(
        "category".to_owned(),
        lookup::category_card(source, CARS_CATEGORY)
            .await?
            .unwrap_or(Value::Null),
    );
    out.insert("results".to_owned(), Value::Array(outcome.rows));
    merge_pagination(
        &mut out,
        pagination_block(
            path,
            params,
            outcome.page,
            outcome.page_size,
            outcome.total,
            origin,
        ),
    );
    Ok(Value::Object(out))
}

/// Schema of `/real-estate/search`: the shared vertical rules plus the property fields.
fn real_estate_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(REAL_ESTATE_ALLOWED));
        let _ = vertical_schema(params, errors);
        let _ = errors.optional(params.choice("type", REAL_ESTATE_TYPES));
        let _ = errors.optional(params.price("min_price"));
        let _ = errors.optional(params.price("max_price"));
        let _ = errors.optional(params.float("min_rooms", Some(0.0), None));
        let _ = errors.optional(params.float("max_rooms", Some(0.0), None));
        let _ = errors.optional(params.float("min_area", Some(0.0), None));
        let _ = errors.optional(params.float("max_area", Some(0.0), None));
        let _ = errors.optional(params.float("min_plot_area", Some(0.0), None));
        let _ = errors.optional(params.float("max_plot_area", Some(0.0), None));
        let _ = errors.optional(params.integer("min_year_built", 1, 2100));
        let _ = errors.optional(params.integer("max_year_built", 1, 2100));
        let _ = errors.optional(params.text("property_type", 60));
        let _ = errors.optional(params.comma_list("features", REAL_ESTATE_FEATURES, 10));
        let _ = errors.optional(params.flag("has_photos"));
        let _ = errors.record(params.filters("filters"));
    })
}

/// `/real-estate/search`: flats and houses to rent or buy.
///
/// # Errors
///
/// Returns a validation, not-found or upstream error.
pub async fn real_estate<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
    path: &str,
    origin: &str,
) -> Result<Value, UpstreamError> {
    real_estate_schema(params)?;
    let vertical = vertical_fields(params)?;
    let kind = params
        .choice("type", REAL_ESTATE_TYPES)?
        .unwrap_or_else(|| "apartment_rent".to_owned());
    let min_price = params.price("min_price")?;
    let max_price = params.price("max_price")?;
    let min_rooms = params.float("min_rooms", Some(0.0), None)?;
    let max_rooms = params.float("max_rooms", Some(0.0), None)?;
    let min_area = params.float("min_area", Some(0.0), None)?;
    let max_area = params.float("max_area", Some(0.0), None)?;
    let min_plot_area = params.float("min_plot_area", Some(0.0), None)?;
    let max_plot_area = params.float("max_plot_area", Some(0.0), None)?;
    let min_year_built = params.integer("min_year_built", 1, 2100)?;
    let max_year_built = params.integer("max_year_built", 1, 2100)?;
    let property_type = params.text("property_type", 60)?;
    let features = params.comma_list("features", REAL_ESTATE_FEATURES, 10)?;
    let has_photos = params.flag("has_photos")?;
    let extra = params.filters("filters")?;
    let (category_id, prefix) = REAL_ESTATE
        .iter()
        .find(|(name, _, _)| *name == kind)
        .map_or((REAL_ESTATE[0].1, REAL_ESTATE[0].2), |(_, id, prefix)| {
            (*id, *prefix)
        });
    let property_key = if kind.starts_with("house") {
        "haustyp"
    } else {
        "wohnungstyp"
    };
    let mut named = Vec::new();
    for (key, low, high) in [
        ("zimmer", min_rooms, max_rooms),
        ("qm", min_area, max_area),
        ("grundstuecksflaeche", min_plot_area, max_plot_area),
        (
            "baujahr",
            min_year_built.map(|value| value as f64),
            max_year_built.map(|value| value as f64),
        ),
    ] {
        push_text(&mut named, &format!("{prefix}.{key}"), range(low, high));
    }
    push_text(
        &mut named,
        &format!("{prefix}.{property_key}"),
        property_type,
    );
    for feature in features.unwrap_or_default() {
        named.push((format!("{prefix}.{feature}"), "true".to_owned()));
    }
    let attrs = attrs_for(source, category_id, named, extra).await?;
    let mut args = SearchArgs {
        keywords: vertical.query.clone(),
        category_id: Some(category_id.to_owned()),
        radius: vertical.radius,
        seller_type: vertical.seller_type,
        sort: Some(vertical.sort.clone()),
        min_price,
        max_price,
        has_photos,
        attrs,
        page: vertical.page,
        page_size: vertical.page_size,
        label: "real-estate/search",
        ..SearchArgs::default()
    };
    if let Some(reference) = &vertical.location {
        args.location_id = Some(lookup::location_id(source, reference).await?);
    }
    let outcome = run_search(source, args).await?;
    let mut out = Map::new();
    out.insert("type".to_owned(), json!(kind));
    out.insert("query".to_owned(), json!(vertical.query));
    out.insert(
        "category".to_owned(),
        lookup::category_card(source, category_id)
            .await?
            .unwrap_or(Value::Null),
    );
    out.insert("results".to_owned(), Value::Array(outcome.rows));
    merge_pagination(
        &mut out,
        pagination_block(
            path,
            params,
            outcome.page,
            outcome.page_size,
            outcome.total,
            origin,
        ),
    );
    Ok(Value::Object(out))
}

/// Schema of `/jobs/search`: the shared vertical rules plus the job fields.
fn jobs_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(JOBS_ALLOWED));
        let _ = vertical_schema(params, errors);
        let _ = errors.optional(params.choice("field", JOB_FIELDS));
        let _ = errors.optional(params.choice("ad_type", AD_TYPES));
    })
}

/// `/jobs/search`: job listings by keyword, field of work and place.
///
/// # Errors
///
/// Returns a validation, not-found or upstream error.
pub async fn jobs<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
    path: &str,
    origin: &str,
) -> Result<Value, UpstreamError> {
    jobs_schema(params)?;
    let vertical = vertical_fields(params)?;
    let field = params.choice("field", JOB_FIELDS)?;
    let ad_type = params.choice("ad_type", AD_TYPES)?;
    let category_id = field.unwrap_or_else(|| JOBS_CATEGORY.to_owned());
    let mut args = SearchArgs {
        keywords: vertical.query.clone(),
        category_id: Some(category_id.clone()),
        radius: vertical.radius,
        seller_type: vertical.seller_type,
        ad_type,
        sort: Some(vertical.sort.clone()),
        page: vertical.page,
        page_size: vertical.page_size,
        label: "jobs/search",
        ..SearchArgs::default()
    };
    if let Some(reference) = &vertical.location {
        args.location_id = Some(lookup::location_id(source, reference).await?);
    }
    let outcome = run_search(source, args).await?;
    let mut out = Map::new();
    out.insert("query".to_owned(), json!(vertical.query));
    out.insert(
        "category".to_owned(),
        lookup::category_card(source, &category_id)
            .await?
            .unwrap_or(Value::Null),
    );
    out.insert("results".to_owned(), Value::Array(outcome.rows));
    out.insert(
        "field_counts".to_owned(),
        Value::Array(name_categories(source, &outcome.histogram).await),
    );
    merge_pagination(
        &mut out,
        pagination_block(
            path,
            params,
            outcome.page,
            outcome.page_size,
            outcome.total,
            origin,
        ),
    );
    Ok(Value::Object(out))
}

/// Schema of `/listings/details/batch`: up to twenty listing refs.
fn batch_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["listings"]));
        let _ = errors.record(params.listings("listings", BATCH_MAX));
    })
}

/// `/listings/details/batch`: up to twenty listings; missing ones land in `not_found`.
///
/// # Errors
///
/// Returns a validation or upstream error.
pub async fn batch<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    batch_schema(params)?;
    let listings = params.listings("listings", BATCH_MAX)?;
    let views = views_quiet(source, &listings).await;
    let mut found = Vec::new();
    let mut not_found = Vec::new();
    for id in &listings {
        match ad(source, id).await {
            Ok(mut item) => {
                set_views(&mut item, views.get(id).copied());
                found.push(item);
            }
            Err(UpstreamError::NotFound(_)) => not_found.push(id.clone()),
            Err(error) => return Err(error),
        }
    }
    Ok(json!({
        "count": found.len(),
        "listings": found,
        "not_found": not_found,
    }))
}

/// Schema of `/listings/similar`: one required listing ref.
fn similar_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["listing"]));
        let _ = errors.record(params.listing("listing"));
    })
}

/// `/listings/similar`: the site's "Das könnte dich auch interessieren" listings, each in full.
///
/// # Errors
///
/// Returns a validation, not-found or upstream error.
pub async fn similar<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    similar_schema(params)?;
    let listing_id = params.listing("listing")?;
    ad(source, &listing_id).await?;
    let missing = format!("Listing {listing_id} not found on Kleinanzeigen (deleted or expired)");
    let markup = fetch::site(
        source,
        "listing page",
        &format!("/s-anzeige/{listing_id}"),
        &missing,
    )
    .await?;
    let ids: Vec<String> = normalize::similar_ids(&markup)
        .into_iter()
        .filter(|id| *id != listing_id)
        .take(SIMILAR_MAX)
        .collect();
    let mut items = Vec::new();
    for id in &ids {
        if let Ok(item) = ad(source, id).await {
            items.push(item);
        }
    }
    let item_ids: Vec<String> = items
        .iter()
        .filter_map(|item| item.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let views = views_quiet(source, &item_ids).await;
    for item in &mut items {
        let id = item
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        set_views(item, views.get(&id).copied());
    }
    Ok(json!({
        "listing_id": listing_id,
        "count": items.len(),
        "results": items,
    }))
}

/// Schema of `/listings/views`: up to fifty listing refs.
fn views_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["listings"]));
        let _ = errors.record(params.listings("listings", VIEWS_MAX));
    })
}

/// `/listings/views`: view counts of up to fifty listings, in the order asked.
///
/// # Errors
///
/// Returns a validation error for malformed ids.
pub async fn views<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    views_schema(params)?;
    let listings = params.listings("listings", VIEWS_MAX)?;
    let counts = view_counts(source, &listings).await?;
    let rows: Vec<Value> = listings
        .iter()
        .map(|id| {
            json!({
                "id": id,
                "link": normalize::listing_link(id),
                "views": counts.get(id).copied(),
            })
        })
        .collect();
    Ok(json!({"count": listings.len(), "listings": rows}))
}

// ---- sellers / stores -----------------------------------------------------------------------

/// Schema of `/sellers/profile`: one required seller ref.
fn seller_profile_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["seller"]));
        let _ = errors.record(params.seller("seller"));
    })
}

/// `/sellers/profile`: a seller's public profile.
///
/// # Errors
///
/// Returns a validation or not-found error.
pub async fn seller_profile<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    seller_profile_schema(params)?;
    let seller = params.seller("seller")?;
    seller_item(source, &seller).await
}

/// Schema of `/sellers/listings`: the seller ref plus the listing filters.
fn seller_listings_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(SELLER_LISTINGS_ALLOWED));
        let _ = errors.record(params.seller("seller"));
        inventory_schema(params, errors);
    })
}

/// `/sellers/listings`: a seller's current listings, optionally narrowed.
///
/// # Errors
///
/// Returns a validation, not-found or upstream error.
pub async fn seller_listings<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
    path: &str,
    origin: &str,
) -> Result<Value, UpstreamError> {
    seller_listings_schema(params)?;
    let seller_id = params.seller("seller")?;
    let query = params.text("query", 200)?;
    let category = params.category("category")?;
    let category_id = match &category {
        Some(reference) => Some(lookup::category_id(source, reference).await?),
        None => None,
    };
    let min_price = params.price("min_price")?;
    let max_price = params.price("max_price")?;
    let sort = params
        .choice("sort", INVENTORY_SORTS)?
        .unwrap_or_else(|| "newest".to_owned());
    let page = params.integer("page", 1, WINDOW)?.unwrap_or(1);
    let page_size = params
        .integer("page_size", 1, PAGE_SIZE_MAX)?
        .unwrap_or(DEFAULT_PAGE_SIZE);
    let outcome = run_search(
        source,
        SearchArgs {
            keywords: query.clone(),
            category_id: category_id.clone(),
            min_price,
            max_price,
            sort: Some(sort),
            user_id: Some(seller_id.clone()),
            page,
            page_size,
            label: "sellers/listings",
            ..SearchArgs::default()
        },
    )
    .await?;
    if outcome.rows.is_empty()
        && page == 1
        && query.is_none()
        && category_id.is_none()
        && min_price.is_none()
        && max_price.is_none()
    {
        seller_item(source, &seller_id).await?;
    }
    let mut out = Map::new();
    out.insert("seller_id".to_owned(), json!(seller_id));
    out.insert("results".to_owned(), Value::Array(outcome.rows));
    out.insert(
        "category_counts".to_owned(),
        Value::Array(name_categories(source, &outcome.histogram).await),
    );
    merge_pagination(
        &mut out,
        pagination_block(
            path,
            params,
            outcome.page,
            outcome.page_size,
            outcome.total,
            origin,
        ),
    );
    Ok(Value::Object(out))
}

/// Schema of `/stores/profile`: one required store ref.
fn store_profile_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["store"]));
        let _ = errors.record(params.store("store"));
    })
}

/// `/stores/profile`: a commercial store page plus the owner's seller profile.
///
/// # Errors
///
/// Returns a validation or not-found error.
pub async fn store_profile<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    store_profile_schema(params)?;
    let reference = params.store("store")?;
    let raw = lookup::store_raw(source, &reference).await?;
    let mut item = normalize::store(&raw)
        .ok_or_else(|| UpstreamError::not_found("Store not found on Kleinanzeigen"))?;
    let seller_id = item
        .get("seller_id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let owner = match seller_id {
        Some(id) => seller_item(source, &id).await.ok(),
        None => None,
    };
    let owner = owner.map(|mut owner| {
        if let Some(map) = owner.as_object_mut() {
            map.remove("store");
        }
        owner
    });
    if let Some(map) = item.as_object_mut() {
        map.insert("seller".to_owned(), owner.unwrap_or(Value::Null));
    }
    Ok(item)
}

/// Schema of `/stores/listings`: the store ref plus the listing filters.
fn store_listings_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(STORE_LISTINGS_ALLOWED));
        let _ = errors.record(params.store("store"));
        inventory_schema(params, errors);
    })
}

/// `/stores/listings`: a store's current listings, optionally narrowed.
///
/// # Errors
///
/// Returns a validation, not-found or upstream error.
pub async fn store_listings<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
    path: &str,
    origin: &str,
) -> Result<Value, UpstreamError> {
    store_listings_schema(params)?;
    let reference = params.store("store")?;
    let store_id = lookup::store_id(source, &reference).await?;
    let query = params.text("query", 200)?;
    let category = params.category("category")?;
    let category_id = match &category {
        Some(reference) => Some(lookup::category_id(source, reference).await?),
        None => None,
    };
    let min_price = params.price("min_price")?;
    let max_price = params.price("max_price")?;
    let sort = params
        .choice("sort", INVENTORY_SORTS)?
        .unwrap_or_else(|| "newest".to_owned());
    let page = params.integer("page", 1, WINDOW)?.unwrap_or(1);
    let page_size = params
        .integer("page_size", 1, PAGE_SIZE_MAX)?
        .unwrap_or(DEFAULT_PAGE_SIZE);
    let outcome = run_search(
        source,
        SearchArgs {
            keywords: query,
            category_id,
            min_price,
            max_price,
            sort: Some(sort),
            store_id: Some(store_id.clone()),
            page,
            page_size,
            label: "stores/listings",
            ..SearchArgs::default()
        },
    )
    .await?;
    let mut out = Map::new();
    out.insert("store_id".to_owned(), json!(store_id));
    out.insert("results".to_owned(), Value::Array(outcome.rows));
    out.insert(
        "category_counts".to_owned(),
        Value::Array(name_categories(source, &outcome.histogram).await),
    );
    merge_pagination(
        &mut out,
        pagination_block(
            path,
            params,
            outcome.page,
            outcome.page_size,
            outcome.total,
            origin,
        ),
    );
    Ok(Value::Object(out))
}

// ---- reference data -------------------------------------------------------------------------

/// Schema of `/categories`: one optional category ref.
fn categories_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["category"]));
        let _ = errors.optional(params.category("category"));
    })
}

/// `/categories`: the category tree, or the subtree under one category.
///
/// # Errors
///
/// Returns a validation error for an unknown category and an upstream error otherwise.
pub async fn categories<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    categories_schema(params)?;
    match params.category("category")? {
        Some(reference) => {
            let id = lookup::category_id(source, &reference).await?;
            let mut node = lookup::subtree(source, &id).await?.unwrap_or(Value::Null);
            let path = lookup::category_card(source, &id)
                .await?
                .and_then(|card| card.get("path").cloned())
                .unwrap_or(Value::Null);
            if let Some(map) = node.as_object_mut() {
                map.insert("path".to_owned(), path);
            }
            Ok(json!({"category": node}))
        }
        None => {
            let tree = lookup::category_tree(source).await?;
            let index = lookup::category_index(source).await?;
            let children = tree
                .get("children")
                .cloned()
                .unwrap_or_else(|| Value::Array(Vec::new()));
            Ok(json!({
                "count": index.len() as i64 - 1,
                "categories": children,
            }))
        }
    }
}

/// Schema of `/categories/filters`: one required category ref.
fn category_filters_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["category"]));
        required_ref(params, errors, "category", Params::category);
    })
}

/// `/categories/filters`: the filters a category supports.
///
/// # Errors
///
/// Returns a validation error for an unknown category and an upstream error otherwise.
pub async fn category_filters<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    category_filters_schema(params)?;
    let Some(reference) = params.category("category")? else {
        return Err(UpstreamError::invalid(
            "category",
            "Missing data for required field.",
        ));
    };
    let id = lookup::category_id(source, &reference).await?;
    let items = lookup::category_filters(source, &id).await?;
    let card = lookup::category_card(source, &id)
        .await?
        .unwrap_or(Value::Null);
    Ok(json!({
        "category": card,
        "count": items.len(),
        "filters": items,
    }))
}

/// Schema of `/locations/search`: a required keyword and an optional size.
fn location_search_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["query", "limit"]));
        let _ = errors.record(params.required_text("query", 100));
        let _ = errors.optional(params.integer("limit", 1, 50));
    })
}

/// `/locations/search`: cities, districts and postal codes matching a name or postal code.
///
/// # Errors
///
/// Returns a validation or upstream error.
pub async fn location_search<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    location_search_schema(params)?;
    let query = params.required_text("query", 100)?;
    let limit = params.integer("limit", 1, 50)?.unwrap_or(20) as usize;
    let raw = fetch::api(
        source,
        "locations/search",
        "locations.json",
        vec![
            ("q".to_owned(), query.clone()),
            ("depth".to_owned(), "0".to_owned()),
        ],
    )
    .await?;
    let mut rows = normalize::locations(&raw, false);
    rows.truncate(limit);
    Ok(json!({
        "query": query,
        "count": rows.len(),
        "locations": rows,
    }))
}

/// Schema of `/locations/details`: one required location ref.
fn location_details_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["location"]));
        required_ref(params, errors, "location", Params::location);
    })
}

/// `/locations/details`: one location with its coordinates and direct children.
///
/// # Errors
///
/// Returns a validation or not-found error.
pub async fn location_details<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    location_details_schema(params)?;
    let Some(reference) = params.location("location")? else {
        return Err(UpstreamError::invalid(
            "location",
            "Missing data for required field.",
        ));
    };
    let id = lookup::location_id(source, &reference).await?;
    let missing = format!("Location {id} not found on Kleinanzeigen");
    let raw = fetch::api_missing(
        source,
        "locations/details",
        &format!("locations/{id}.json"),
        vec![("depth".to_owned(), "1".to_owned())],
        &missing,
    )
    .await?;
    let mut item =
        normalize::location_detail(&raw).ok_or_else(|| UpstreamError::not_found(missing))?;
    if let Some(children) = item.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            if let Some(map) = child.as_object_mut() {
                map.remove("children");
            }
        }
    }
    Ok(item)
}

/// Schema of `/locations/nearest`: both coordinates, each in range.
fn location_nearest_schema(params: &Params) -> Result<(), UpstreamError> {
    schema(|errors| {
        errors.check(params.only(&["latitude", "longitude"]));
        let _ = errors.record(params.required_float("latitude", Some(-90.0), Some(90.0)));
        let _ = errors.record(params.required_float("longitude", Some(-180.0), Some(180.0)));
    })
}

/// `/locations/nearest`: the location (postal-code area) a coordinate falls in.
///
/// # Errors
///
/// Returns a validation error or a 404 outside Germany.
pub async fn location_nearest<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    location_nearest_schema(params)?;
    let latitude = params.required_float("latitude", Some(-90.0), Some(90.0))?;
    let longitude = params.required_float("longitude", Some(-180.0), Some(180.0))?;
    let raw = fetch::api(
        source,
        "locations/nearest",
        "locations.json",
        vec![
            ("latitude".to_owned(), number_text(latitude)),
            ("longitude".to_owned(), number_text(longitude)),
        ],
    )
    .await?;
    normalize::locations(&raw, false)
        .into_iter()
        .next()
        .ok_or_else(|| {
            UpstreamError::not_found(
                "No Kleinanzeigen location at these coordinates (outside Germany?)",
            )
        })
}

/// `/locations/top`: the big cities the site lists as top locations.
///
/// # Errors
///
/// Returns a validation error for unknown params and an upstream error when the list cannot be read.
pub async fn top_locations<S: ApiSource + ?Sized>(
    source: &S,
    params: &Params,
) -> Result<Value, UpstreamError> {
    params.only(&[])?;
    let raw = fetch::api(
        source,
        "locations/top",
        "locations/top-locations.json",
        vec![("depth".to_owned(), "0".to_owned())],
    )
    .await?;
    let rows = normalize::locations(&raw, false);
    Ok(json!({"count": rows.len(), "locations": rows}))
}

// ---- axum entry points ----------------------------------------------------------------------

fn scope(path: &str, result: Result<Value, UpstreamError>) -> Result<Value, UpstreamError> {
    result.map_err(|error| match error {
        UpstreamError::Internal(message) => {
            let text = message
                .split_once(" failed: ")
                .map_or(message.as_str(), |(_, text)| text);
            UpstreamError::internal(format!("kleinanzeigen {path} failed: {text}"))
        }
        other => other,
    })
}

fn source_of(state: &AppState) -> Arc<ClientSource> {
    Arc::clone(state.upstream())
}

fn path_of(uri: &Uri) -> String {
    uri.path().to_owned()
}

/// `scheme://host` of the request, the prefix of the pagination links.
fn origin_of(headers: &HeaderMap) -> String {
    let host = headers
        .get(axum::http::header::HOST)
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.is_empty())
        .unwrap_or("localhost");
    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .filter(|value| *value == "http" || *value == "https")
        .unwrap_or("http");
    format!("{scheme}://{host}")
}

/// `/listings/details`.
///
/// # Errors
///
/// Returns the [`details`] errors.
pub async fn route_details(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "listings/details",
        details(&source_of(&state), &params).await,
    )?))
}

/// `/search/suggestions`.
///
/// # Errors
///
/// Returns the [`suggestions`] errors.
pub async fn route_suggestions(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "search/suggestions",
        suggestions(&source_of(&state), &params).await,
    )?))
}

/// `/search`.
///
/// # Errors
///
/// Returns the [`search`] errors.
pub async fn route_search(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "search",
        search(
            &source_of(&state),
            &params,
            &path_of(&uri),
            &origin_of(&headers),
        )
        .await,
    )?))
}

/// `/cars/search`.
///
/// # Errors
///
/// Returns the [`cars`] errors.
pub async fn route_cars(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "cars/search",
        cars(
            &source_of(&state),
            &params,
            &path_of(&uri),
            &origin_of(&headers),
        )
        .await,
    )?))
}

/// `/real-estate/search`.
///
/// # Errors
///
/// Returns the [`real_estate`] errors.
pub async fn route_real_estate(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "real-estate/search",
        real_estate(
            &source_of(&state),
            &params,
            &path_of(&uri),
            &origin_of(&headers),
        )
        .await,
    )?))
}

/// `/jobs/search`.
///
/// # Errors
///
/// Returns the [`jobs`] errors.
pub async fn route_jobs(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "jobs/search",
        jobs(
            &source_of(&state),
            &params,
            &path_of(&uri),
            &origin_of(&headers),
        )
        .await,
    )?))
}

/// `/listings/details/batch`.
///
/// # Errors
///
/// Returns the [`batch`] errors.
pub async fn route_batch(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "listings/details/batch",
        batch(&source_of(&state), &params).await,
    )?))
}

/// `/listings/similar`.
///
/// # Errors
///
/// Returns the [`similar`] errors.
pub async fn route_similar(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "listings/similar",
        similar(&source_of(&state), &params).await,
    )?))
}

/// `/listings/views`.
///
/// # Errors
///
/// Returns the [`views`] errors.
pub async fn route_views(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "listings/views",
        views(&source_of(&state), &params).await,
    )?))
}

/// `/sellers/profile`.
///
/// # Errors
///
/// Returns the [`seller_profile`] errors.
pub async fn route_seller_profile(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "sellers/profile",
        seller_profile(&source_of(&state), &params).await,
    )?))
}

/// `/sellers/listings`.
///
/// # Errors
///
/// Returns the [`seller_listings`] errors.
pub async fn route_seller_listings(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "sellers/listings",
        seller_listings(
            &source_of(&state),
            &params,
            &path_of(&uri),
            &origin_of(&headers),
        )
        .await,
    )?))
}

/// `/stores/profile`.
///
/// # Errors
///
/// Returns the [`store_profile`] errors.
pub async fn route_store_profile(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "stores/profile",
        store_profile(&source_of(&state), &params).await,
    )?))
}

/// `/stores/listings`.
///
/// # Errors
///
/// Returns the [`store_listings`] errors.
pub async fn route_store_listings(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
    uri: Uri,
    headers: HeaderMap,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "stores/listings",
        store_listings(
            &source_of(&state),
            &params,
            &path_of(&uri),
            &origin_of(&headers),
        )
        .await,
    )?))
}

/// `/categories`.
///
/// # Errors
///
/// Returns the [`categories`] errors.
pub async fn route_categories(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "categories",
        categories(&source_of(&state), &params).await,
    )?))
}

/// `/categories/filters`.
///
/// # Errors
///
/// Returns the [`category_filters`] errors.
pub async fn route_category_filters(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "categories/filters",
        category_filters(&source_of(&state), &params).await,
    )?))
}

/// `/locations/search`.
///
/// # Errors
///
/// Returns the [`location_search`] errors.
pub async fn route_location_search(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "locations/search",
        location_search(&source_of(&state), &params).await,
    )?))
}

/// `/locations/details`.
///
/// # Errors
///
/// Returns the [`location_details`] errors.
pub async fn route_location_details(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "locations/details",
        location_details(&source_of(&state), &params).await,
    )?))
}

/// `/locations/nearest`.
///
/// # Errors
///
/// Returns the [`location_nearest`] errors.
pub async fn route_location_nearest(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "locations/nearest",
        location_nearest(&source_of(&state), &params).await,
    )?))
}

/// `/locations/top`.
///
/// # Errors
///
/// Returns the [`top_locations`] errors.
pub async fn route_top_locations(
    State(state): State<AppState>,
    RawQuery(raw): RawQuery,
) -> Result<Json<Value>, UpstreamError> {
    let params = Params::parse(raw.as_deref());
    Ok(Json(scope(
        "locations/top",
        top_locations(&source_of(&state), &params).await,
    )?))
}

#[cfg(test)]
mod tests {
    use super::scope;
    use crate::upstream::error::UpstreamError;

    #[test]
    fn scope_rewrites_internal_labels_to_the_endpoint() {
        let error = scope(
            "search",
            Err(UpstreamError::internal(
                "kleinanzeigen categories failed: boom",
            )),
        )
        .expect_err("internal");
        match error {
            UpstreamError::Internal(message) => {
                assert_eq!(message, "kleinanzeigen search failed: boom");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn scope_keeps_client_and_not_found_errors() {
        let error = scope("search", Err(UpstreamError::client("nope"))).expect_err("client");
        assert!(matches!(error, UpstreamError::Client(message) if message == "nope"));
        let error = scope("search", Err(UpstreamError::not_found("gone"))).expect_err("missing");
        assert!(matches!(error, UpstreamError::NotFound(message) if message == "gone"));
    }
}
