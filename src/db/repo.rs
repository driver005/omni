use chrono::Utc;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, Statement};
use serde::Serialize;
use uuid::Uuid;

use crate::error::AppError;
use crate::scrape::ListingDetail;

/// One listing as shown in the dashboard.
#[derive(Debug, Clone, Serialize)]
pub struct ListingRow {
    /// Upstream id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Absolute URL.
    pub url: String,
    /// Price in cents.
    pub price_cents: Option<i64>,
    /// Location text.
    pub location: Option<String>,
    /// Category name.
    pub category_name: Option<String>,
    /// First time this listing was seen.
    pub first_seen: String,
    /// Last time it was seen.
    pub last_seen: String,
    /// Source key: kleinanzeigen, amazon, ebay or shopify.
    pub source: String,
}

/// Result of storing one listing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpsertOutcome {
    /// Whether the row is new.
    pub inserted: bool,
    /// Whether the price differs from the stored one.
    pub price_changed: bool,
    /// Price that was stored before this write.
    pub previous_price: Option<i64>,
}

/// One point in a product's price history.
#[derive(Debug, Clone, Serialize)]
pub struct PricePoint {
    /// Observation time, ISO-8601.
    pub observed_at: String,
    /// Price in cents.
    pub price_cents: i64,
}

/// One current offer for a product, scored against its history.
#[derive(Debug, Clone, Serialize)]
pub struct OfferRow {
    /// Listing id.
    pub listing_id: String,
    /// Title.
    pub title: String,
    /// Absolute URL.
    pub url: String,
    /// Price in cents.
    pub price_cents: Option<i64>,
    /// Location text.
    pub location: Option<String>,
    /// Deal score, price divided by median; lower is better.
    pub deal_score: Option<f64>,
    /// AI summary.
    pub summary: Option<String>,
    /// Source key of the listing.
    pub source: String,
}

/// One canonical product.
#[derive(Debug, Clone, Serialize)]
pub struct ProductRow {
    /// Product id.
    pub id: String,
    /// Canonical name.
    pub name: String,
    /// Category id.
    pub category_id: Option<String>,
    /// Brand.
    pub brand: Option<String>,
    /// Number of linked listings.
    pub listings: i64,
}

/// SQLite repository.
pub struct Repo<'a> {
    database: &'a DatabaseConnection,
}

impl<'a> Repo<'a> {
    /// Wraps a connection.
    #[must_use]
    pub fn new(database: &'a DatabaseConnection) -> Self {
        Self { database }
    }

    /// Stores or refreshes one listing and returns what changed.
    ///
    /// # Errors
    ///
    /// Returns a storage error when any statement fails.
    pub async fn upsert_listing(&self, detail: &ListingDetail) -> Result<UpsertOutcome, AppError> {
        self.upsert_listing_from(detail, "kleinanzeigen").await
    }

