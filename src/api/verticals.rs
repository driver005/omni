use axum::extract::{Query, State};
use axum::Json;
use serde::Deserialize;

use crate::error::AppError;
use crate::scrape::model::category::CategoryCard;
use crate::scrape::model::vertical::VerticalSearch;
use crate::scrape::{Pagination, SearchQuery};
use crate::state::AppState;

/// Highest reachable result offset.
const WINDOW: u64 = 10_000;
/// Default page size.
const DEFAULT_PAGE_SIZE: u32 = 25;
/// Hard page-size cap.
const PAGE_SIZE_MAX: u32 = 100;

/// Query of `/api/cars/search`.
#[derive(Debug, Default, Deserialize)]
pub struct CarsQuery {
    /// Keywords.
    #[serde(default, alias = "query")]
    pub q: Option<String>,
    /// Location id, name or postal code.
    pub location: Option<String>,
    /// Radius in kilometres.
    pub radius: Option<f64>,
    /// Brand such as `BMW`.
    pub make: Option<String>,
    /// Model, requires `make` upstream.
    pub model: Option<String>,
    /// `petrol`, `diesel`, `cng`, `lpg`, `hybrid`, `electric` or `other`.
    pub fuel: Option<String>,
    /// `automatic` or `manual`.
    pub transmission: Option<String>,
    /// `small_car`, `sedan`, `estate`, `convertible`, `suv`, `van`, `coupe` or `other`.
    pub body_type: Option<String>,
    /// `beige`, `blue`, `brown`, `yellow`, `gold`, `grey`, `green`, `orange`, `red`, `black`, `silver`, `purple`, `white` or `other`.
    pub color: Option<String>,
    /// `undamaged` or `damaged`.
    pub condition: Option<String>,
    /// First registration from.
    pub min_year: Option<f64>,
    /// First registration to.
    pub max_year: Option<f64>,
    /// Mileage from.
    pub min_mileage: Option<f64>,
    /// Mileage to.
    pub max_mileage: Option<f64>,
    /// Power from, in PS.
    pub min_power: Option<f64>,
    /// Power to, in PS.
    pub max_power: Option<f64>,
    /// Minimum price in euros.
    pub min_price: Option<f64>,
    /// Maximum price in euros.
    pub max_price: Option<f64>,
    /// `private` or `commercial`.
    pub seller_type: Option<String>,
    /// `newest`, `price_asc`, `price_desc` or `distance`.
    pub sort: Option<String>,
    /// One-based page.
    pub page: Option<u32>,
    /// Results per page, capped at 100.
    pub page_size: Option<u32>,
}

/// Query of `/api/real-estate/search`.
#[derive(Debug, Default, Deserialize)]
pub struct RealEstateQuery {
    /// Keywords.
    #[serde(default, alias = "query")]
    pub q: Option<String>,
    /// `apartment_rent`, `apartment_buy`, `house_rent` or `house_buy`.
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    /// Location id, name or postal code.
    pub location: Option<String>,
    /// Radius in kilometres.
    pub radius: Option<f64>,
    /// Minimum rent or purchase price in euros.
    pub min_price: Option<f64>,
    /// Maximum rent or purchase price in euros.
    pub max_price: Option<f64>,
    /// Rooms from.
    pub min_rooms: Option<f64>,
    /// Rooms to.
    pub max_rooms: Option<f64>,
    /// Living area from, in square metres.
    pub min_area: Option<f64>,
    /// Living area to, in square metres.
    pub max_area: Option<f64>,
    /// Plot area from.
    pub min_plot_area: Option<f64>,
    /// Plot area to.
    pub max_plot_area: Option<f64>,
    /// Year built from.
    pub min_year_built: Option<f64>,
    /// Year built to.
    pub max_year_built: Option<f64>,
    /// Property type such as `dachgeschosswohnung`.
    pub property_type: Option<String>,
    /// Comma-separated features such as `balcony,garden`.
    pub features: Option<String>,
    /// `private` or `commercial`.
    pub seller_type: Option<String>,
    /// `newest`, `price_asc`, `price_desc` or `distance`.
    pub sort: Option<String>,
    /// One-based page.
    pub page: Option<u32>,
    /// Results per page, capped at 100.
    pub page_size: Option<u32>,
}

/// Query of `/api/jobs/search`.
#[derive(Debug, Default, Deserialize)]
pub struct JobsQuery {
    /// Keywords.
    #[serde(default, alias = "query")]
    pub q: Option<String>,
    /// Job field preset such as `office_admin`.
    pub field: Option<String>,
    /// Location id, name or postal code.
    pub location: Option<String>,
    /// Radius in kilometres.
    pub radius: Option<f64>,
    /// `private` or `commercial`.
    pub seller_type: Option<String>,
    /// `offer` or `wanted`.
    pub ad_type: Option<String>,
    /// `newest`, `price_asc`, `price_desc` or `distance`.
    pub sort: Option<String>,
    /// One-based page.
    pub page: Option<u32>,
    /// Results per page, capped at 100.
    pub page_size: Option<u32>,
}

