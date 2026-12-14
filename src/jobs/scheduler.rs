use std::time::Duration;

use sea_orm::{ConnectionTrait, DbBackend, Statement};

use crate::error::AppError;
use crate::state::AppState;

use super::crawl::run_keyword_search;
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
                "SELECT s.id, s.query FROM searches s \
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
            match run_keyword_search(
                self.state.database(),
                self.state.scraper(),
                self.state.analyst().as_ref(),
                &query,
                1,
                Some(&id),
            )
            .await
            {
                Ok(report) => {
                    ran += 1;
                    tracing::info!(search_id = %id, fetched = report.fetched, inserted = report.inserted, "search crawled");
                }
                Err(error) => tracing::warn!(search_id = %id, %error, "search crawl failed"),
            }
        }
        if let Err(error) = dispatcher.flush(self.state.database()).await {
            tracing::warn!(%error, "notification flush failed");
        }
        Ok(ran)
    }
}
