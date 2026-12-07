use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `outbox`: one transactional event awaiting dispatch.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct OutboxEvent {
    pub id: Uuid,
    pub topic: String,
    pub payload_ciphertext: String,
    pub created_at: DateTime<Utc>,
    pub dispatched_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::OutboxEvent;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn pending_event_has_no_dispatch_time() {
        let event = OutboxEvent {
            id: Uuid::now_v7(),
            topic: "task.completed".to_owned(),
            payload_ciphertext: "sealed".to_owned(),
            created_at: Utc::now(),
            dispatched_at: None,
        };
        let encoded = serde_json::to_string(&event).expect("serialize");
        let decoded: OutboxEvent = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.topic, "task.completed");
        assert!(decoded.dispatched_at.is_none());
    }
}