    /// Stores or refreshes one listing from any source (`kleinanzeigen`, `amazon`, `ebay`,
    /// `shopify`) and returns what changed.
    ///
    /// # Errors
    ///
    /// Returns a storage error when any statement fails.
    pub async fn upsert_listing_from(
        &self,
        detail: &ListingDetail,
        source: &str,
    ) -> Result<UpsertOutcome, AppError> {
        let previous = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT price_cents FROM listings WHERE id = ?1",
                [detail.id.clone().into()],
            ))
            .await?
            .map(|row| row.try_get_by_index::<Option<i64>>(0))
            .transpose()?
            .flatten();
        let existed = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT 1 FROM listings WHERE id = ?1",
                [detail.id.clone().into()],
            ))
            .await?
            .is_some();
        let now = Utc::now().to_rfc3339();
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                UPSERT_LISTING_SQL,
                vec![
                    detail.id.clone().into(),
                    detail.title.clone().into(),
                    detail.description.clone().into(),
                    detail.url.clone().into(),
                    detail.price_cents.into(),
                    "EUR".into(),
                    i64::from(detail.negotiable).into(),
                    detail.category_id.clone().into(),
                    detail.category_name.clone().into(),
                    detail.location.clone().into(),
                    detail.postal_code.clone().into(),
                    detail.seller.name.clone().into(),
                    detail.seller.kind.clone().into(),
                    detail.posted_at.clone().into(),
                    now.clone().into(),
                    now.into(),
                    i64::try_from(detail.images.len()).unwrap_or(0).into(),
                    detail.views.into(),
                    serde_json::to_string(detail)?.into(),
                    source.to_owned().into(),
                ],
            ))
            .await?;
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "DELETE FROM listing_images WHERE listing_id = ?1",
                [detail.id.clone().into()],
            ))
            .await?;
        for (position, url) in detail.images.iter().enumerate() {
            self.database
                .execute(Statement::from_sql_and_values(
                    DbBackend::Sqlite,
                    "INSERT INTO listing_images (listing_id, position, url) VALUES (?1, ?2, ?3)",
                    vec![
                        detail.id.clone().into(),
                        i64::try_from(position).unwrap_or(0).into(),
                        url.clone().into(),
                    ],
                ))
                .await?;
        }
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "DELETE FROM listing_attributes WHERE listing_id = ?1",
                [detail.id.clone().into()],
            ))
            .await?;
        for attribute in &detail.attributes {
            self.database
                .execute(Statement::from_sql_and_values(
                    DbBackend::Sqlite,
                    "INSERT OR REPLACE INTO listing_attributes (listing_id, key, name, value) VALUES (?1, ?2, ?3, ?4)",
                    vec![
                        detail.id.clone().into(),
                        attribute.key.clone().unwrap_or_else(|| attribute.name.clone()).into(),
                        attribute.name.clone().into(),
                        attribute.value.clone().into(),
                    ],
                ))
                .await?;
        }
        Ok(UpsertOutcome {
            inserted: !existed,
            price_changed: existed && previous != detail.price_cents,
            previous_price: previous,
        })
    }

    /// Lists the most recently seen listings.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn recent(&self, limit: i64) -> Result<Vec<ListingRow>, AppError> {
        let rows = self
            .database
            .query_all(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT id, title, url, price_cents, location_name, category_name, first_seen, last_seen, source \
                 FROM listings ORDER BY first_seen DESC LIMIT ?1",
                [limit.into()],
            ))
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(ListingRow {
                    id: row.try_get_by_index(0)?,
                    title: row.try_get_by_index(1)?,
                    url: row.try_get_by_index(2)?,
                    price_cents: row.try_get_by_index(3)?,
                    location: row.try_get_by_index(4)?,
                    category_name: row.try_get_by_index(5)?,
                    first_seen: row.try_get_by_index(6)?,
                    last_seen: row.try_get_by_index(7)?,
                    source: row.try_get_by_index(8)?,
                })
            })
            .collect()
    }

    /// Finds or creates the canonical product for a normalized name.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the write fails.
    pub async fn ensure_product(
        &self,
        name: &str,
        category: &str,
        brand: Option<&str>,
    ) -> Result<String, AppError> {
        let now = Utc::now().to_rfc3339();
        let row = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT INTO products (id, name, category_id, brand, model, key_specs, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?4, NULL, NULL, ?5, ?5) \
                 ON CONFLICT (name) DO UPDATE SET updated_at = excluded.updated_at \
                 RETURNING id",
                vec![
                    Uuid::now_v7().to_string().into(),
                    name.into(),
                    category.into(),
                    brand.map(str::to_owned).into(),
                    now.into(),
                ],
            ))
            .await?
            .ok_or_else(|| AppError::NotFound("product upsert returned nothing".to_owned()))?;
        Ok(row.try_get_by_index(0)?)
    }

    /// Links a listing to a product.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the write fails.
    pub async fn link(
        &self,
        product_id: &str,
        listing_id: &str,
        confidence: f64,
        matched_by: &str,
    ) -> Result<(), AppError> {
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT OR REPLACE INTO product_listings (product_id, listing_id, confidence, matched_by, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                vec![
                    product_id.into(),
                    listing_id.into(),
                    confidence.into(),
                    matched_by.into(),
                    Utc::now().to_rfc3339().into(),
                ],
            ))
            .await?;
        Ok(())
    }

    /// Appends one price observation.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the insert fails.
    pub async fn record_price(
        &self,
        product_id: &str,
        listing_id: &str,
        price_cents: i64,
    ) -> Result<(), AppError> {
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT INTO price_points (product_id, listing_id, price_cents, observed_at) VALUES (?1, ?2, ?3, ?4)",
                vec![
                    product_id.into(),
                    listing_id.into(),
                    price_cents.into(),
                    Utc::now().to_rfc3339().into(),
                ],
            ))
            .await?;
        Ok(())
    }

    /// Appends a notification for the dispatcher.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the insert fails.
    pub async fn record_notification(
        &self,
        kind: &str,
        product_id: Option<&str>,
        listing_id: Option<&str>,
        title: &str,
        body: &str,
    ) -> Result<(), AppError> {
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT INTO notifications (id, kind, product_id, listing_id, title, body, created_at)                  VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                vec![
                    Uuid::now_v7().to_string().into(),
                    kind.into(),
                    product_id.map(str::to_owned).into(),
                    listing_id.map(str::to_owned).into(),
                    title.into(),
                    body.into(),
                    Utc::now().to_rfc3339().into(),
                ],
            ))
            .await?;
        Ok(())
    }

    /// Loads one product.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn product(&self, id: &str) -> Result<Option<ProductRow>, AppError> {
        let row = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT p.id, p.name, p.category_id, p.brand, (SELECT count(*) FROM product_listings pl WHERE pl.product_id = p.id) FROM products p WHERE p.id = ?1",
                [id.into()],
            ))
            .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        Ok(Some(ProductRow {
            id: row.try_get_by_index(0)?,
            name: row.try_get_by_index(1)?,
            category_id: row.try_get_by_index(2)?,
            brand: row.try_get_by_index(3)?,
            listings: row.try_get_by_index(4)?,
        }))
    }

    /// Lists the live offers for a product, cheapest and best-scored first.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn offers(&self, product_id: &str) -> Result<Vec<OfferRow>, AppError> {
        let rows = self
            .database
            .query_all(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT l.id, l.title, l.url, l.price_cents, l.location_name, a.deal_score, a.summary, l.source \
                 FROM listings l \
                 JOIN product_listings pl ON pl.listing_id = l.id \
                 LEFT JOIN listing_analyses a ON a.listing_id = l.id \
                 WHERE pl.product_id = ?1 AND l.status = 'active' \
                 ORDER BY COALESCE(a.deal_score, 9.99), l.price_cents",
                [product_id.into()],
            ))
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(OfferRow {
                    listing_id: row.try_get_by_index(0)?,
                    title: row.try_get_by_index(1)?,
                    url: row.try_get_by_index(2)?,
                    price_cents: row.try_get_by_index(3)?,
                    location: row.try_get_by_index(4)?,
                    deal_score: row.try_get_by_index(5)?,
                    summary: row.try_get_by_index(6)?,
                    source: row.try_get_by_index(7)?,
                })
            })
            .collect()
    }

    /// Stores the AI analysis for one listing.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the write fails.
    pub async fn record_analysis(
        &self,
        listing_id: &str,
        analysis: &crate::ai::Analysis,
        model: &str,
    ) -> Result<(), AppError> {
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT OR REPLACE INTO listing_analyses \
                 (listing_id, summary, deal_score, fair_low_cents, fair_high_cents, red_flags, model, analyzed_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                vec![
                    listing_id.into(),
                    analysis.summary.clone().into(),
                    analysis.deal_score.into(),
                    analysis.fair_price.low_cents.into(),
                    analysis.fair_price.high_cents.into(),
                    serde_json::to_string(&analysis.red_flags)?.into(),
                    model.into(),
                    Utc::now().to_rfc3339().into(),
                ],
            ))
            .await?;
        Ok(())
    }

    /// Reads a product's price history, oldest first.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn history(&self, product_id: &str) -> Result<Vec<PricePoint>, AppError> {
        let rows = self
            .database
            .query_all(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT observed_at, price_cents FROM price_points WHERE product_id = ?1 ORDER BY observed_at",
                [product_id.into()],
            ))
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(PricePoint {
                    observed_at: row.try_get_by_index(0)?,
                    price_cents: row.try_get_by_index(1)?,
                })
            })
            .collect()
    }

    /// Lists products with their linked listing counts.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn products(&self, limit: i64) -> Result<Vec<ProductRow>, AppError> {
        let rows = self
            .database
            .query_all(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT p.id, p.name, p.category_id, p.brand, count(pl.listing_id) \
                 FROM products p LEFT JOIN product_listings pl ON pl.product_id = p.id \
                 GROUP BY p.id ORDER BY count(pl.listing_id) DESC, p.updated_at DESC LIMIT ?1",
                [limit.into()],
            ))
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(ProductRow {
                    id: row.try_get_by_index(0)?,
                    name: row.try_get_by_index(1)?,
                    category_id: row.try_get_by_index(2)?,
                    brand: row.try_get_by_index(3)?,
                    listings: row.try_get_by_index(4)?,
                })
            })
            .collect()
    }
}

