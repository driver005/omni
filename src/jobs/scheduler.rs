use std::time::Duration;

use sea_orm::{ConnectionTrait, DbBackend, Statement};

use crate::db::repo::Repo;
use crate::error::AppError;
use crate::state::AppState;

use super::crawl::{run_external_search, run_keyword_search, run_shopify_sync, SearchContext};
use super::notify::NotificationDispatcher;

/// Periodic driver: runs due searches, then flushes notifications.
///
/// A search is due when it never ran or when `interval_seconds` have passed since its last run.
/// The loop never aborts a pass: failures are logged and the next search or tick continues.
pub struct Scheduler {
    state: AppState,
}

impl Scheduler {
    /// Wraps the shared state.
    #[must_use]
    pub fn new(state: AppState) -> Self {
        Self { state }
    }

    /// Runs until the process exits.
    pub async fn run(self) {
        let dispatcher = NotificationDispatcher::new(self.state.config().notifications().clone());
        loop {
            tokio::time::sleep(Duration::from_secs(30)).await;
            match self.tick(&dispatcher).await {
                Ok(ran) => {
                    if ran > 0 {
                        tracing::info!(searches = ran, "scheduled crawl pass finished");
                    }
                }
                Err(error) => tracing::warn!(%error, "scheduled crawl pass failed"),
            }
        }
    }

    async fn tick(&self, dispatcher: &NotificationDispatcher) -> Result<usize, AppError> {
        let searches = self.state.database()
            .query_all(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT s.id, s.query, s.source FROM searches s \
                 LEFT JOIN (SELECT search_id, max(started_at) AS last FROM crawl_runs GROUP BY search_id) r \
                   ON r.search_id = s.id \
                 WHERE s.enabled = 1 \
                   AND (r.last IS NULL OR datetime(r.last, '+' || s.interval_seconds || ' seconds') <= datetime('now')) \
                 ORDER BY s.created_at LIMIT 5"
                    .to_owned(),
            ))
            .await?;
        let mut ran = 0;
        for row in searches {
            let id: String = row.try_get_by_index(0)?;
            let query: String = row.try_get_by_index(1)?;
            let source: String = row.try_get_by_index(2)?;
            let outcome = if source == "kleinanzeigen" {
                run_keyword_search(
                    self.state.database(),
                    self.state.scraper(),
                    self.state.analyst().as_ref(),
                    &query,
                    1,
                    Some(&id),
                )
                .await
            } else {
                let context = SearchContext {
                    client: self.state.scraper(),
                    analyst: self.state.analyst().as_ref(),
                    config: self.state.config().sources(),
                };
                run_external_search(
                    self.state.database(),
                    &context,
                    &source,
                    &query,
                    1,
                    Some(&id),
                )
                .await
            };
            match outcome {
                Ok(report) => {
                    ran += 1;
                    tracing::info!(search_id = %id, source = %source, fetched = report.fetched, inserted = report.inserted, "search crawled");
                }
                Err(error) => {
                    tracing::warn!(search_id = %id, source = %source, %error, "search crawl failed")
                }
            }
        }
        ran += self.sync_stores().await;

        if let Err(error) = dispatcher.flush(self.state.database()).await {
            tracing::warn!(%error, "notification flush failed");
        }
        Ok(ran)
    }

    async fn sync_stores(&self) -> usize {
        let repo = Repo::new(self.state.database());
        let due_ids = match self
            .state
            .database()
            .query_all(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT id FROM shopify_stores \
                 WHERE enabled = 1 \
                   AND (last_synced_at IS NULL OR datetime(last_synced_at, '+' || interval_seconds || ' seconds') <= datetime('now')) \
                 ORDER BY last_synced_at LIMIT 5"
                    .to_owned(),
            ))
            .await
        {
            Ok(rows) => rows,
            Err(error) => {
                tracing::warn!(%error, "shopify due query failed");
                return 0;
            }
        };
        let mut synced = 0;
        for row in due_ids {
            let Ok(id) = row.try_get_by_index::<String>(0) else {
                continue;
            };
            let Ok(Some(store)) = repo.shopify_store(&id).await else {
                continue;
            };
            let outcome = run_shopify_sync(
                self.state.database(),
                self.state.scraper(),
                self.state.analyst().as_ref(),
                &store,
                self.state.config().sources().shopify_max_pages(),
            )
            .await;
            if let Err(error) = repo.touch_shopify_store(&id).await {
                tracing::warn!(store = %store.domain, %error, "shopify touch failed");
            }
            match outcome {
                Ok(report) => {
                    synced += 1;
                    tracing::info!(store = %store.domain, fetched = report.fetched, inserted = report.inserted, errors = report.errors.len(), "shopify store synced");
                }
                Err(error) => tracing::warn!(store = %store.domain, %error, "shopify sync failed"),
            }
        }
        synced
    }
}
