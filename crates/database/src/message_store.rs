use async_trait::async_trait;
use contracts::MessageEnvelope;
use errors::AppError;

/// Relay port for opaque encrypted messages.
#[async_trait]
pub trait MessageStore: Send + Sync {
    /// Appends one envelope addressed to its recipient key.
    async fn append(&self, envelope: &MessageEnvelope) -> Result<(), AppError>;

    /// Leases unacked messages for `recipient_key_id`, skipping rows others hold.
    async fn claim(
        &self,
        recipient_key_id: &str,
        lease_seconds: i64,
        limit: i64,
    ) -> Result<Vec<MessageEnvelope>, AppError>;

    /// Acknowledges delivery; the message is never handed out again.
    async fn ack(&self, message_id: &str) -> Result<(), AppError>;

    /// Releases a lease so the message can be redelivered.
    async fn nack(&self, message_id: &str) -> Result<(), AppError>;

    /// Extends a lease, returning `false` when the message is gone or acked.
    async fn renew(&self, message_id: &str, lease_seconds: i64) -> Result<bool, AppError>;
}

#[cfg(test)]
mod tests {
    use super::MessageStore;

    #[test]
    fn trait_is_object_safe_for_injection() {
        fn accepts(_: &dyn MessageStore) {}
        let _ = accepts;
    }
}