/// One product with the aggregates the suite lists.
#[derive(Debug, Clone, Serialize)]
pub struct ProductSummary {
    /// Product id.
    pub id: String,
    /// Canonical name.
    pub name: String,
    /// Category id.
    pub category_id: Option<String>,
    /// Brand.
    pub brand: Option<String>,
    /// Linked active listings.
    pub listings: i64,
    /// Cheapest active asking price in cents.
    pub min_price: Option<i64>,
    /// Best (lowest) deal score across linked analyses.
    pub best_score: Option<f64>,
    /// Latest observation time.
    pub last_seen: Option<String>,
    /// Recent price points, oldest first, for the row sparkline.
    pub series: Vec<i64>,
}

/// Filters for the listing browser.
#[derive(Debug, Clone, Default)]
pub struct ListingFilter {
    /// Free text over title, product and location.
    pub query: String,
    /// Product id.
    pub product: Option<String>,
    /// Minimum price in cents.
    pub min_price: Option<i64>,
    /// Maximum price in cents.
    pub max_price: Option<i64>,
    /// Only rows with this deal band: good, fair, high.
    pub band: Option<String>,
    /// Only rows from this source key.
    pub source: Option<String>,
    /// One-based page.
    pub page: i64,
    /// Rows per page.
    pub per_page: i64,
}

