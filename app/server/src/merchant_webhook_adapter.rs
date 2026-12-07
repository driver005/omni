use async_trait::async_trait;
use errors::AppError;
use outbox::{Adapter, OutboxEvent};
use webhooks::MerchantWebhookClient;

/// Delivers drained outbox events to one merchant webhook endpoint.
///
/// The event payload is already ciphertext; the body is a small JSON envelope so the merchant
/// can route on topic without the server interpreting it.
pub struct MerchantWebhookAdapter {
    client: MerchantWebhookClient,
}

impl MerchantWebhookAdapter {
    /// Wraps a configured webhook client.
    #[must_use]
    pub fn new(client: MerchantWebhookClient) -> Self {
        Self { client }
    }
}

#[async_trait]
impl Adapter for MerchantWebhookAdapter {
    async fn dispatch(&self, event: &OutboxEvent) -> Result<(), AppError> {
        let body = serde_json::to_vec(&serde_json::json!({
            "id": event.event_id(),
            "type": event.event_type(),
            "aggregate_id": event.aggregate_id(),
            "payload_ciphertext": event.payload(),
            "created_at": event.created_at(),
        }))
        .map_err(AppError::internal)?;
        self.client.deliver(event.event_id(), &body).await
    }
}
