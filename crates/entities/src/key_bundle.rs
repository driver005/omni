use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `key_bundles`: public prekey material for one recipient key.
///
/// Contains no private key and no message payload.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct KeyBundle {
    pub key_id: String,
    pub client_id: Option<Uuid>,
    pub identity_key: String,
    pub signed_prekey: String,
    pub prekey_signature: String,
    pub one_time_prekey: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::KeyBundle;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn roundtrips_through_json_with_one_time_prekey() {
        let bundle = KeyBundle {
            key_id: "rk_1".to_owned(),
            client_id: Some(Uuid::now_v7()),
            identity_key: "ik".to_owned(),
            signed_prekey: "spk".to_owned(),
            prekey_signature: "sig".to_owned(),
            one_time_prekey: Some("otp".to_owned()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let encoded = serde_json::to_string(&bundle).expect("serialize");
        let decoded: KeyBundle = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.key_id, "rk_1");
        assert_eq!(decoded.one_time_prekey.as_deref(), Some("otp"));
    }
}
