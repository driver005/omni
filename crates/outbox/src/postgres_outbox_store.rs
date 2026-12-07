use errors::AppError;
use sea_orm::ConnectionTrait;
use sea_orm::DatabaseConnection;
use sea_orm::DbBackend;
use sea_orm::DbErr;
use sea_orm::QueryResult;
use sea_orm::Statement;
use sea_orm::Value;
use sea_orm::sea_query::ArrayType;
use uuid::Uuid;

use crate::{OutboxEvent, OutboxStore};

/// Appends one row, doing nothing when the id is already present.
const APPEND_SQL: &str = "\
INSERT INTO outbox (id, topic, payload_ciphertext, created_at)
VALUES ($1, $2, $3, $4)
ON CONFLICT (id) DO NOTHING";

/// Reads undispatched rows in append order.
const PENDING_SQL: &str = "\
SELECT id, topic, payload_ciphertext, created_at
FROM outbox
WHERE dispatched_at IS NULL
ORDER BY created_at
LIMIT $1";

/// Stamps every listed row, returning the number of rows matched.
const MARK_DISPATCHED_SQL: &str = "\
UPDATE outbox
SET dispatched_at = now()
WHERE id = ANY($1)";

/// PostgreSQL-backed [`OutboxStore`].
///
/// The table stores only the topic, the opaque ciphertext and the creation time, so a row
/// read back carries an empty aggregate id: the schema has no column for it and the payload
/// remains opaque here. Ordering is `created_at`; ties fall back to whatever order PostgreSQL
/// returns, which is why writers should keep timestamps monotonic.
///
/// A normal dependency on the `database` crate is impossible: `database` depends on
/// `orchestrator`, which depends on this crate. The store therefore receives the SeaORM
/// connection from the wiring layer at construction time and owns no connection of its own.
#[derive(Debug, Clone)]
pub struct PostgresOutboxStore {
    connection: DatabaseConnection,
}

impl PostgresOutboxStore {
    /// Wraps a connection provided by the wiring layer.
    #[must_use]
    pub fn new(connection: DatabaseConnection) -> Self {
        Self { connection }
    }

    /// The wrapped connection.
    #[must_use]
    pub fn connection(&self) -> &DatabaseConnection {
        &self.connection
    }

    /// Marks several events delivered in one statement, returning how many rows matched.
    ///
    /// Used by the dispatcher so a whole batch costs a single round trip. Ids that do not
    /// exist are simply not counted.
    pub async fn mark_dispatched_batch(&self, event_ids: &[Uuid]) -> Result<u64, AppError> {
        if event_ids.is_empty() {
            return Ok(0);
        }
        let ids = Value::Array(
            ArrayType::Uuid,
            Some(Box::new(
                event_ids
                    .iter()
                    .map(|id| (*id).into())
                    .collect(),
            )),
        );
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            MARK_DISPATCHED_SQL,
            vec![ids],
        );
        let result = self
            .connection
            .execute(statement)
            .await
            .map_err(Self::error)?;
        Ok(result.rows_affected())
    }

    /// The SQL used to append an event, exposed for tests.
    #[must_use]
    pub fn append_sql() -> &'static str {
        APPEND_SQL
    }

    /// The SQL used to read pending events, exposed for tests.
    #[must_use]
    pub fn pending_sql() -> &'static str {
        PENDING_SQL
    }

    /// The SQL used to mark events dispatched, exposed for tests.
    #[must_use]
    pub fn mark_dispatched_sql() -> &'static str {
        MARK_DISPATCHED_SQL
    }

    fn error(error: DbErr) -> AppError {
        AppError::Storage(error.to_string())
    }

    fn parse_id(&self, value: &str) -> Result<Uuid, AppError> {
        Uuid::parse_str(value)
            .map_err(|_| AppError::bad_request(format!("invalid outbox event id: {value}")))
    }

    fn to_event(&self, row: &QueryResult) -> Result<OutboxEvent, AppError> {
        let id: Uuid = row
            .try_get_by_index(0)
            .map_err(Self::error)?;
        let topic: String = row
            .try_get_by_index(1)
            .map_err(Self::error)?;
        let payload: String = row
            .try_get_by_index(2)
            .map_err(Self::error)?;
        let created_at = row
            .try_get_by_index(3)
            .map_err(Self::error)?;
        Ok(OutboxEvent::new(
            id.to_string(),
            topic,
            payload,
            String::new(),
            created_at,
        ))
    }
}

