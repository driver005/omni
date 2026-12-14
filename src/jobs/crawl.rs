use chrono::Utc;
use sea_orm::{ConnectionTrait, DatabaseConnection};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::ai::PriceAnalyst;
use crate::db::repo::{Repo, UpsertOutcome};
use crate::error::AppError;
use crate::scrape::{ScrapeClient, SearchQuery};
use crate::upstream::normalize;

/// What one crawl pass did.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CrawlReport {
    /// Listing cards seen.
    pub fetched: usize,
    /// Detail pages fetched successfully.
    pub details: usize,
    /// New listings stored.
    pub inserted: usize,
    /// Existing listings refreshed.
    pub updated: usize,
    /// Listings whose price dropped.
    pub price_drops: usize,
    /// Per-listing failures, kept short.
    pub errors: Vec<String>,
}

/// Crawls the first `max_pages` result pages for a keyword search and stores every listing.
///
/// The reference reads the app JSON API, which is also what works from a German connection:
/// `ads.json` for the page, then `ads/<id>.json` per listing for the full record. Each listing goes
/// through: detail fetch, upsert, AI extraction, product match, price point, analysis.
///
/// # Errors
///
/// `search_id` links the run to a saved search so the scheduler can see when it last ran; manual
/// and endpoint crawls pass `None`.
///
/// Returns an error only when the search itself cannot be fetched or stored.
pub async fn run_keyword_search(
    database: &DatabaseConnection,
    client: &ScrapeClient,
    analyst: &dyn PriceAnalyst,
    keywords: &str,
    max_pages: u32,
    search_id: Option<&str>,
) -> Result<CrawlReport, AppError> {
    let repo = Repo::new(database);
    let run_id = Uuid::now_v7().to_string();
    database
        .execute(sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Sqlite,
            "INSERT INTO crawl_runs (id, search_id, started_at) VALUES (?1, ?2, ?3)",
            vec![
                run_id.clone().into(),
                search_id.map(str::to_owned).into(),
                Utc::now().to_rfc3339().into(),
            ],
        ))
        .await?;

    let mut report = CrawlReport::default();
    for page in 1..=max_pages.max(1) {
        let params = vec![
            ("q".to_owned(), keywords.to_owned()),
            ("page".to_owned(), (page - 1).to_string()),
            ("size".to_owned(), "50".to_owned()),
        ];
        let raw = client.api_json("ads.json", &params).await?;
        let parsed = normalize::search_page(&raw);
        report.fetched += parsed.rows.len();
        for row in &parsed.rows {
            match store_row(&repo, client, analyst, row).await {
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
                Err(error) => report.errors.push(error.to_string()),
            }
        }
        if parsed.rows.len() < 50 {
            break;
        }
    }

    database
        .execute(sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Sqlite,
            "UPDATE crawl_runs SET finished_at = ?2, fetched = ?3, inserted = ?4, updated = ?5 WHERE id = ?1",
            vec![
                run_id.into(),
                Utc::now().to_rfc3339().into(),
                i64::try_from(report.fetched).unwrap_or(0).into(),
                i64::try_from(report.inserted).unwrap_or(0).into(),
                i64::try_from(report.updated).unwrap_or(0).into(),
            ],
        ))
        .await?;
    Ok(report)
}

/// Fetches one listing URL, stores it and runs the AI/product/price pipeline.
///
/// # Errors
///
/// Returns an error when the id cannot be read from the URL or the API rejects the listing.
pub async fn store_listing(
    repo: &Repo<'_>,
    client: &ScrapeClient,
    analyst: &dyn PriceAnalyst,
    url: &str,
) -> Result<(UpsertOutcome, bool), AppError> {
    let id = listing_id(url)?;
    let raw = client.api_json(&format!("ads/{id}.json"), &[]).await?;
    let item =
        normalize::listing(&raw).ok_or_else(|| AppError::NotFound(format!("listing {id}")))?;
    store_row(repo, client, analyst, &item).await
}

