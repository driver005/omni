use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `messages`: one opaque encrypted envelope queued for a recipient key.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Message {
    pub id: Uuid,
    pub recipient_key_id: String,
    pub model: String,
    pub payload_ciphertext: String,
    pub attempt: i32,
    pub lease_until: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub acked_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::Message;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn payload_is_ciphertext_and_roundtrips() {
        let message = Message {
            id: Uuid::now_v7(),
            recipient_key_id: "rk_1".to_owned(),
            model: "mls".to_owned(),
            payload_ciphertext: "sealed".to_owned(),
            attempt: 0,
            lease_until: None,
            created_at: Utc::now(),
            delivered_at: None,
            acked_at: None,
        };
        let encoded = serde_json::to_string(&message).expect("serialize");
        let decoded: Message = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.payload_ciphertext, "sealed");
        assert_eq!(decoded.attempt, 0);
    }
}
