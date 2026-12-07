use async_trait::async_trait;
use errors::{AppError, ErrorKind};
use outbox::{Adapter, OutboxEvent};
use sea_orm::DatabaseConnection;
use uuid::Uuid;
use webhooks::MerchantWebhookClient;

use crate::attempt_record::AttemptRecord;
use crate::delivery_record::DeliveryRecord;
use crate::dispatcher_config::DispatcherConfig;
use crate::endpoint::Endpoint;
use crate::resolved_endpoint::ResolvedEndpoint;

/// Delivers drained outbox events to merchant webhook endpoints.
///
/// The relay resolves the endpoint for the event's aggregate, signs the body with that endpoint's
/// secret through [`MerchantWebhookClient`], retries transient failures with exponential backoff,
/// and records one `merchant_webhook_deliveries` row plus one `webhook_delivery_attempts` row per
/// try. A rejection is never retried; an exhausted budget is recorded as `exhausted` and the event
/// is marked dispatched so one poison event cannot stall the relay.
pub struct MerchantWebhookRelay {
    connection: DatabaseConnection,
    config: DispatcherConfig,
}

impl MerchantWebhookRelay {
    /// Builds a relay over the control database.
    #[must_use]
    pub fn new(connection: DatabaseConnection, config: DispatcherConfig) -> Self {
        Self { connection, config }
    }

    fn event_uuid(event: &OutboxEvent) -> Uuid {
        Uuid::parse_str(event.event_id()).unwrap_or_else(|_| Uuid::now_v7())
    }

    /// Renders the merchant-facing body. The payload stays opaque and is forwarded unchanged.
    fn body(event: &OutboxEvent) -> Result<Vec<u8>, AppError> {
        serde_json::to_vec(&serde_json::json!({
            "id": event.event_id(),
            "type": event.event_type(),
            "aggregate_id": event.aggregate_id(),
            "payload_ciphertext": event.payload(),
            "created_at": event.created_at(),
        }))
        .map_err(AppError::internal)
    }

    fn client(endpoint: &Endpoint) -> Result<MerchantWebhookClient, AppError> {
        MerchantWebhookClient::builder()
            .url(endpoint.url())
            .secret(endpoint.secret())?
            .retries(0)
            .build()
    }

    fn error_code(error: &AppError) -> String {
        error.to_string().chars().take(120).collect()
    }
}

#[async_trait]
impl Adapter for MerchantWebhookRelay {
    async fn dispatch(&self, event: &OutboxEvent) -> Result<(), AppError> {
        let event_id = Self::event_uuid(event);
        let payload: serde_json::Value =
            serde_json::from_str(event.payload()).unwrap_or(serde_json::Value::Null);
        let cipher = self.config.cipher().map(std::convert::AsRef::as_ref);
        let Some(resolved) = ResolvedEndpoint::resolve(
            &self.connection,
            cipher,
            self.config.fallback(),
            event.event_type(),
            &payload,
        )
        .await?
        else {
            tracing::debug!(event_id = %event_id, "no merchant endpoint, skipping event");
            return Ok(());
        };
        let endpoint = resolved.endpoint().clone();
        let delivery = DeliveryRecord::open(
            &self.connection,
            resolved.merchant_id(),
            endpoint.id(),
            event,
        )
        .await?;
        let body = Self::body(event)?;
        let client = Self::client(&endpoint)?;
        let max_attempts = self.config.max_attempts();
        let mut attempt = 1;
        loop {
            match client.deliver(event.event_id(), &body).await {
                Ok(()) => {
                    AttemptRecord::new(delivery.id(), attempt, "succeeded", None)
                        .record(&self.connection)
                        .await?;
                    delivery
                        .settle(&self.connection, "succeeded", attempt, None)
                        .await?;
                    return Ok(());
                }
                Err(error) => {
                    let rejected = error.kind() == ErrorKind::Unprocessable;
                    let code = Self::error_code(&error);
                    tracing::warn!(
                        event_id = %event_id,
                        attempt,
                        rejected,
                        "merchant webhook attempt failed"
                    );
                    AttemptRecord::new(delivery.id(), attempt, "failed", Some(code.clone()))
                        .record(&self.connection)
                        .await?;
                    delivery
                        .progress(&self.connection, attempt, Some(&code))
                        .await?;
                    if rejected || attempt >= max_attempts {
                        let status = if rejected { "failed" } else { "exhausted" };
                        delivery
                            .settle(&self.connection, status, attempt, Some(&code))
                            .await?;
                        return Ok(());
                    }
                    tokio::time::sleep(Endpoint::backoff(self.config.backoff(), attempt)).await;
                    attempt += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use outbox::OutboxEvent;

    use crate::merchant_webhook_relay::MerchantWebhookRelay;

    fn event() -> OutboxEvent {
        OutboxEvent::new(
            "01a2b3c4-d5e6-7f80-9a1b-2c3d4e5f6071",
            "payment_intent.succeeded",
            r#"{"payment_id":"01a2b3c4-d5e6-7f80-9a1b-2c3d4e5f6071","status":"succeeded"}"#,
            "01a2b3c4-d5e6-7f80-9a1b-2c3d4e5f6071",
            Utc::now(),
        )
    }

    #[test]
    fn body_carries_the_opaque_payload_and_metadata() {
        let body = MerchantWebhookRelay::body(&event()).expect("body");
        let parsed: serde_json::Value = serde_json::from_slice(&body).expect("json");
        assert_eq!(parsed["type"], "payment_intent.succeeded");
        assert_eq!(parsed["id"], "01a2b3c4-d5e6-7f80-9a1b-2c3d4e5f6071");
        assert_eq!(
            parsed["payload_ciphertext"],
            "{\"payment_id\":\"01a2b3c4-d5e6-7f80-9a1b-2c3d4e5f6071\",\"status\":\"succeeded\"}"
        );
    }

    #[test]
    fn event_ids_are_stable_and_parseable() {
        let id = MerchantWebhookRelay::event_uuid(&event());
        assert_eq!(id.to_string(), "01a2b3c4-d5e6-7f80-9a1b-2c3d4e5f6071");
    }

    #[test]
    fn error_codes_are_bounded() {
        let error = errors::AppError::request(errors::ErrorKind::Unavailable, "x".repeat(400));
        assert_eq!(
            MerchantWebhookRelay::error_code(&error).chars().count(),
            120
        );
    }
}
