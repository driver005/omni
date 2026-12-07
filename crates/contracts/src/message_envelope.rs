use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One opaque encrypted message stored by the relay.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageEnvelope {
    pub message_id: String,
    pub model: String,
    pub recipient_key_id: String,
    pub ciphertext: String,
    pub created_at: DateTime<Utc>,
}