/// One row of the listing browser.
#[derive(Debug, Clone, Serialize)]
pub struct ListingBrowseRow {
    /// Listing id.
    pub id: String,
    /// Title.
    pub title: String,
    /// Absolute URL.
    pub url: String,
    /// Price in cents.
    pub price_cents: Option<i64>,
    /// Location text.
    pub location: Option<String>,
    /// Category name.
    pub category_name: Option<String>,
    /// Canonical product name, when linked.
    pub product_name: Option<String>,
    /// Deal score.
    pub deal_score: Option<f64>,
    /// Last seen, ISO-8601.
    pub last_seen: String,
    /// First image URL.
    pub image: Option<String>,
    /// Source key.
    pub source: String,
}

/// A saved search with its run status.
#[derive(Debug, Clone, Serialize)]
pub struct SearchRow {
    /// Search id.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Upstream keywords.
    pub query: String,
    /// Seconds between runs.
    pub interval_seconds: i64,
    /// Whether the scheduler picks it up.
    pub enabled: bool,
    /// Latest run start, ISO-8601.
    pub last_run: Option<String>,
    /// Latest run end, ISO-8601.
    pub last_finished: Option<String>,
    /// Source key the search crawls.
    pub source: String,
}

/// One notification row.
#[derive(Debug, Clone, Serialize)]
pub struct NotificationRow {
    /// Notification id.
    pub id: String,
    /// `new_listing` or `price_drop`.
    pub kind: String,
    /// Linked product.
    pub product_id: Option<String>,
    /// Title.
    pub title: String,
    /// Body.
    pub body: String,
    /// Created at, ISO-8601.
    pub created_at: String,
    /// Delivered at, ISO-8601.
    pub sent_at: Option<String>,
    /// Read at, ISO-8601.
    pub read_at: Option<String>,
}

/// Counters and feeds for the dashboard.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Dashboard {
    /// Listings in the database.
    pub listings: i64,
    /// Products in the database.
    pub products: i64,
    /// Analyses rated great.
    pub great_deals: i64,
    /// Notifications not delivered yet.
    pub pending_alerts: i64,
    /// Price points observed in the last 24 hours.
    pub observations_24h: i64,
    /// Products with the best deal score.
    pub best: Vec<ProductSummary>,
    /// Recent price-drop notifications.
    pub drops: Vec<NotificationRow>,
}

