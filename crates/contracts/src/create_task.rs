use serde::{Deserialize, Serialize};

/// Request to enqueue one encrypted task.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTask {
    pub workflow_id: String,
    pub workflow_execution_id: String,
    pub node_id: String,
    pub task_type: String,
    pub input_ciphertext: String,
    pub input_key_id: String,
    #[serde(default)]
    pub result_key_id: String,
    #[serde(default)]
    pub max_attempts: u32,
    #[serde(default)]
    pub timeout_ms: u64,
}
