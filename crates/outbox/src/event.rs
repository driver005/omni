use chrono::{DateTime, Utc};

/// One outbox record: an event type, an opaque payload and the aggregate that produced it.
///
/// The payload is opaque to this crate. Nothing here inspects, parses or logs it.
#[derive(Debug, Clone)]
pub struct OutboxEvent {
    event_id: String,
    event_type: String,
    payload: String,
    aggregate_id: String,
    created_at: DateTime<Utc>,
}

impl OutboxEvent {
    /// Starts building an event.
    #[must_use]
    pub fn builder() -> crate::OutboxEventBuilder {
        crate::OutboxEventBuilder::new()
    }

    /// Creates an event with an already assigned id and timestamp.
    #[must_use]
    pub fn new(
        event_id: impl Into<String>,
        event_type: impl Into<String>,
        payload: impl Into<String>,
        aggregate_id: impl Into<String>,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            event_id: event_id.into(),
            event_type: event_type.into(),
            payload: payload.into(),
            aggregate_id: aggregate_id.into(),
            created_at,
        }
    }

    /// Stable event identifier used for dispatch bookkeeping.
    #[must_use]
    pub fn event_id(&self) -> &str {
        &self.event_id
    }

    /// Event type used for routing.
    #[must_use]
    pub fn event_type(&self) -> &str {
        &self.event_type
    }

    /// Opaque payload. Treated as ciphertext elsewhere in the system.
    #[must_use]
    pub fn payload(&self) -> &str {
        &self.payload
    }

    /// Identifier of the aggregate that emitted the event.
    #[must_use]
    pub fn aggregate_id(&self) -> &str {
        &self.aggregate_id
    }

    /// Creation timestamp, used to keep drain order stable.
    #[must_use]
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

#[cfg(test)]
mod tests {
    use super::OutboxEvent;
    use chrono::Utc;

    #[test]
    fn explicit_constructor_preserves_fields() {
        let event = OutboxEvent::new("e1", "task.ready", "cipher", "agg-1", Utc::now());

        assert_eq!(event.event_id(), "e1");
        assert_eq!(event.event_type(), "task.ready");
        assert_eq!(event.payload(), "cipher");
        assert_eq!(event.aggregate_id(), "agg-1");
    }
}