/// Used cars by make, mileage, power, fuel and condition.
///
/// # Errors
///
/// Returns a bad-request error for an unreachable page window and upstream or
/// parse errors from the search page.
pub async fn cars(
    State(state): State<AppState>,
    Query(query): Query<CarsQuery>,
) -> Result<Json<VerticalSearch>, AppError> {
    if query.model.is_some() && query.make.is_none() {
        return Err(AppError::BadRequest(
            "model needs make (e.g. ?make=bmw&model=3er)".to_owned(),
        ));
    }
    let mut attributes = Vec::new();
    push_attr(&mut attributes, "autos.marke", query.make.clone());
    push_attr(&mut attributes, "autos.model", query.model.clone());
    push_attr(
        &mut attributes,
        "autos.fuel",
        mapped(query.fuel.as_deref(), CAR_FUELS),
    );
    push_attr(
        &mut attributes,
        "autos.shift",
        mapped(query.transmission.as_deref(), CAR_TRANSMISSIONS),
    );
    push_attr(
        &mut attributes,
        "autos.typ",
        mapped(query.body_type.as_deref(), CAR_BODY_TYPES),
    );
    push_attr(
        &mut attributes,
        "autos.aussenfarbe",
        mapped(query.color.as_deref(), CAR_COLORS),
    );
    push_attr(
        &mut attributes,
        "autos.schaden",
        mapped(query.condition.as_deref(), CAR_CONDITIONS),
    );
    push_attr(
        &mut attributes,
        "autos.ez",
        range(query.min_year, query.max_year),
    );
    push_attr(
        &mut attributes,
        "autos.km",
        range(query.min_mileage, query.max_mileage),
    );
    push_attr(
        &mut attributes,
        "autos.power",
        range(query.min_power, query.max_power),
    );
    let search = build_search(SearchInput {
        keywords: query.q.clone(),
        category_id: Some("216".to_owned()),
        location: query.location.clone(),
        radius: query.radius,
        min_price: query.min_price,
        max_price: query.max_price,
        seller_type: query.seller_type.clone(),
        sort: query.sort.clone(),
        ad_type: None,
        attributes,
    });
    let response = run(
        &state,
        search,
        query.page,
        query.page_size,
        card("216", "Autos"),
    )
    .await?;
    Ok(Json(response))
}

/// Flats and houses to rent or buy.
///
/// # Errors
///
/// Returns a bad-request error for an unreachable page window and upstream or
/// parse errors from the search page.
pub async fn real_estate(
    State(state): State<AppState>,
    Query(query): Query<RealEstateQuery>,
) -> Result<Json<VerticalSearch>, AppError> {
    let kind = query.kind.as_deref().unwrap_or("apartment_rent");
    let (category_id, prefix) = REAL_ESTATE
        .iter()
        .find(|(name, _, _)| *name == kind)
        .map(|(_, id, prefix)| (*id, *prefix))
        .unwrap_or(("203", "wohnung_mieten"));
    let mut attributes = Vec::new();
    push_attr(
        &mut attributes,
        &format!("{prefix}.zimmer"),
        range(query.min_rooms, query.max_rooms),
    );
    push_attr(
        &mut attributes,
        &format!("{prefix}.qm"),
        range(query.min_area, query.max_area),
    );
    push_attr(
        &mut attributes,
        &format!("{prefix}.grundstuecksflaeche"),
        range(query.min_plot_area, query.max_plot_area),
    );
    push_attr(
        &mut attributes,
        &format!("{prefix}.baujahr"),
        range(query.min_year_built, query.max_year_built),
    );
    let property_key = if kind.starts_with("house") {
        "haustyp"
    } else {
        "wohnungstyp"
    };
    push_attr(
        &mut attributes,
        &format!("{prefix}.{property_key}"),
        query.property_type.clone(),
    );
    for feature in query
        .features
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|feature| !feature.is_empty())
    {
        attributes.push((format!("{prefix}.{feature}"), "true".to_owned()));
    }
    let search = build_search(SearchInput {
        keywords: query.q.clone(),
        category_id: Some(category_id.to_owned()),
        location: query.location.clone(),
        radius: query.radius,
        min_price: query.min_price,
        max_price: query.max_price,
        seller_type: query.seller_type.clone(),
        sort: query.sort.clone(),
        ad_type: None,
        attributes,
    });
    let response = run(
        &state,
        search,
        query.page,
        query.page_size,
        card(category_id, "Immobilien"),
    )
    .await?;
    Ok(Json(response))
}

