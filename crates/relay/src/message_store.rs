use contracts::MessageEnvelope;
use errors::AppError;

use crate::LeasedMessage;

/// Storage port for the encrypted message relay.
///
/// `ciphertext` is opaque. Implementations may log message ids and models, never ciphertext.
#[async_trait::async_trait]
pub trait MessageStore: Send + Sync {
    /// Stores one envelope.
    async fn append(&self, envelope: MessageEnvelope) -> Result<(), AppError>;

    /// Leases up to `limit` available messages for `model` to `worker_id`.
    async fn claim(
        &self,
        model: &str,
        worker_id: &str,
        limit: usize,
        lease_seconds: i64,
    ) -> Result<Vec<LeasedMessage>, AppError>;

    /// Drops a message. The lease token must match and the lease must still be live.
    async fn ack(&self, message_id: &str, lease_token: &str) -> Result<bool, AppError>;

    /// Returns a message to the queue with one more attempt recorded.
    async fn nack(
        &self,
        message_id: &str,
        lease_token: &str,
        error: &str,
    ) -> Result<bool, AppError>;

    /// Extends a live lease.
    async fn renew(
        &self,
        message_id: &str,
        lease_token: &str,
        lease_seconds: i64,
    ) -> Result<bool, AppError>;

    /// Number of stored, unacknowledged messages for a model.
    async fn count(&self, model: &str) -> Result<usize, AppError>;
}
