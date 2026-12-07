use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `api_keys`: a hashed bearer credential owned by a client.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ApiKey {
    pub id: Uuid,
    pub client_id: Uuid,
    pub key_hash: String,
    pub label: Option<String>,
    pub created_at: DateTime<Utc>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::ApiKey;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn roundtrips_through_json() {
        let key = ApiKey {
            id: Uuid::now_v7(),
            client_id: Uuid::now_v7(),
            key_hash: "hash".to_owned(),
            label: None,
            created_at: Utc::now(),
            revoked_at: None,
        };
        let encoded = serde_json::to_string(&key).expect("serialize");
        let decoded: ApiKey = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.client_id, key.client_id);
        assert!(decoded.label.is_none());
        assert!(decoded.revoked_at.is_none());
    }
}