#[async_trait::async_trait]
impl OutboxStore for PostgresOutboxStore {
    async fn append(&self, event: &OutboxEvent) -> Result<(), AppError> {
        let id = self.parse_id(event.event_id())?;
        let values: Vec<Value> = vec![
            id.into(),
            event.event_type().to_owned().into(),
            event.payload().to_owned().into(),
            event.created_at().into(),
        ];
        let statement = Statement::from_sql_and_values(DbBackend::Postgres, APPEND_SQL, values);
        self.connection
            .execute(statement)
            .await
            .map(|_| ())
            .map_err(Self::error)
    }

    async fn pending(&self, limit: usize) -> Result<Vec<OutboxEvent>, AppError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            PENDING_SQL,
            vec![limit.into()],
        );
        let rows = self
            .connection
            .query_all(statement)
            .await
            .map_err(Self::error)?;
        rows.iter()
            .map(|row| self.to_event(row))
            .collect::<Result<Vec<_>, _>>()
    }

    async fn mark_dispatched(&self, event_id: &str) -> Result<bool, AppError> {
        let id = self.parse_id(event_id)?;
        let marked = self.mark_dispatched_batch(&[id]).await?;
        Ok(marked > 0)
    }

    async fn mark_dispatched_many(&self, event_ids: &[String]) -> Result<u64, AppError> {
        let mut ids = Vec::with_capacity(event_ids.len());
        for event_id in event_ids {
            ids.push(self.parse_id(event_id)?);
        }
        self.mark_dispatched_batch(&ids).await
    }
}

#[cfg(test)]
mod tests {
    use super::APPEND_SQL;
    use super::MARK_DISPATCHED_SQL;
    use super::PENDING_SQL;
    use super::PostgresOutboxStore;

    #[test]
    fn append_targets_the_outbox_columns_and_is_idempotent() {
        for column in ["id", "topic", "payload_ciphertext", "created_at"] {
            assert!(APPEND_SQL.contains(column), "missing {column}");
        }
        assert!(APPEND_SQL.contains("ON CONFLICT (id) DO NOTHING"));
        assert!(!APPEND_SQL.contains("aggregate_id"));
        assert!(!APPEND_SQL.contains("dispatched_at"));
    }

    #[test]
    fn pending_only_reads_undispatched_rows_in_created_order() {
        assert!(PENDING_SQL.contains("WHERE dispatched_at IS NULL"));
        assert!(PENDING_SQL.contains("ORDER BY created_at"));
        assert!(PENDING_SQL.contains("LIMIT $1"));
        assert!(PENDING_SQL.contains("payload_ciphertext"));
    }

    #[test]
    fn mark_dispatched_stamps_ids_and_returns_affected_rows() {
        assert!(MARK_DISPATCHED_SQL.contains("SET dispatched_at = now()"));
        assert!(MARK_DISPATCHED_SQL.contains("WHERE id = ANY($1)"));
    }

    #[test]
    fn sql_accessors_expose_the_same_constants() {
        assert_eq!(PostgresOutboxStore::append_sql(), APPEND_SQL);
        assert_eq!(PostgresOutboxStore::pending_sql(), PENDING_SQL);
        assert_eq!(
            PostgresOutboxStore::mark_dispatched_sql(),
            MARK_DISPATCHED_SQL
        );
    }
}
