use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::control_token::ControlToken;
use crate::task_status::TaskStatus;

/// Wire representation of one task instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskView {
    pub id: String,
    pub workflow_id: String,
    pub node_id: String,
    pub task_type: String,
    pub status: TaskStatus,
    pub attempt: u32,
    #[serde(default)]
    pub max_attempts: u32,
    #[serde(default)]
    pub iteration: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_index: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub join_node_id: Option<String>,
    pub input_ciphertext: String,
    pub input_key_id: String,
    #[serde(default)]
    pub result_key_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_ciphertext: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_key_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_token: Option<ControlToken>,
    pub lease_until: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
