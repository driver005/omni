use chrono::{DateTime, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::EventKind;

/// One append-only record in an execution's history.
///
/// `sequence` is one-based and strictly increasing per execution. `payload` is opaque to this
/// crate and is never logged.
#[derive(Debug, Clone)]
pub struct ExecutionEvent {
    id: Uuid,
    execution_id: Uuid,
    sequence: i64,
    kind: EventKind,
    payload: Value,
    created_at: DateTime<Utc>,
}

impl ExecutionEvent {
    /// Starts building an event with generated id, empty payload and the current time.
    #[must_use]
    pub fn builder() -> crate::ExecutionEventBuilder {
        crate::ExecutionEventBuilder::new()
    }

    /// Creates an event from already resolved parts.
    #[must_use]
    pub fn new(
        id: Uuid,
        execution_id: Uuid,
        sequence: i64,
        kind: EventKind,
        payload: Value,
        created_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            execution_id,
            sequence,
            kind,
            payload,
            created_at,
        }
    }

    /// Unique event identifier.
    #[must_use]
    pub fn id(&self) -> Uuid {
        self.id
    }

    /// Execution this event belongs to.
    #[must_use]
    pub fn execution_id(&self) -> Uuid {
        self.execution_id
    }

    /// One-based position within the execution history.
    #[must_use]
    pub fn sequence(&self) -> i64 {
        self.sequence
    }

    /// Category of this event.
    #[must_use]
    pub fn kind(&self) -> EventKind {
        self.kind
    }

    /// Opaque event payload.
    #[must_use]
    pub fn payload(&self) -> &Value {
        &self.payload
    }

    /// Time the event was recorded.
    #[must_use]
    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use serde_json::json;
    use uuid::Uuid;

    use super::ExecutionEvent;
    use crate::EventKind;

    #[test]
    fn builder_defaults_id_payload_and_timestamp() {
        let before = Utc::now();
        let event = ExecutionEvent::builder()
            .execution_id(Uuid::now_v7())
            .sequence(1)
            .kind(EventKind::ExecutionStarted)
            .build()
            .expect("event builds");
        let after = Utc::now();

        assert!(!event.id().is_nil());
        assert_eq!(event.payload(), &json!({}));
        assert!(event.created_at() >= before);
        assert!(event.created_at() <= after);
    }

    #[test]
    fn builder_and_accessors_preserve_explicit_values() {
        let id = Uuid::now_v7();
        let execution_id = Uuid::now_v7();
        let created_at = Utc::now();
        let event = ExecutionEvent::builder()
            .id(id)
            .execution_id(execution_id)
            .sequence(7)
            .kind(EventKind::BranchChosen)
            .payload(json!({ "branch": 2 }))
            .created_at(created_at)
            .build()
            .expect("event builds");

        assert_eq!(event.id(), id);
        assert_eq!(event.execution_id(), execution_id);
        assert_eq!(event.sequence(), 7);
        assert_eq!(event.kind(), EventKind::BranchChosen);
        assert_eq!(event.payload(), &json!({ "branch": 2 }));
        assert_eq!(event.created_at(), created_at);
    }

    #[test]
    fn build_requires_execution_id_sequence_and_kind() {
        let error = ExecutionEvent::builder()
            .build()
            .expect_err("missing required fields must be rejected");

        assert!(error.to_string().contains("execution_id"));
    }
}
