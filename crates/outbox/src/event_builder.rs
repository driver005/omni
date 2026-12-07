use chrono::Utc;
use errors::AppError;

use crate::OutboxEvent;

/// Builder for [`OutboxEvent`].
///
/// `payload` defaults to the empty string because a structurally meaningful event (a
/// terminate marker, for example) may legitimately carry no payload.
#[derive(Debug, Default)]
pub struct OutboxEventBuilder {
    event_type: Option<String>,
    payload: String,
    aggregate_id: String,
}

impl OutboxEventBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the event type, required and non-empty.
    #[must_use]
    pub fn event_type(mut self, value: impl Into<String>) -> Self {
        self.event_type = Some(value.into());
        self
    }

    /// Sets the opaque payload.
    #[must_use]
    pub fn payload(mut self, value: impl Into<String>) -> Self {
        self.payload = value.into();
        self
    }

    /// Sets the emitting aggregate id.
    #[must_use]
    pub fn aggregate_id(mut self, value: impl Into<String>) -> Self {
        self.aggregate_id = value.into();
        self
    }

    /// Validates and builds the event.
    pub fn build(self) -> Result<OutboxEvent, AppError> {
        let event_type = self
            .event_type
            .filter(|value| !value.is_empty())
            .ok_or_else(|| AppError::bad_request("outbox event type is required"))?;

        Ok(OutboxEvent::new(
            uuid::Uuid::now_v7().to_string(),
            event_type,
            self.payload,
            self.aggregate_id,
            Utc::now(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::OutboxEventBuilder;

    #[test]
    fn build_rejects_missing_type() {
        let error = OutboxEventBuilder::new()
            .payload("cipher")
            .build()
            .expect_err("empty event type must be rejected");

        assert!(error.to_string().contains("event type"));
    }

    #[test]
    fn build_assigns_id_and_keeps_payload() {
        let event = OutboxEventBuilder::new()
            .event_type("workflow.event")
            .payload("cipher")
            .aggregate_id("exec-1")
            .build()
            .expect("event builds");

        assert!(!event.event_id().is_empty());
        assert_eq!(event.payload(), "cipher");
        assert_eq!(event.aggregate_id(), "exec-1");
    }
}