impl Repo<'_> {
    /// Counters, best deals and recent drops for the dashboard.
    ///
    /// # Errors
    ///
    /// Returns a storage error when a query fails.
    pub async fn dashboard(&self) -> Result<Dashboard, AppError> {
        let row = self
            .database
            .query_one(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT (SELECT count(*) FROM listings), \
                        (SELECT count(*) FROM products), \
                        (SELECT count(*) FROM listing_analyses WHERE deal_score <= 0.7), \
                        (SELECT count(*) FROM notifications WHERE sent_at IS NULL), \
                        (SELECT count(*) FROM price_points WHERE observed_at >= datetime('now', '-1 day'))"
                    .to_owned(),
            ))
            .await?;
        let mut dashboard = Dashboard::default();
        if let Some(row) = row {
            dashboard.listings = row.try_get_by_index(0)?;
            dashboard.products = row.try_get_by_index(1)?;
            dashboard.great_deals = row.try_get_by_index(2)?;
            dashboard.pending_alerts = row.try_get_by_index(3)?;
            dashboard.observations_24h = row.try_get_by_index(4)?;
        }
        dashboard.best = self.product_summaries("", "deals", 5, 0).await?;
        dashboard.drops = self
            .notifications(4, Some("price_drop"), None)
            .await
            .unwrap_or_default();
        Ok(dashboard)
    }

    /// Products with listing counts, cheapest price and best score.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn product_summaries(
        &self,
        query: &str,
        sort: &str,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<ProductSummary>, AppError> {
        let order = match sort {
            "price" => "min_price IS NULL, min_price ASC",
            "recent" => "last_seen IS NULL, last_seen DESC",
            "listings" => "n DESC, last_seen DESC",
            _ => "best_score IS NULL, best_score ASC, n DESC",
        };
        let sql = format!(
            "SELECT p.id, p.name, p.category_id, p.brand, count(DISTINCT pl.listing_id) AS n, \
                    min(CASE WHEN l.status = 'active' THEN l.price_cents END) AS min_price, \
                    min(a.deal_score) AS best_score, max(l.last_seen) AS last_seen \
             FROM products p \
             LEFT JOIN product_listings pl ON pl.product_id = p.id \
             LEFT JOIN listings l ON l.id = pl.listing_id \
             LEFT JOIN listing_analyses a ON a.listing_id = l.id \
             WHERE (?1 = '' OR p.name LIKE ?2 OR p.brand LIKE ?2) \
             GROUP BY p.id ORDER BY {order} LIMIT ?3 OFFSET ?4"
        );
        let like = format!("%{}%", query.trim());
        let rows = self
            .database
            .query_all(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                sql,
                vec![
                    query.trim().to_owned().into(),
                    like.into(),
                    limit.into(),
                    offset.into(),
                ],
            ))
            .await?;
        let mut products: Vec<ProductSummary> = rows
            .into_iter()
            .map(|row| {
                Ok(ProductSummary {
                    id: row.try_get_by_index(0)?,
                    name: row.try_get_by_index(1)?,
                    category_id: row.try_get_by_index(2)?,
                    brand: row.try_get_by_index(3)?,
                    listings: row.try_get_by_index(4)?,
                    min_price: row.try_get_by_index(5)?,
                    best_score: row.try_get_by_index(6)?,
                    last_seen: row.try_get_by_index(7)?,
                    series: Vec::new(),
                })
            })
            .collect::<Result<_, AppError>>()?;
        self.attach_series(&mut products).await?;
        Ok(products)
    }

    async fn attach_series(&self, products: &mut [ProductSummary]) -> Result<(), AppError> {
        for product in products {
            let rows = self
                .database
                .query_all(Statement::from_sql_and_values(
                    DbBackend::Sqlite,
                    "SELECT price_cents FROM (SELECT price_cents, row_number() OVER (ORDER BY observed_at DESC) AS rn \
                     FROM price_points WHERE product_id = ?1) WHERE rn <= 12 ORDER BY rn DESC",
                    [product.id.clone().into()],
                ))
                .await?;
            product.series = rows
                .into_iter()
                .map(|row| row.try_get_by_index(0))
                .collect::<Result<_, _>>()?;
        }
        Ok(())
    }

    /// One page of the listing browser plus the unpaged total.
    ///
    /// # Errors
    ///
    /// Returns a storage error when a query fails.
    pub async fn listing_browser(
        &self,
        filter: &ListingFilter,
    ) -> Result<(Vec<ListingBrowseRow>, i64), AppError> {
        let mut conditions = vec!["l.status = 'active'".to_owned()];
        let mut values: Vec<sea_orm::Value> = Vec::new();
        let trimmed = filter.query.trim();
        if !trimmed.is_empty() {
            values.push(format!("%{trimmed}%").into());
            let at = values.len();
            conditions.push(format!(
                "(l.title LIKE ?{at} OR p.name LIKE ?{at} OR l.location_name LIKE ?{at})"
            ));
        }
        if let Some(product) = filter.product.as_deref().filter(|value| !value.is_empty()) {
            values.push(product.to_owned().into());
            conditions.push(format!("pl.product_id = ?{}", values.len()));
        }
        if let Some(min) = filter.min_price {
            values.push(min.into());
            conditions.push(format!("l.price_cents >= ?{}", values.len()));
        }
        if let Some(max) = filter.max_price {
            values.push(max.into());
            conditions.push(format!("l.price_cents <= ?{}", values.len()));
        }
        match filter.band.as_deref() {
            Some("good") => conditions.push("a.deal_score <= 0.7".to_owned()),
            Some("fair") => {
                conditions.push("a.deal_score > 0.7 AND a.deal_score <= 0.9".to_owned());
            }
            Some("high") => conditions.push("a.deal_score > 0.9".to_owned()),
            _ => {}
        }
        if let Some(source) = filter.source.as_deref().filter(|value| !value.is_empty()) {
            values.push(source.to_owned().into());
            conditions.push(format!("l.source = ?{}", values.len()));
        }
        let where_sql = conditions.join(" AND ");
        let base = format!(
            "FROM listings l \
             LEFT JOIN product_listings pl ON pl.listing_id = l.id \
             LEFT JOIN products p ON p.id = pl.product_id \
             LEFT JOIN listing_analyses a ON a.listing_id = l.id \
             WHERE {where_sql}"
        );
        let total = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                format!("SELECT count(*) {base}"),
                values.clone(),
            ))
            .await?
            .map_or(0, |row| row.try_get_by_index::<i64>(0).unwrap_or(0));
        let mut page_values = values;
        page_values.push(filter.per_page.into());
        page_values.push(((filter.page - 1).max(0) * filter.per_page).into());
        let sql = format!(
            "SELECT l.id, l.title, l.url, l.price_cents, l.location_name, l.category_name, \
                    p.name, a.deal_score, l.last_seen, \
                    (SELECT i.url FROM listing_images i WHERE i.listing_id = l.id ORDER BY i.position LIMIT 1), l.source \
             {base} ORDER BY l.last_seen DESC LIMIT ?{} OFFSET ?{}",
            page_values.len() - 1,
            page_values.len()
        );
        let rows = self
            .database
            .query_all(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                sql,
                page_values,
            ))
            .await?;
        let items = rows
            .into_iter()
            .map(|row| {
                Ok(ListingBrowseRow {
                    id: row.try_get_by_index(0)?,
                    title: row.try_get_by_index(1)?,
                    url: row.try_get_by_index(2)?,
                    price_cents: row.try_get_by_index(3)?,
                    location: row.try_get_by_index(4)?,
                    category_name: row.try_get_by_index(5)?,
                    product_name: row.try_get_by_index(6)?,
                    deal_score: row.try_get_by_index(7)?,
                    last_seen: row.try_get_by_index(8)?,
                    image: row.try_get_by_index(9)?,
                    source: row.try_get_by_index(10)?,
                })
            })
            .collect::<Result<_, AppError>>()?;
        Ok((items, total))
    }

    /// Saved searches with their latest run.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn searches(&self) -> Result<Vec<SearchRow>, AppError> {
        let rows = self
            .database
            .query_all(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT s.id, s.name, s.query, s.interval_seconds, s.enabled, \
                        (SELECT max(started_at) FROM crawl_runs r WHERE r.search_id = s.id), \
                        (SELECT max(finished_at) FROM crawl_runs r WHERE r.search_id = s.id), s.source \
                 FROM searches s ORDER BY s.enabled DESC, s.created_at DESC"
                    .to_owned(),
            ))
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(SearchRow {
                    id: row.try_get_by_index(0)?,
                    name: row.try_get_by_index(1)?,
                    query: row.try_get_by_index(2)?,
                    interval_seconds: row.try_get_by_index(3)?,
                    enabled: row.try_get_by_index::<i64>(4)? == 1,
                    last_run: row.try_get_by_index(5)?,
                    last_finished: row.try_get_by_index(6)?,
                    source: row.try_get_by_index(7)?,
                })
            })
            .collect()
    }

    /// Flips one saved search and returns the new state.
    ///
    /// # Errors
    ///
    /// Returns not-found when the id is unknown.
    pub async fn toggle_search(&self, id: &str) -> Result<bool, AppError> {
        let updated = self
            .database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "UPDATE searches SET enabled = 1 - enabled WHERE id = ?1",
                [id.into()],
            ))
            .await?;
        if updated.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("search {id}")));
        }
        let row = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT enabled FROM searches WHERE id = ?1",
                [id.into()],
            ))
            .await?
            .ok_or_else(|| AppError::NotFound(format!("search {id}")))?;
        Ok(row.try_get_by_index::<i64>(0)? == 1)
    }

    /// Inserts a saved search and answers its id.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the insert fails.
    pub async fn create_search(
        &self,
        name: &str,
        query: &str,
        interval_seconds: i64,
        source: &str,
    ) -> Result<String, AppError> {
        let id = Uuid::now_v7().to_string();
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT INTO searches (id, name, query, interval_seconds, enabled, created_at, source) \
                 VALUES (?1, ?2, ?3, ?4, 1, datetime('now'), ?5)",
                vec![
                    id.clone().into(),
                    name.to_owned().into(),
                    query.to_owned().into(),
                    interval_seconds.clamp(60, 86_400).into(),
                    source.to_owned().into(),
                ],
            ))
            .await?;
        Ok(id)
    }

    /// Keywords of one saved search.
    ///
    /// # Errors
    ///
    /// Returns not-found when the id is unknown.
    pub async fn search_query(&self, id: &str) -> Result<String, AppError> {
        Ok(self.search_target(id).await?.0)
    }

    /// Keywords and source of one saved search.
    ///
    /// # Errors
    ///
    /// Returns not-found when the id is unknown.
    pub async fn search_target(&self, id: &str) -> Result<(String, String), AppError> {
        let row = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT query, source FROM searches WHERE id = ?1",
                [id.into()],
            ))
            .await?
            .ok_or_else(|| AppError::NotFound(format!("search {id}")))?;
        Ok((row.try_get_by_index(0)?, row.try_get_by_index(1)?))
    }

    /// Notification rows, newest first.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn notifications(
        &self,
        limit: i64,
        kind: Option<&str>,
        unread_only: Option<bool>,
    ) -> Result<Vec<NotificationRow>, AppError> {
        let mut sql = "SELECT id, kind, product_id, title, body, created_at, sent_at, read_at \
                       FROM notifications WHERE 1 = 1"
            .to_owned();
        let mut values: Vec<sea_orm::Value> = Vec::new();
        if let Some(kind) = kind {
            values.push(kind.to_owned().into());
            sql.push_str(&format!(" AND kind = ?{}", values.len()));
        }
        if unread_only == Some(true) {
            sql.push_str(" AND read_at IS NULL");
        }
        values.push(limit.clamp(1, 200).into());
        sql.push_str(&format!(
            " ORDER BY created_at DESC LIMIT ?{}",
            values.len()
        ));
        let rows = self
            .database
            .query_all(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                sql,
                values,
            ))
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(NotificationRow {
                    id: row.try_get_by_index(0)?,
                    kind: row.try_get_by_index(1)?,
                    product_id: row.try_get_by_index(2)?,
                    title: row.try_get_by_index(3)?,
                    body: row.try_get_by_index(4)?,
                    created_at: row.try_get_by_index(5)?,
                    sent_at: row.try_get_by_index(6)?,
                    read_at: row.try_get_by_index(7)?,
                })
            })
            .collect()
    }

    /// Marks one notification read.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the update fails.
    pub async fn mark_read(&self, id: &str) -> Result<(), AppError> {
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "UPDATE notifications SET read_at = COALESCE(read_at, datetime('now')) WHERE id = ?1",
                [id.into()],
            ))
            .await?;
        Ok(())
    }

    /// Marks every unread notification read.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the update fails.
    pub async fn mark_all_read(&self) -> Result<u64, AppError> {
        let updated = self
            .database
            .execute(Statement::from_string(
                DbBackend::Sqlite,
                "UPDATE notifications SET read_at = datetime('now') WHERE read_at IS NULL"
                    .to_owned(),
            ))
            .await?;
        Ok(updated.rows_affected())
    }
}

