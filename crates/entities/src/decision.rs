use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `decisions`: the opaque routing decision produced by one node.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Decision {
    pub id: Uuid,
    pub execution_id: Uuid,
    pub node_id: String,
    pub decision_ciphertext: String,
    pub decision_key_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::Decision;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn roundtrips_through_json() {
        let decision = Decision {
            id: Uuid::now_v7(),
            execution_id: Uuid::now_v7(),
            node_id: "branch".to_owned(),
            decision_ciphertext: "sealed".to_owned(),
            decision_key_id: Some("ck_2".to_owned()),
            created_at: Utc::now(),
        };
        let encoded = serde_json::to_string(&decision).expect("serialize");
        let decoded: Decision = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.node_id, "branch");
        assert_eq!(decoded.decision_key_id.as_deref(), Some("ck_2"));
    }
}
