use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `task_instances`: one schedulable unit of work.
///
/// `control_token` is the only non-ciphertext payload field and is shape-validated by
/// the control plane before it is stored.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct TaskInstance {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub workflow_execution_id: Uuid,
    pub node_id: String,
    pub task_type: String,
    pub status: String,
    pub attempt: i32,
    pub max_attempts: i32,
    pub input_ciphertext: String,
    pub input_key_id: String,
    pub result_key_id: String,
    pub output_ciphertext: Option<String>,
    pub output_key_id: Option<String>,
    pub control_token: Option<serde_json::Value>,
    pub branch_index: Option<i32>,
    pub join_node_id: Option<String>,
    pub iteration: i32,
    pub lease_until: Option<DateTime<Utc>>,
    pub worker_id: Option<String>,
    pub error_code: Option<String>,
    pub available_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::TaskInstance;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn roundtrips_with_control_token() {
        let task = TaskInstance {
            id: Uuid::now_v7(),
            workflow_id: Uuid::now_v7(),
            workflow_execution_id: Uuid::now_v7(),
            node_id: "extract".to_owned(),
            task_type: "http.fetch".to_owned(),
            status: "PENDING".to_owned(),
            attempt: 0,
            max_attempts: 3,
            input_ciphertext: "sealed".to_owned(),
            input_key_id: "ck_1".to_owned(),
            result_key_id: "rk_client".to_owned(),
            output_ciphertext: None,
            output_key_id: None,
            control_token: Some(serde_json::json!({ "mac": "00" })),
            branch_index: None,
            join_node_id: None,
            iteration: 0,
            lease_until: None,
            worker_id: None,
            error_code: None,
            available_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let encoded = serde_json::to_string(&task).expect("serialize");
        let decoded: TaskInstance = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.task_type, "http.fetch");
        assert!(decoded.control_token.is_some());
    }
}
