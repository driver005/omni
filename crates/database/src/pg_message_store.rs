use async_trait::async_trait;
use contracts::MessageEnvelope;
use entities::Message;
use errors::AppError;

use crate::database::Database;
use crate::id_parser::IdParser;
use crate::message_store::MessageStore;
use crate::sql_error_map::SqlErrorMap;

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

const ACK_MESSAGE_SQL: &str = "\
UPDATE messages SET acked_at = now(), lease_until = NULL WHERE id = $1";

const NACK_MESSAGE_SQL: &str = "\
UPDATE messages SET lease_until = NULL WHERE id = $1 AND acked_at IS NULL";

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

    fn to_envelope(&self, message: Message) -> MessageEnvelope {
        MessageEnvelope {
            message_id: message.id.to_string(),
            model: message.model,
            recipient_key_id: message.recipient_key_id,
            ciphertext: message.payload_ciphertext,
            created_at: message.created_at,
        }
    }
}

#[async_trait]
impl MessageStore for PgMessageStore {
    async fn append(&self, envelope: &MessageEnvelope) -> Result<(), AppError> {
        let id = IdParser.uuid(&envelope.message_id)?;
        sqlx::query(INSERT_MESSAGE_SQL)
            .bind(id)
            .bind(&envelope.recipient_key_id)
            .bind(&envelope.model)
            .bind(&envelope.ciphertext)
            .bind(envelope.created_at)
            .execute(self.database.pool())
            .await
            .map(|_| ())
            .map_err(|error| SqlErrorMap.map(error))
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
        let messages = sqlx::query_as::<_, Message>(CLAIM_MESSAGE_SQL)
            .bind(recipient_key_id)
            .bind(lease_seconds)
            .bind(limit)
            .fetch_all(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        Ok(messages
            .into_iter()
            .map(|message| self.to_envelope(message))
            .collect())
    }

    async fn ack(&self, message_id: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(message_id)?;
        let result = sqlx::query(ACK_MESSAGE_SQL)
            .bind(id)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("message not found"));
        }
        Ok(())
    }

    async fn nack(&self, message_id: &str) -> Result<(), AppError> {
        let id = IdParser.uuid(message_id)?;
        let result = sqlx::query(NACK_MESSAGE_SQL)
            .bind(id)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
        if result.rows_affected() == 0 {
            return Err(AppError::not_found("message not found or already acked"));
        }
        Ok(())
    }

    async fn renew(&self, message_id: &str, lease_seconds: i64) -> Result<bool, AppError> {
        let id = IdParser.uuid(message_id)?;
        let result = sqlx::query(RENEW_MESSAGE_SQL)
            .bind(id)
            .bind(lease_seconds)
            .execute(self.database.pool())
            .await
            .map_err(|error| SqlErrorMap.map(error))?;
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
