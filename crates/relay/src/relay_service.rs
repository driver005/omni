use std::sync::Arc;

use contracts::MessageEnvelope;
use errors::AppError;

use crate::{LeasedMessage, MessageStore, RelayConfig};

/// Blind relay front end: validates envelope shape and enforces leases.
///
/// The service never inspects ciphertext content. Validation is limited to emptiness and
/// size, both of which are structural properties.
pub struct RelayService {
    store: Arc<dyn MessageStore>,
    config: RelayConfig,
}

impl RelayService {
    /// Creates a service over a store.
    #[must_use]
    pub fn new(store: Arc<dyn MessageStore>, config: RelayConfig) -> Self {
        Self { store, config }
    }

    /// Creates a service with default limits.
    pub fn with_defaults(store: Arc<dyn MessageStore>) -> Result<Self, AppError> {
        Ok(Self::new(store, RelayConfig::default()))
    }

    /// Stores an envelope after shape validation.
    pub async fn enqueue(&self, envelope: &MessageEnvelope) -> Result<(), AppError> {
        if envelope.ciphertext.is_empty() {
            return Err(AppError::bad_request("message ciphertext is empty"));
        }
        if envelope.ciphertext.len() > self.config.max_ciphertext_bytes() {
            return Err(AppError::bad_request(
                "message ciphertext exceeds size limit",
            ));
        }
        if envelope.model.is_empty() {
            return Err(AppError::bad_request("message model is required"));
        }
        if envelope.recipient_key_id.is_empty() {
            return Err(AppError::bad_request("message recipient key is required"));
        }

        self.store.append(envelope.clone()).await?;
        tracing::debug!(
            message_id = envelope.message_id,
            model = envelope.model,
            bytes = envelope.ciphertext.len(),
            "message enqueued"
        );
        Ok(())
    }

    /// Leases messages using the configured default lease.
    pub async fn claim(
        &self,
        model: &str,
        worker_id: &str,
        limit: usize,
    ) -> Result<Vec<LeasedMessage>, AppError> {
        let bounded = limit.clamp(1, self.config.max_claim_batch());
        let messages = self
            .store
            .claim(
                model,
                worker_id,
                bounded,
                self.config.default_lease_seconds(),
            )
            .await?;
        if !messages.is_empty() {
            tracing::debug!(
                model,
                worker_id,
                claimed = messages.len(),
                "messages leased"
            );
        }
        Ok(messages)
    }

    /// Acknowledges one message.
    pub async fn ack(&self, message_id: &str, lease_token: &str) -> Result<bool, AppError> {
        let acked = self.store.ack(message_id, lease_token).await?;
        if !acked {
            tracing::debug!(message_id, "ack rejected: lease is stale or unknown");
        }
        Ok(acked)
    }

    /// Returns one message to the queue.
    pub async fn nack(
        &self,
        message_id: &str,
        lease_token: &str,
        error: &str,
    ) -> Result<bool, AppError> {
        let requeued = self.store.nack(message_id, lease_token, error).await?;
        if !requeued {
            tracing::debug!(message_id, "nack rejected: lease is stale or unknown");
        }
        Ok(requeued)
    }

    /// Extends one live lease.
    pub async fn renew(
        &self,
        message_id: &str,
        lease_token: &str,
        lease_seconds: Option<i64>,
    ) -> Result<bool, AppError> {
        let seconds = lease_seconds.unwrap_or(self.config.default_lease_seconds());
        self.store.renew(message_id, lease_token, seconds).await
    }

    /// Number of unacknowledged messages for a model.
    pub async fn count(&self, model: &str) -> Result<usize, AppError> {
        self.store.count(model).await
    }

