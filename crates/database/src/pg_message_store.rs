use async_trait::async_trait;
use contracts::MessageEnvelope;
use errors::AppError;
use sea_orm::ConnectionTrait;
use sea_orm::DatabaseConnection;
use sea_orm::DbBackend;
use sea_orm::DbErr;
use sea_orm::QueryResult;
use sea_orm::Statement;
use sea_orm::Value;
use uuid::Uuid;

use crate::database::Database;
use crate::id_parser::IdParser;
use crate::message_store::MessageStore;
use crate::sea_error_map::SeaErrorMap;

const INSERT_MESSAGE_SQL: &str = "\
INSERT INTO messages (id, recipient_key_id, model, payload_ciphertext, attempt, created_at)
VALUES ($1, $2, $3, $4, 0, $5)";

const CLAIM_MESSAGE_SQL: &str = "\
UPDATE messages
SET lease_until = now() + ($2 * INTERVAL '1 second'),
    attempt = attempt + 1,
    delivered_at = COALESCE(delivered_at, now())
WHERE id IN (
    SELECT id FROM messages
    WHERE recipient_key_id = $1
      AND acked_at IS NULL
      AND (lease_until IS NULL OR lease_until < now())
    ORDER BY created_at
    FOR UPDATE SKIP LOCKED
    LIMIT $3
)
RETURNING id, recipient_key_id, model, payload_ciphertext, attempt, lease_until,
          created_at, delivered_at, acked_at";

const ACK_MESSAGE_SQL: &str =
    "UPDATE messages SET acked_at = now(), lease_until = NULL WHERE id = $1";

const NACK_MESSAGE_SQL: &str =
    "UPDATE messages SET lease_until = NULL WHERE id = $1 AND acked_at IS NULL";

const RENEW_MESSAGE_SQL: &str = "\
UPDATE messages
SET lease_until = now() + ($2 * INTERVAL '1 second')
WHERE id = $1 AND acked_at IS NULL";

/// PostgreSQL-backed [`MessageStore`].
#[derive(Debug, Clone)]
pub struct PgMessageStore {
    database: Database,
}

impl PgMessageStore {
    /// Wraps a database handle.
    #[must_use]
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    /// The wrapped handle.
    #[must_use]
    pub fn database(&self) -> &Database {
        &self.database
    }

    fn connection(&self) -> &DatabaseConnection {
        self.database.connection()
    }

    fn error(&self, error: DbErr) -> AppError {
        SeaErrorMap.map(error)
    }

    fn to_envelope(&self, row: &QueryResult) -> Result<MessageEnvelope, AppError> {
        let id: Uuid = row
            .try_get_by_index(0)
            .map_err(|error| self.error(error))?;
        let model: String = row
            .try_get_by_index(2)
            .map_err(|error| self.error(error))?;
        let recipient_key_id: String = row
            .try_get_by_index(1)
            .map_err(|error| self.error(error))?;
        let ciphertext: String = row
            .try_get_by_index(3)
            .map_err(|error| self.error(error))?;
        let created_at = row
            .try_get_by_index(6)
            .map_err(|error| self.error(error))?;
        Ok(MessageEnvelope {
            message_id: id.to_string(),
            model,
            recipient_key_id,
            ciphertext,
            created_at,
        })
    }
}

#[async_trait]
impl MessageStore for PgMessageStore {
    async fn append(&self, envelope: &MessageEnvelope) -> Result<(), AppError> {
        let id = IdParser.uuid(&envelope.message_id)?;
        let values: Vec<Value> = vec![
            id.into(),
            envelope.recipient_key_id.clone().into(),
            envelope.model.clone().into(),
            envelope.ciphertext.clone().into(),
            envelope.created_at.into(),
        ];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, INSERT_MESSAGE_SQL, values);
        self.connection()
            .execute(statement)
            .await
            .map(|_| ())
            .map_err(|error| self.error(error))
    }

    async fn claim(
        &self,
        recipient_key_id: &str,
        lease_seconds: i64,
        limit: i64,
    ) -> Result<Vec<MessageEnvelope>, AppError> {
        if limit <= 0 {
            return Ok(Vec::new());
        }
        let values: Vec<Value> = vec![
            recipient_key_id.to_owned().into(),
            lease_seconds.into(),
            limit.into(),
        ];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, CLAIM_MESSAGE_SQL, values);
        let rows = self
            .connection()
            .query_all(statement)
            .await
            .map_err(|error| self.error(error))?;
        rows.iter()
            .map(|row| self.to_envelope(row))
            .collect::<Result<Vec<_>, _>>()
    }

    async fn ack(&self, message_id: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(message_id)?;
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            ACK_MESSAGE_SQL,
            vec![id.into()],
        );
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("message not found"));
        }
        Ok(())
    }

    async fn nack(&self, message_id: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(message_id)?;
        let statement = Statement::from_sql_and_values(
            DbBackend::Postgres,
            NACK_MESSAGE_SQL,
            vec![id.into()],
        );
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("message not found or already acked"));
        }
        Ok(())
    }

    async fn renew(&self, message_id: &str, lease_seconds: i64) -> Result<bool, AppError> {
        let id = IdParser.uuid(message_id)?;
        let values: Vec<Value> = vec![id.into(), lease_seconds.into()];
        let statement =
            Statement::from_sql_and_values(DbBackend::Postgres, RENEW_MESSAGE_SQL, values);
        let result = self
            .connection()
            .execute(statement)
            .await
            .map_err(|error| self.error(error))?;
        Ok(result.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::CLAIM_MESSAGE_SQL;
    use super::INSERT_MESSAGE_SQL;
    use super::NACK_MESSAGE_SQL;

    #[test]
    fn claim_skips_rows_held_by_other_consumers() {
        assert!(CLAIM_MESSAGE_SQL.contains("FOR UPDATE SKIP LOCKED"));
        assert!(CLAIM_MESSAGE_SQL.contains("recipient_key_id = $1"));
        assert!(CLAIM_MESSAGE_SQL.contains("acked_at IS NULL"));
    }

    #[test]
    fn append_writes_ciphertext_not_plaintext() {
        assert!(INSERT_MESSAGE_SQL.contains("payload_ciphertext"));
        assert!(!INSERT_MESSAGE_SQL.contains("payload "));
    }

    #[test]
    fn nack_never_touches_acked_messages() {
        assert!(NACK_MESSAGE_SQL.contains("acked_at IS NULL"));
        assert!(NACK_MESSAGE_SQL.contains("lease_until = NULL"));
    }
}
