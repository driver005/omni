use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Row of `workflow_executions`: one run of a workflow definition.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WorkflowExecution {
    pub id: Uuid,
    pub workflow_id: Uuid,
    pub status: String,
    pub input_ciphertext: Option<String>,
    pub input_key_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub child_execution_id: Option<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::WorkflowExecution;
    use chrono::Utc;
    use uuid::Uuid;

    #[test]
    fn starts_unfinished_with_queued_status() {
        let execution = WorkflowExecution {
            id: Uuid::now_v7(),
            workflow_id: Uuid::now_v7(),
            status: "QUEUED".to_owned(),
            input_ciphertext: None,
            input_key_id: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            finished_at: None,
            child_execution_id: None,
        };
        let encoded = serde_json::to_string(&execution).expect("serialize");
        let decoded: WorkflowExecution = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded.status, "QUEUED");
        assert!(decoded.finished_at.is_none());
    }
}
