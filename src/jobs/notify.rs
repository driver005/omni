use sea_orm::{ConnectionTrait, DbBackend, Statement};

use crate::config::NotificationConfig;
use crate::error::AppError;

/// Sends pending notifications to the configured channels.
pub struct NotificationDispatcher {
    config: NotificationConfig,
    client: reqwest::Client,
}

impl NotificationDispatcher {
    /// Builds the dispatcher; no client is used when no channel is configured.
    #[must_use]
    pub fn new(config: NotificationConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    /// Flushes up to twenty unsent notifications.
    ///
    /// # Errors
    ///
    /// Returns an error only when reading or updating the queue fails; per-channel failures are
    /// logged and leave the row pending for the next pass.
    pub async fn flush(&self, database: &sea_orm::DatabaseConnection) -> Result<usize, AppError> {
        if self.config.ntfy_url().is_none()
            && (self.config.telegram_bot_token().is_none()
                || self.config.telegram_chat_id().is_none())
        {
            return Ok(0);
        }
        let rows = database
            .query_all(Statement::from_string(
                DbBackend::Sqlite,
                "SELECT id, title, body FROM notifications WHERE sent_at IS NULL ORDER BY created_at LIMIT 20"
                    .to_owned(),
            ))
            .await?;
        let mut sent = 0;
        for row in rows {
            let id: String = row.try_get_by_index(0)?;
            let title: String = row.try_get_by_index(1)?;
            let body: String = row.try_get_by_index(2)?;
            match self.send(&title, &body).await {
                Ok(()) => {
                    database
                        .execute(Statement::from_sql_and_values(
                            DbBackend::Sqlite,
                            "UPDATE notifications SET sent_at = datetime('now') WHERE id = ?1",
                            [id.into()],
                        ))
                        .await?;
                    sent += 1;
                }
                Err(error) => {
                    tracing::warn!(notification_id = %id, %error, "notification delivery failed")
                }
            }
        }
        Ok(sent)
    }

    async fn send(&self, title: &str, body: &str) -> Result<(), AppError> {
        if let Some(url) = self.config.ntfy_url() {
            let response = self
                .client
                .post(url)
                .header("Title", title)
                .body(body.to_owned())
                .send()
                .await?;
            if !response.status().is_success() {
                return Err(AppError::BadRequest(format!(
                    "ntfy returned {}",
                    response.status()
                )));
            }
        }
        if let (Some(token), Some(chat)) = (
            self.config.telegram_bot_token(),
            self.config.telegram_chat_id(),
        ) {
            let url = format!("https://api.telegram.org/bot{token}/sendMessage");
            let response = self
                .client
                .post(url)
                .form(&[("chat_id", chat), ("text", title)])
                .send()
                .await?;
            if !response.status().is_success() {
                return Err(AppError::BadRequest(format!(
                    "telegram returned {}",
                    response.status()
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::NotificationDispatcher;
    use crate::config::NotificationConfig;

    #[tokio::test]
    async fn unconfigured_dispatcher_is_a_no_op() {
        let dir = tempfile::tempdir().expect("dir");
        let url = format!("sqlite://{}/notify.db?mode=rwc", dir.path().display());
        let database = crate::db::connect(&url).await.expect("database");
        let dispatcher = NotificationDispatcher::new(NotificationConfig::default());
        assert_eq!(
            dispatcher.flush(&database).await.expect("flush"),
            0,
            "no channel means nothing to send"
        );
    }

    #[tokio::test]
    async fn pending_rows_stay_pending_without_a_channel() {
        let dir = tempfile::tempdir().expect("dir");
        let url = format!("sqlite://{}/notify2.db?mode=rwc", dir.path().display());
        let database = crate::db::connect(&url).await.expect("database");
        let repo = crate::db::repo::Repo::new(&database);
        repo.record_notification("new_listing", None, None, "t", "b")
            .await
            .expect("notification");
        let dispatcher = NotificationDispatcher::new(NotificationConfig::default());
        assert_eq!(dispatcher.flush(&database).await.expect("flush"), 0);
        let pending = crate::db::query::scalar_i64(
            &database,
            "SELECT count(*) FROM notifications WHERE sent_at IS NULL",
            Vec::new(),
        )
        .await
        .expect("count");
        assert_eq!(pending, 1);
    }
}
