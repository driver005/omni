use serde::{Deserialize, Serialize};

/// Public prekey material published by a worker or client. Contains no private keys.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreKeyBundle {
    pub key_id: String,
    pub identity_key: String,
    pub signed_prekey: String,
    pub prekey_signature: String,
    pub one_time_prekey: Option<String>,
}