/// One configured Shopify-backed store.
#[derive(Debug, Clone, Serialize)]
pub struct ShopifyStoreRow {
    /// Row id.
    pub id: String,
    /// Shop host, e.g. `www.ugmonk.com`.
    pub domain: String,
    /// Display name.
    pub name: Option<String>,
    /// Whether the scheduler syncs it.
    pub enabled: bool,
    /// Seconds between catalog syncs.
    pub interval_seconds: i64,
    /// Last successful or attempted sync, ISO-8601.
    pub last_synced_at: Option<String>,
}

impl Repo<'_> {
    /// Lists configured Shopify stores.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn shopify_stores(&self) -> Result<Vec<ShopifyStoreRow>, AppError> {
        let rows = self
            .database
            .query_all(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT id, domain, name, enabled, interval_seconds, last_synced_at \
                 FROM shopify_stores ORDER BY enabled DESC, domain"
                    .to_owned(),
            ))
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(ShopifyStoreRow {
                    id: row.try_get_by_index(0)?,
                    domain: row.try_get_by_index(1)?,
                    name: row.try_get_by_index(2)?,
                    enabled: row.try_get_by_index::<i64>(3)? == 1,
                    interval_seconds: row.try_get_by_index(4)?,
                    last_synced_at: row.try_get_by_index(5)?,
                })
            })
            .collect()
    }

    /// Finds one Shopify store by id.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the query fails.
    pub async fn shopify_store(&self, id: &str) -> Result<Option<ShopifyStoreRow>, AppError> {
        let row = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT id, domain, name, enabled, interval_seconds, last_synced_at \
                 FROM shopify_stores WHERE id = ?1",
                [id.into()],
            ))
            .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        Ok(Some(ShopifyStoreRow {
            id: row.try_get_by_index(0)?,
            domain: row.try_get_by_index(1)?,
            name: row.try_get_by_index(2)?,
            enabled: row.try_get_by_index::<i64>(3)? == 1,
            interval_seconds: row.try_get_by_index(4)?,
            last_synced_at: row.try_get_by_index(5)?,
        }))
    }

    /// Adds a Shopify store, or re-enables it when the domain already exists.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the write fails.
    pub async fn create_shopify_store(
        &self,
        domain: &str,
        name: Option<&str>,
        interval_seconds: i64,
    ) -> Result<String, AppError> {
        if let Some(row) = self
            .database
            .query_one(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "SELECT id FROM shopify_stores WHERE domain = ?1",
                [domain.into()],
            ))
            .await?
        {
            let id: String = row.try_get_by_index(0)?;
            self.database
                .execute(Statement::from_sql_and_values(
                    DbBackend::Sqlite,
                    "UPDATE shopify_stores SET enabled = 1, name = COALESCE(?2, name), interval_seconds = ?3 WHERE id = ?1",
                    vec![
                        id.clone().into(),
                        name.map(str::to_owned).into(),
                        interval_seconds.clamp(300, 86_400).into(),
                    ],
                ))
                .await?;
            return Ok(id);
        }
        let id = Uuid::now_v7().to_string();
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "INSERT INTO shopify_stores (id, domain, name, enabled, interval_seconds, created_at) \
                 VALUES (?1, ?2, ?3, 1, ?4, ?5)",
                vec![
                    id.clone().into(),
                    domain.to_owned().into(),
                    name.map(str::to_owned).into(),
                    interval_seconds.clamp(300, 86_400).into(),
                    Utc::now().to_rfc3339().into(),
                ],
            ))
            .await?;
        Ok(id)
    }

    /// Seeds stores from configuration; existing domains stay untouched.
    ///
    /// # Errors
    ///
    /// Returns a storage error when an insert fails.
    pub async fn seed_shopify_stores(&self, domains: &[String]) -> Result<(), AppError> {
        for domain in domains {
            self.database
                .execute(Statement::from_sql_and_values(
                    DbBackend::Sqlite,
                    "INSERT OR IGNORE INTO shopify_stores (id, domain, name, enabled, interval_seconds, created_at) \
                     VALUES (?1, ?2, ?3, 1, 3600, ?4)",
                    vec![
                        Uuid::now_v7().to_string().into(),
                        domain.clone().into(),
                        domain.clone().into(),
                        Utc::now().to_rfc3339().into(),
                    ],
                ))
                .await?;
        }
        Ok(())
    }

    /// Flips one Shopify store on or off.
    ///
    /// # Errors
    ///
    /// Returns not-found when the id is unknown.
    pub async fn toggle_shopify_store(&self, id: &str) -> Result<bool, AppError> {
        let updated = self
            .database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "UPDATE shopify_stores SET enabled = 1 - enabled WHERE id = ?1",
                [id.into()],
            ))
            .await?;
        if updated.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("store {id}")));
        }
        self.shopify_store(id)
            .await?
            .map(|store| store.enabled)
            .ok_or_else(|| AppError::NotFound(format!("store {id}")))
    }

    /// Removes one Shopify store.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the delete fails.
    pub async fn remove_shopify_store(&self, id: &str) -> Result<(), AppError> {
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "DELETE FROM shopify_stores WHERE id = ?1",
                [id.into()],
            ))
            .await?;
        Ok(())
    }

    /// Records the sync time of one Shopify store.
    ///
    /// # Errors
    ///
    /// Returns a storage error when the update fails.
    pub async fn touch_shopify_store(&self, id: &str) -> Result<(), AppError> {
        self.database
            .execute(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                "UPDATE shopify_stores SET last_synced_at = ?2 WHERE id = ?1",
                vec![id.into(), Utc::now().to_rfc3339().into()],
            ))
            .await?;
        Ok(())
    }
}

