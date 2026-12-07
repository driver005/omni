use chrono::{DateTime, Utc};
use errors::AppError;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, DbErr, QueryResult, Statement, Value};
use serde_json::Value as Json;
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
    connection: DatabaseConnection,
}

impl PostgresHistoryStore {
    /// Wraps a SeaORM connection provided by the wiring layer.
    #[must_use]
    pub fn new(connection: DatabaseConnection) -> Self {
        Self { connection }
    }

    /// The wrapped connection.
    #[must_use]
    pub fn connection(&self) -> &DatabaseConnection {
        &self.connection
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

    fn error(error: DbErr) -> AppError {
        AppError::Storage(error.to_string())
    }

    fn row_to_event(row: &QueryResult) -> Result<ExecutionEvent, AppError> {
        let id: Uuid = row
            .try_get_by_index(0)
            .map_err(Self::error)?;
        let execution_id: Uuid = row
            .try_get_by_index(1)
            .map_err(Self::error)?;
        let sequence: i64 = row
            .try_get_by_index(2)
            .map_err(Self::error)?;
        let kind_text: String = row
            .try_get_by_index(3)
            .map_err(Self::error)?;
        let kind = EventKind::parse(&kind_text).ok_or_else(|| {
            AppError::Storage(format!(
                "unknown execution event kind in storage: {kind_text}"
            ))
        })?;
        let payload: Json = row
            .try_get_by_index(4)
            .map_err(Self::error)?;
        let created_at: DateTime<Utc> = row
            .try_get_by_index(5)
            .map_err(Self::error)?;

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
        let values: Vec<Value> = vec![
            event.id().into(),
            event.execution_id().into(),
            event.sequence().into(),
            event.kind().as_str().to_owned().into(),
            event.payload().clone().into(),
            event.created_at().into(),
        ];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, APPEND_SQL, values);
        let result = self
            .connection
            .execute(statement)
            .await
            .map_err(Self::error)?;

        if result.rows_affected() == 0 {
            return Err(AppError::conflict(format!(
                "execution event sequence {} already exists",
                event.sequence()
            )));
        }
        Ok(())
    }

    async fn read(&self, execution_id: Uuid) -> Result<Vec<ExecutionEvent>, AppError> {
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            READ_SQL,
            vec![execution_id.into()],
        );
        let rows = self
            .connection
            .query_all(statement)
            .await
            .map_err(Self::error)?;

        rows.iter().map(Self::row_to_event).collect()
    }

    async fn latest_sequence(&self, execution_id: Uuid) -> Result<i64, AppError> {
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            LATEST_SQL,
            vec![execution_id.into()],
        );
        let row = self
            .connection
            .query_one(statement)
            .await
            .map_err(Self::error)?
            .ok_or_else(|| AppError::Storage("latest sequence returned no row".to_owned()))?;
        row.try_get_by_index::<i64>(0)
            .map_err(Self::error)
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
    #[ignore = "requires APP_DATABASE_URL and a live PostgreSQL database"]
    async fn appends_and_reads_back_two_events() {
        use sea_orm::ConnectionTrait;

        let Ok(url) = std::env::var("APP_DATABASE_URL") else {
            eprintln!("skipping: APP_DATABASE_URL is not set");
            return;
        };
        let admin = sea_orm::Database::connect(url.as_str()).await.expect("admin connect");
        let schema = format!("durable_scratch_{}", uuid::Uuid::now_v7().simple());
        admin
            .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
            .await
            .expect("scratch schema created");
        let separator = if url.contains('?') { '&' } else { '?' };
        let scoped = format!("{url}{separator}options[search_path]={schema}");
        let connection = sea_orm::Database::connect(scoped.as_str())
            .await
            .expect("scratch connect");
        migrations::Migrator::apply(&connection)
            .await
            .expect("migrations apply");

        let store = PostgresHistoryStore::new(connection);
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

        admin
            .execute_unprepared(&format!("DROP SCHEMA \"{schema}\" CASCADE"))
            .await
            .expect("scratch schema dropped");
    }
}