    /// The active configuration.
    #[must_use]
    pub fn config(&self) -> &RelayConfig {
        &self.config
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::Utc;
    use contracts::MessageEnvelope;

    use super::RelayService;
    use crate::{InMemoryMessageStore, RelayConfig};

    fn envelope(id: &str, ciphertext: &str) -> MessageEnvelope {
        MessageEnvelope {
            message_id: id.to_owned(),
            model: "chat".to_owned(),
            recipient_key_id: "key-1".to_owned(),
            ciphertext: ciphertext.to_owned(),
            created_at: Utc::now(),
        }
    }

    fn service(max_bytes: usize) -> RelayService {
        let config = RelayConfig::builder()
            .max_ciphertext_bytes(max_bytes)
            .build()
            .expect("config builds");
        RelayService::new(Arc::new(InMemoryMessageStore::new()), config)
    }

    #[tokio::test]
    async fn claim_then_ack_removes_message() {
        let relay = service(1024);
        relay
            .enqueue(&envelope("m1", "cipher"))
            .await
            .expect("enqueue");

        let claimed = relay.claim("chat", "worker-1", 10).await.expect("claim");
        assert_eq!(claimed.len(), 1);
        assert_eq!(claimed[0].envelope().ciphertext, "cipher");

        assert!(
            relay
                .ack(claimed[0].message_id(), claimed[0].lease_token())
                .await
                .expect("ack")
        );
        assert_eq!(relay.count("chat").await.expect("count"), 0);
    }

    #[tokio::test]
    async fn stale_lease_is_rejected() {
        let relay = service(1024);
        relay
            .enqueue(&envelope("m1", "cipher"))
            .await
            .expect("enqueue");
        let claimed = relay.claim("chat", "worker-1", 10).await.expect("claim");

        assert!(
            !relay
                .ack(claimed[0].message_id(), "wrong-lease-token")
                .await
                .expect("ack")
        );
        assert_eq!(relay.count("chat").await.expect("count"), 1);
    }

    #[tokio::test]
    async fn expired_lease_is_rejected() {
        let relay = service(1024);
        relay
            .enqueue(&envelope("m1", "cipher"))
            .await
            .expect("enqueue");

        let claimed = relay.claim("chat", "worker-1", 10).await.expect("claim");
        let expired = claimed[0].clone();
        relay
            .renew(expired.message_id(), expired.lease_token(), Some(0))
            .await
            .expect("renew");

        assert!(
            !relay
                .ack(expired.message_id(), expired.lease_token())
                .await
                .expect("ack")
        );
    }

    #[tokio::test]
    async fn nack_requeues_with_incremented_attempt() {
        let relay = service(1024);
        relay
            .enqueue(&envelope("m1", "cipher"))
            .await
            .expect("enqueue");

        let first = relay
            .claim("chat", "worker-1", 10)
            .await
            .expect("first claim");
        assert!(
            relay
                .nack(
                    first[0].message_id(),
                    first[0].lease_token(),
                    "worker crashed"
                )
                .await
                .expect("nack")
        );

        let second = relay
            .claim("chat", "worker-2", 10)
            .await
            .expect("second claim");
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].attempts(), 1);
        assert_ne!(second[0].lease_token(), first[0].lease_token());
    }

    #[tokio::test]
    async fn oversized_and_empty_ciphertext_are_rejected() {
        let relay = service(8);

        assert!(relay.enqueue(&envelope("m1", "")).await.is_err());
        assert!(relay.enqueue(&envelope("m2", "nine-bytes")).await.is_err());
        assert!(relay.enqueue(&envelope("m3", "eightbyt")).await.is_ok());
    }

    #[tokio::test]
    async fn claim_isolated_by_model() {
        let relay = service(1024);
        relay
            .enqueue(&envelope("m1", "cipher"))
            .await
            .expect("enqueue");

        assert!(
            relay
                .claim("other", "worker-1", 10)
                .await
                .expect("claim")
                .is_empty()
        );
        assert_eq!(
            relay
                .claim("chat", "worker-1", 10)
                .await
                .expect("claim")
                .len(),
            1
        );
    }
}
