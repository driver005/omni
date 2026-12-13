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
                "SELECT id, title, url, price_cents, location_name, category_name, first_seen, last_seen \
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
                "SELECT l.id, l.title, l.url, l.price_cents, l.location_name, a.deal_score, a.summary \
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

const UPSERT_LISTING_SQL: &str = "\
INSERT INTO listings (
    id, title, description, url, price_cents, currency, negotiable, category_id, category_name,
    location_name, postal_code, seller_name, seller_type, posted_at, first_seen, last_seen,
    status, image_count, views, raw_json
) VALUES (
    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9,
    ?10, ?11, ?12, ?13, ?14, ?15, ?16,
    'active', ?17, ?18, ?19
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
    raw_json = excluded.raw_json";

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