async fn store_row(
    repo: &Repo<'_>,
    client: &ScrapeClient,
    analyst: &dyn PriceAnalyst,
    item: &Value,
) -> Result<(UpsertOutcome, bool), AppError> {
    let id = string_field(item, "id");
    if id.is_empty() {
        return Err(AppError::Parse("listing has no id".to_owned()));
    }
    // The search row already carries most fields; the detail call adds views and the full seller.
    let detail = match client.api_json(&format!("ads/{id}.json"), &[]).await {
        Ok(raw) => normalize::listing(&raw).unwrap_or_else(|| item.clone()),
        Err(_) => item.clone(),
    };
    let listing = to_listing_detail(&detail)?;
    let outcome = repo.upsert_listing(&listing).await?;
    let Some(price) = listing.price_cents else {
        return Ok((outcome, false));
    };
    let extracted = analyst
        .extract(&listing.title, listing.description.as_deref().unwrap_or(""))
        .await?;
    if extracted.product_name.trim().is_empty() {
        return Ok((outcome, false));
    }
    let product_id = repo
        .ensure_product(
            &extracted.product_name,
            &extracted.category,
            extracted.brand.as_deref(),
        )
        .await?;
    repo.link(&product_id, &listing.id, 0.8, "ai").await?;
    repo.record_price(&product_id, &listing.id, price).await?;
    let prices: Vec<i64> = repo
        .history(&product_id)
        .await?
        .iter()
        .map(|point| point.price_cents)
        .collect();
    let analysis = analyst.analyse(
        &extracted,
        listing.description.as_deref().unwrap_or(""),
        price,
        &prices,
    );
    repo.record_analysis(&listing.id, &analysis, "local")
        .await?;
    let price_drop = outcome.price_changed
        && outcome
            .previous_price
            .is_some_and(|previous| price < previous);
    if outcome.inserted || price_drop {
        let (kind, title) = if price_drop {
            ("price_drop", format!("Preis gefallen: {}", listing.title))
        } else {
            ("new_listing", format!("Neue Anzeige: {}", listing.title))
        };
        let location = listing.location.as_deref().unwrap_or("Ort unbekannt");
        let body = match (price_drop, outcome.previous_price) {
            (true, Some(previous)) => {
                format!("{} → {} · {}", euro(previous), euro(price), location)
            }
            _ => format!("{} · {}", euro(price), location),
        };
        repo.record_notification(kind, Some(&product_id), Some(&listing.id), &title, &body)
            .await?;
    }
    Ok((outcome, price_drop))
}

fn euro(cents: i64) -> String {
    format!("{}.{:02} €", cents / 100, cents.rem_euclid(100))
}

fn to_listing_detail(item: &Value) -> Result<crate::scrape::ListingDetail, AppError> {
    let id = string_field(item, "id");
    let price = item.get("price").cloned().unwrap_or(Value::Null);
    let amount = price.get("amount").and_then(Value::as_f64);
    let category = item.get("category").cloned().unwrap_or(Value::Null);
    let location = item.get("location").cloned().unwrap_or(Value::Null);
    let seller = item.get("seller").cloned().unwrap_or(Value::Null);
    let images = item
        .get("images")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.get("link").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let attributes = item
        .get("attributes")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .map(|row| crate::scrape::Attribute {
                    key: row.get("key").and_then(Value::as_str).map(str::to_owned),
                    name: string_field(row, "name"),
                    value: row
                        .get("value")
                        .map(|value| match value {
                            Value::String(text) => text.clone(),
                            other => other.to_string(),
                        })
                        .unwrap_or_default(),
                    unit: row.get("unit").and_then(Value::as_str).map(str::to_owned),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(crate::scrape::ListingDetail {
        id,
        title: string_field(item, "title"),
        url: string_field(item, "link"),
        description: item
            .get("description")
            .and_then(Value::as_str)
            .map(str::to_owned),
        price_cents: amount.map(|value| (value * 100.0).round() as i64),
        price_text: None,
        negotiable: price
            .get("is_negotiable")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        category_id: category
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        category_name: category
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned),
        images,
        attributes,
        seller: crate::scrape::Seller {
            name: seller
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_owned),
            kind: seller
                .get("type")
                .and_then(Value::as_str)
                .map(str::to_owned),
            url: seller
                .get("link")
                .and_then(Value::as_str)
                .map(str::to_owned),
            member_since: seller
                .get("member_since")
                .and_then(Value::as_str)
                .map(str::to_owned),
            location: None,
        },
        location: location
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned),
        postal_code: location
            .get("postal_code")
            .and_then(Value::as_str)
            .map(str::to_owned),
        posted_at: item
            .get("posted_at")
            .and_then(Value::as_str)
            .map(str::to_owned),
        views: item.get("views").and_then(Value::as_i64),
    })
}

fn string_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn listing_id(value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if !trimmed.is_empty() && trimmed.chars().all(|character| character.is_ascii_digit()) {
        return Ok(trimmed.to_owned());
    }
    if let Some(index) = trimmed.find("/s-anzeige/") {
        let segment = trimmed[index..]
            .split(['?', '#'])
            .next()
            .unwrap_or_default()
            .rsplit('/')
            .next()
            .unwrap_or_default();
        let id = segment.split('-').next().unwrap_or_default();
        if !id.is_empty() && id.chars().all(|character| character.is_ascii_digit()) {
            return Ok(id.to_owned());
        }
    }
    Err(AppError::BadRequest(format!(
        "'{value}': not a listing id or link"
    )))
}

/// Kept for callers that build a query object; the API path uses raw parameters.
#[must_use]
pub fn api_params(query: &SearchQuery, page: u32) -> Vec<(String, String)> {
    let mut params = vec![
        ("q".to_owned(), query.keywords.clone()),
        ("page".to_owned(), page.saturating_sub(1).to_string()),
    ];
    if let Some(category) = query.category_id.as_deref() {
        params.push(("categoryId".to_owned(), category.to_owned()));
    }
    params
}