const UPSERT_LISTING_SQL: &str = "\
INSERT INTO listings (
    id, title, description, url, price_cents, currency, negotiable, category_id, category_name,
    location_name, postal_code, seller_name, seller_type, posted_at, first_seen, last_seen,
    status, image_count, views, raw_json, source
) VALUES (
    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9,
    ?10, ?11, ?12, ?13, ?14, ?15, ?16,
    'active', ?17, ?18, ?19, ?20
)
ON CONFLICT (id) DO UPDATE SET
    title = excluded.title,
    description = excluded.description,
    price_cents = excluded.price_cents,
    negotiable = excluded.negotiable,
    category_id = excluded.category_id,
    category_name = excluded.category_name,
    location_name = excluded.location_name,
    postal_code = excluded.postal_code,
    seller_name = excluded.seller_name,
    seller_type = excluded.seller_type,
    posted_at = excluded.posted_at,
    last_seen = excluded.last_seen,
    status = 'active',
    image_count = excluded.image_count,
    views = excluded.views,
    raw_json = excluded.raw_json,
    source = excluded.source";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scrape::model::Seller;

    async fn database() -> (DatabaseConnection, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("temp dir");
        let url = format!("sqlite://{}/repo.db?mode=rwc", dir.path().display());
        let database = crate::db::connect(&url).await.expect("database");
        (database, dir)
    }

    fn detail(id: &str, price: i64) -> ListingDetail {
        ListingDetail {
            id: id.to_owned(),
            title: "Sony TV".to_owned(),
            url: format!("https://www.kleinanzeigen.de/s-anzeige/x/{id}-175-3433"),
            description: Some("gut".to_owned()),
            price_cents: Some(price),
            price_text: None,
            negotiable: false,
            category_id: Some("175".to_owned()),
            category_name: Some("TV".to_owned()),
            images: vec!["https://img/1".to_owned()],
            attributes: Vec::new(),
            seller: Seller::default(),
            location: Some("13595 Spandau".to_owned()),
            postal_code: Some("13595".to_owned()),
            posted_at: None,
            views: None,
        }
    }

    #[tokio::test]
    async fn upserts_listings_and_reports_price_changes() {
        let (database, _dir) = database().await;
        let repo = Repo::new(&database);
        let first = repo
            .upsert_listing(&detail("1", 10_000))
            .await
            .expect("first");
        assert!(first.inserted);
        assert!(!first.price_changed);
        let second = repo
            .upsert_listing(&detail("1", 9_000))
            .await
            .expect("second");
        assert!(!second.inserted);
        assert!(second.price_changed);
        assert_eq!(second.previous_price, Some(10_000));
        assert_eq!(repo.recent(10).await.expect("recent").len(), 1);
    }

    #[tokio::test]
    async fn products_are_unique_by_name() {
        let (database, _dir) = database().await;
        let repo = Repo::new(&database);
        repo.upsert_listing(&detail("1", 10_000))
            .await
            .expect("listing");
        let a = repo
            .ensure_product("Sony XM4", "audio", None)
            .await
            .expect("a");
        let b = repo
            .ensure_product("Sony XM4", "audio", None)
            .await
            .expect("b");
        assert_eq!(a, b);
        repo.link(&a, "1", 0.9, "test").await.expect("link");
        repo.record_price(&a, "1", 10_000).await.expect("price");
        assert_eq!(repo.history(&a).await.expect("history").len(), 1);
        let products = repo.products(10).await.expect("products");
        assert_eq!(products.len(), 1);
        assert_eq!(products[0].listings, 1);
    }
}
