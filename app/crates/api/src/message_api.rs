use std::sync::Arc;

use contracts::MessageEnvelope;
use database::MessageStore;
use errors::AppError;
use interfaces::{Clock, IdGenerator};

use crate::api_config::ApiConfig;

/// Request body for enqueueing an opaque message.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EnqueueMessage {
    pub model: String,
    pub recipient_key_id: String,
    pub ciphertext: String,
}

/// Request body for pulling queued messages.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PullMessages {
    pub recipient_key_id: String,
    #[serde(default = "PullMessages::default_lease")]
    pub lease_seconds: i64,
    #[serde(default = "PullMessages::default_limit")]
    pub limit: i64,
}

impl PullMessages {
    fn default_lease() -> i64 {
        30
    }

    fn default_limit() -> i64 {
        10
    }
}

/// Encrypted relay surface. Never inspects `ciphertext`.
pub struct MessageApi {
    messages: Arc<dyn MessageStore>,
    ids: Arc<dyn IdGenerator>,
    clock: Arc<dyn Clock>,
    config: ApiConfig,
}

impl MessageApi {
    /// Builds the surface over a message store.
    #[must_use]
    pub fn new(
        messages: Arc<dyn MessageStore>,
        ids: Arc<dyn IdGenerator>,
        clock: Arc<dyn Clock>,
        config: ApiConfig,
    ) -> Self {
        Self {
            messages,
            ids,
            clock,
            config,
        }
    }

    /// Stores one ciphertext envelope.
    pub async fn enqueue(&self, request: EnqueueMessage) -> Result<MessageEnvelope, AppError> {
        if request.model.trim().is_empty() {
            return Err(AppError::bad_request("model is required"));
        }
        if request.recipient_key_id.trim().is_empty() {
            return Err(AppError::bad_request("recipient_key_id is required"));
        }
        if request.ciphertext.is_empty() {
            return Err(AppError::bad_request("ciphertext is required"));
        }
        if request.ciphertext.len() > self.config.max_ciphertext_bytes {
            return Err(AppError::bad_request("ciphertext exceeds limit"));
        }
        let envelope = MessageEnvelope {
            message_id: self.ids.next_id(),
            model: request.model,
            recipient_key_id: request.recipient_key_id,
            ciphertext: request.ciphertext,
            created_at: chrono::DateTime::from_timestamp_millis(self.clock.now_millis())
                .ok_or_else(|| AppError::internal("clock out of range"))?,
        };
        self.messages.append(&envelope).await?;
        Ok(envelope)
    }

    /// Leases messages for a recipient key.
    pub async fn pull(&self, request: PullMessages) -> Result<Vec<MessageEnvelope>, AppError> {
        if request.recipient_key_id.trim().is_empty() {
            return Err(AppError::bad_request("recipient_key_id is required"));
        }
        let lease = request
            .lease_seconds
            .clamp(1, self.config.max_lease_seconds);
        let limit = request.limit.clamp(1, 100);
        self.messages
            .claim(&request.recipient_key_id, lease, limit)
            .await
    }

    /// Acknowledges a delivered message.
    pub async fn ack(&self, message_id: &str) -> Result<(), AppError> {
        self.messages.ack(message_id).await
    }

    /// Releases a lease for redelivery.
    pub async fn nack(&self, message_id: &str) -> Result<(), AppError> {
        self.messages.nack(message_id).await
    }

    /// Extends a lease.
    pub async fn renew(&self, message_id: &str, lease_seconds: i64) -> Result<bool, AppError> {
        let lease = lease_seconds.clamp(1, self.config.max_lease_seconds);
        self.messages.renew(message_id, lease).await
    }
}

#[cfg(test)]
mod tests {
    use super::{EnqueueMessage, MessageApi, PullMessages};
    use crate::api_config::ApiConfig;
    use contracts::MessageEnvelope;
    use std::sync::Arc;
    use utils::{SystemClock, UuidV7};

    struct NullMessages;

    #[async_trait::async_trait]
    impl database::MessageStore for NullMessages {
        async fn append(&self, _envelope: &MessageEnvelope) -> Result<(), errors::AppError> {
            Ok(())
        }

        async fn claim(
            &self,
            _recipient_key_id: &str,
            _lease_seconds: i64,
            _limit: i64,
        ) -> Result<Vec<MessageEnvelope>, errors::AppError> {
            Ok(Vec::new())
        }

        async fn ack(&self, _message_id: &str) -> Result<(), errors::AppError> {
            Ok(())
        }

        async fn nack(&self, _message_id: &str) -> Result<(), errors::AppError> {
            Ok(())
        }

        async fn renew(
            &self,
            _message_id: &str,
            _lease_seconds: i64,
        ) -> Result<bool, errors::AppError> {
            Ok(true)
        }
    }

    fn api() -> MessageApi {
        MessageApi::new(
            Arc::new(NullMessages),
            Arc::new(UuidV7),
            Arc::new(SystemClock),
            ApiConfig::default(),
        )
    }

    #[tokio::test]
    async fn rejects_empty_ciphertext() {
        let request = EnqueueMessage {
            model: "m".to_owned(),
            recipient_key_id: "k".to_owned(),
            ciphertext: String::new(),
        };
        assert!(api().enqueue(request).await.is_err());
    }

    #[tokio::test]
    async fn rejects_empty_recipient_on_pull() {
        let request = PullMessages {
            recipient_key_id: String::new(),
            lease_seconds: 30,
            limit: 1,
        };
        assert!(api().pull(request).await.is_err());
    }
}
