use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `clients`: one registered API consumer.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Client {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::Client;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn roundtrips_through_json() {
        let client = Client {
            id: Uuid::now_v7(),
            name: "relay".to_owned(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let encoded = serde_json::to_string(&client).expect("serialize");
        let decoded: Client = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.id, client.id);
        assert_eq!(decoded.name, "relay");
    }
}