/// Job listings by keyword, field and place.
///
/// # Errors
///
/// Returns a bad-request error for an unreachable page window and upstream or
/// parse errors from the search page.
pub async fn jobs(
    State(state): State<AppState>,
    Query(query): Query<JobsQuery>,
) -> Result<Json<VerticalSearch>, AppError> {
    let category_id = query
        .field
        .as_deref()
        .map(|field| {
            JOB_FIELDS
                .iter()
                .find(|(name, _)| *name == field)
                .map(|(_, id)| *id)
                .unwrap_or(field)
        })
        .unwrap_or("102");
    let search = build_search(SearchInput {
        keywords: query.q.clone(),
        category_id: Some(category_id.to_owned()),
        location: query.location.clone(),
        radius: query.radius,
        min_price: None,
        max_price: None,
        seller_type: query.seller_type.clone(),
        sort: query.sort.clone(),
        ad_type: query.ad_type.clone(),
        attributes: Vec::new(),
    });
    let response = run(
        &state,
        search,
        query.page,
        query.page_size,
        card(category_id, "Jobs"),
    )
    .await?;
    Ok(Json(response))
}

async fn run(
    state: &AppState,
    mut search: SearchQuery,
    page: Option<u32>,
    page_size: Option<u32>,
    category: CategoryCard,
) -> Result<VerticalSearch, AppError> {
    let page = page.unwrap_or(1).max(1);
    let page_size = page_size
        .unwrap_or(DEFAULT_PAGE_SIZE)
        .clamp(1, PAGE_SIZE_MAX);
    if u64::from(page) * u64::from(page_size) > WINDOW {
        return Err(AppError::BadRequest(format!(
            "page x page_size must stay at or below {WINDOW}"
        )));
    }
    search.page = Some(page);
    let url = state.scraper().search_url(&search)?;
    let html = state.scraper().get(&url).await?;
    let parsed = state.scraper().parser().search_page(&html)?;
    Ok(VerticalSearch {
        query: Some(search.keywords).filter(|value| !value.is_empty()),
        category: Some(category),
        results: parsed.listings,
        category_counts: Vec::new(),
        pagination: Pagination::new(page, page_size, parsed.total),
    })
}

fn build_search(input: SearchInput) -> SearchQuery {
    SearchQuery {
        keywords: input.keywords.unwrap_or_default(),
        category_id: input.category_id,
        min_price_cents: input.min_price.map(|price| (price * 100.0).round() as i64),
        max_price_cents: input.max_price.map(|price| (price * 100.0).round() as i64),
        location_id: input.location,
        radius_km: input.radius.map(|value| value.round().max(0.0) as u32),
        page: None,
        attributes: input.attributes,
        sort: input.sort,
        seller_type: input.seller_type,
        ad_type: input.ad_type,
    }
}

struct SearchInput {
    keywords: Option<String>,
    category_id: Option<String>,
    location: Option<String>,
    radius: Option<f64>,
    min_price: Option<f64>,
    max_price: Option<f64>,
    seller_type: Option<String>,
    sort: Option<String>,
    ad_type: Option<String>,
    attributes: Vec<(String, String)>,
}

fn push_attr(attributes: &mut Vec<(String, String)>, key: &str, value: Option<String>) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        attributes.push((key.to_owned(), value));
    }
}

fn range(low: Option<f64>, high: Option<f64>) -> Option<String> {
    if low.is_none() && high.is_none() {
        return None;
    }
    let format = |value: Option<f64>| {
        value.map_or_else(String::new, |number| {
            if number.fract() == 0.0 {
                format!("{}", number as i64)
            } else {
                number.to_string()
            }
        })
    };
    Some(format!("{},{}", format(low), format(high)))
}

fn mapped(value: Option<&str>, table: &[(&str, &str)]) -> Option<String> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    if let Some((_, token)) = table
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(value))
    {
        return Some((*token).to_owned());
    }
    Some(value.to_owned())
}

fn card(id: &str, name: &str) -> CategoryCard {
    CategoryCard {
        id: id.to_owned(),
        name: Some(name.to_owned()),
        slug: None,
        parent_id: None,
        path: vec![name.to_owned()],
    }
}

const CAR_FUELS: &[(&str, &str)] = &[
    ("petrol", "benzin"),
    ("diesel", "diesel"),
    ("cng", "cng"),
    ("lpg", "lpg"),
    ("hybrid", "hybrid"),
    ("electric", "elektro"),
    ("other", "andere"),
];

const CAR_TRANSMISSIONS: &[(&str, &str)] = &[("automatic", "automatik"), ("manual", "manuell")];

const CAR_BODY_TYPES: &[(&str, &str)] = &[
    ("small_car", "kleinwagen"),
    ("sedan", "limousine"),
    ("estate", "kombi"),
    ("convertible", "cabrio"),
    ("suv", "suv"),
    ("van", "bus"),
    ("coupe", "coupe"),
    ("other", "andere"),
];

const CAR_COLORS: &[(&str, &str)] = &[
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

const CAR_CONDITIONS: &[(&str, &str)] = &[("undamaged", "nein"), ("damaged", "ja")];

const REAL_ESTATE: &[(&str, &str, &str)] = &[
    ("apartment_rent", "203", "wohnung_mieten"),
    ("apartment_buy", "196", "wohnung_kaufen"),
    ("house_rent", "205", "haus_mieten"),
    ("house_buy", "208", "haus_kaufen"),
];

const JOB_FIELDS: &[(&str, &str)] = &[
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
