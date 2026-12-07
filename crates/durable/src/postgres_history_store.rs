use chrono::{DateTime, Utc};
use errors::AppError;
use serde_json::Value;
use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{EventKind, ExecutionEvent, HistoryStore};

/// Appends one event, keeping the first writer for an execution/sequence pair.
const APPEND_SQL: &str = "\
INSERT INTO execution_events (id, execution_id, sequence, kind, payload, created_at)
VALUES ($1, $2, $3, $4, $5, $6)
ON CONFLICT (execution_id, sequence) DO NOTHING";

/// Reads one execution history in sequence order.
const READ_SQL: &str = "\
SELECT id, execution_id, sequence, kind, payload, created_at
FROM execution_events
WHERE execution_id = $1
ORDER BY sequence";

/// Highest sequence for an execution, or zero when the history is empty.
const LATEST_SQL: &str = "\
SELECT COALESCE(MAX(sequence), 0)
FROM execution_events
WHERE execution_id = $1";

/// PostgreSQL-backed [`HistoryStore`] over the `execution_events` table.
///
/// The payload column is stored and read as opaque JSONB. It is never inspected, formatted or
/// logged, and storage errors are mapped without echoing row values.
#[derive(Debug, Clone)]
pub struct PostgresHistoryStore {
    pool: PgPool,
}

impl PostgresHistoryStore {
    /// Wraps a pool borrowed from the application database.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// The wrapped pool.
    #[must_use]
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// The SQL used to append an event, exposed for tests.
    #[must_use]
    pub fn append_sql() -> &'static str {
        APPEND_SQL
    }

    /// The SQL used to read a history, exposed for tests.
    #[must_use]
    pub fn read_sql() -> &'static str {
        READ_SQL
    }

    /// The SQL used to read the latest sequence, exposed for tests.
    #[must_use]
    pub fn latest_sql() -> &'static str {
        LATEST_SQL
    }

    fn row_to_event(row: &PgRow) -> Result<ExecutionEvent, AppError> {
        let id: Uuid = row
            .try_get("id")
            .map_err(|error| AppError::Storage(error.to_string()))?;
        let execution_id: Uuid = row
            .try_get("execution_id")
            .map_err(|error| AppError::Storage(error.to_string()))?;
        let sequence: i64 = row
            .try_get("sequence")
            .map_err(|error| AppError::Storage(error.to_string()))?;
        let kind_text: String = row
            .try_get("kind")
            .map_err(|error| AppError::Storage(error.to_string()))?;
        let kind = EventKind::parse(&kind_text).ok_or_else(|| {
            AppError::Storage(format!(
                "unknown execution event kind in storage: {kind_text}"
            ))
        })?;
        let payload: Value = row
            .try_get("payload")
            .map_err(|error| AppError::Storage(error.to_string()))?;
        let created_at: DateTime<Utc> = row
            .try_get("created_at")
            .map_err(|error| AppError::Storage(error.to_string()))?;

        ExecutionEvent::builder()
            .id(id)
            .execution_id(execution_id)
            .sequence(sequence)
            .kind(kind)
            .payload(payload)
            .created_at(created_at)
            .build()
    }
}

#[async_trait::async_trait]
impl HistoryStore for PostgresHistoryStore {
    async fn append(&self, event: &ExecutionEvent) -> Result<(), AppError> {
        let result = sqlx::query(APPEND_SQL)
            .bind(event.id())
            .bind(event.execution_id())
            .bind(event.sequence())
            .bind(event.kind().as_str())
            .bind(event.payload())
            .bind(event.created_at())
            .execute(&self.pool)
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(AppError::conflict(format!(
                "execution event sequence {} already exists",
                event.sequence()
            )));
        }
        Ok(())
    }

    async fn read(&self, execution_id: Uuid) -> Result<Vec<ExecutionEvent>, AppError> {
        let rows = sqlx::query(READ_SQL)
            .bind(execution_id)
            .fetch_all(&self.pool)
            .await
            .map_err(|error| AppError::Storage(error.to_string()))?;

        rows.iter().map(Self::row_to_event).collect()
    }

    async fn latest_sequence(&self, execution_id: Uuid) -> Result<i64, AppError> {
        sqlx::query_scalar(LATEST_SQL)
            .bind(execution_id)
            .fetch_one(&self.pool)
            .await
            .map_err(|error| AppError::Storage(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use crate::{EventKind, ExecutionEvent, HistoryStore, PostgresHistoryStore};

    #[test]
    fn append_is_idempotent_by_execution_and_sequence() {
        assert!(
            PostgresHistoryStore::append_sql().contains("ON CONFLICT (execution_id, sequence)")
        );
        assert!(PostgresHistoryStore::append_sql().contains("DO NOTHING"));
    }

    #[test]
    fn read_orders_by_sequence() {
        assert!(PostgresHistoryStore::read_sql().contains("ORDER BY sequence"));
        assert!(PostgresHistoryStore::read_sql().contains("WHERE execution_id = $1"));
    }

    #[test]
    fn latest_sequence_defaults_to_zero() {
        assert!(PostgresHistoryStore::latest_sql().contains("COALESCE(MAX(sequence), 0)"));
    }

    #[tokio::test]
    #[ignore = "requires APP_DATABASE_URL"]
    async fn appends_and_reads_back_two_events() {
        let Ok(url) = std::env::var("APP_DATABASE_URL") else {
            eprintln!("skipping: APP_DATABASE_URL is not set");
            return;
        };
        let pool = match sqlx::PgPool::connect(&url).await {
            Ok(pool) => pool,
            Err(error) => {
                eprintln!("skipping: cannot connect to APP_DATABASE_URL: {error}");
                return;
            }
        };

        let table: Option<String> =
            match sqlx::query_scalar("SELECT to_regclass('execution_events')::text")
                .fetch_one(&pool)
                .await
            {
                Ok(table) => table,
                Err(error) => {
                    eprintln!("skipping: cannot check for execution_events: {error}");
                    return;
                }
            };
        if table.is_none() {
            eprintln!(
                "skipping: execution_events is absent; apply the migrations before running this test"
            );
            return;
        }

        let store = PostgresHistoryStore::new(pool);
        let execution_id = uuid::Uuid::now_v7();
        let first = ExecutionEvent::builder()
            .execution_id(execution_id)
            .sequence(1)
            .kind(EventKind::ExecutionStarted)
            .payload(serde_json::json!({ "step": 1 }))
            .build()
            .expect("first event builds");
        let second = ExecutionEvent::builder()
            .execution_id(execution_id)
            .sequence(2)
            .kind(EventKind::TaskScheduled)
            .build()
            .expect("second event builds");

        store.append(&first).await.expect("append first");
        store.append(&second).await.expect("append second");

        let history = store.read(execution_id).await.expect("read history");
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].sequence(), 1);
        assert_eq!(history[0].kind(), EventKind::ExecutionStarted);
        assert_eq!(history[1].sequence(), 2);
        assert_eq!(
            store.latest_sequence(execution_id).await.expect("latest"),
            2
        );
    }
}
