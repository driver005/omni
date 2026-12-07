use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `workflows`: one versioned workflow definition, stored as ciphertext.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Workflow {
    pub id: Uuid,
    pub name: String,
    pub version: i32,
    pub definition_ciphertext: String,
    pub definition_key_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::Workflow;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn roundtrips_through_json() {
        let workflow = Workflow {
            id: Uuid::now_v7(),
            name: "ingest".to_owned(),
            version: 3,
            definition_ciphertext: "sealed".to_owned(),
            definition_key_id: Some("ck_1".to_owned()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let encoded = serde_json::to_string(&workflow).expect("serialize");
        let decoded: Workflow = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.name, "ingest");
        assert_eq!(decoded.version, 3);
        assert_eq!(decoded.definition_key_id.as_deref(), Some("ck_1"));
    }
}
