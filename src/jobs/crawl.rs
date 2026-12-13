use chrono::Utc;
use sea_orm::{ConnectionTrait, DatabaseConnection};
use serde::Serialize;
use uuid::Uuid;

use crate::ai::PriceAnalyst;
use crate::db::repo::{Repo, UpsertOutcome};
use crate::error::AppError;
use crate::scrape::{ScrapeClient, SearchQuery};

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
/// Each listing goes through: detail fetch, upsert, AI extraction, product match, price point.
/// Errors are collected per listing so one broken ad never aborts a pass.
///
/// # Errors
///
/// Returns an error only when the search itself cannot be fetched or stored.
pub async fn run_keyword_search(
    database: &DatabaseConnection,
    client: &ScrapeClient,
    analyst: &dyn PriceAnalyst,
    keywords: &str,
    max_pages: u32,
) -> Result<CrawlReport, AppError> {
    let repo = Repo::new(database);
    let run_id = Uuid::now_v7().to_string();
    database
        .execute(sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Sqlite,
            "INSERT INTO crawl_runs (id, started_at) VALUES (?1, ?2)",
            vec![run_id.clone().into(), Utc::now().to_rfc3339().into()],
        ))
        .await?;

    let mut report = CrawlReport::default();
    for page in 1..=max_pages.max(1) {
        let query = SearchQuery {
            keywords: keywords.to_owned(),
            page: Some(page),
            ..SearchQuery::default()
        };
        let results = client.fetch_search(&query).await?;
        report.fetched += results.listings.len();
        for card in &results.listings {
            match store_listing(&repo, client, analyst, &card.url).await {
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
                Err(error) => report.errors.push(format!("{}: {error}", card.id)),
            }
        }
        if results
            .last_page
            .is_some_and(|last| i64::from(page) >= last)
        {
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
/// Returns an error when the detail page cannot be fetched, parsed or stored.
pub async fn store_listing(
    repo: &Repo<'_>,
    client: &ScrapeClient,
    analyst: &dyn PriceAnalyst,
    url: &str,
) -> Result<(UpsertOutcome, bool), AppError> {
    let detail = client.fetch_listing(url).await?;
    let outcome = repo.upsert_listing(&detail).await?;
    let Some(price) = detail.price_cents else {
        return Ok((outcome, false));
    };
    let extracted = analyst
        .extract(&detail.title, detail.description.as_deref().unwrap_or(""))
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
    repo.link(&product_id, &detail.id, 0.8, "ai").await?;
    repo.record_price(&product_id, &detail.id, price).await?;
    let prices: Vec<i64> = repo
        .history(&product_id)
        .await?
        .iter()
        .map(|point| point.price_cents)
        .collect();
    let analysis = analyst.analyse(
        &extracted,
        detail.description.as_deref().unwrap_or(""),
        price,
        &prices,
    );
    repo.record_analysis(&detail.id, &analysis, "local").await?;
    let price_drop = outcome.price_changed
        && outcome
            .previous_price
            .is_some_and(|previous| price < previous);
    if outcome.inserted || price_drop {
        let (kind, title) = if price_drop {
            ("price_drop", format!("Preis gefallen: {}", detail.title))
        } else {
            ("new_listing", format!("Neue Anzeige: {}", detail.title))
        };
        let body = format!("{price} Cent — {}", detail.url);
        repo.record_notification(kind, Some(&product_id), Some(&detail.id), &title, &body)
            .await?;
    }
    Ok((outcome, price_drop))
}
