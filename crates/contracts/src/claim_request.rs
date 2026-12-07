use serde::{Deserialize, Serialize};

/// Worker poll request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimRequest {
    pub worker_id: String,
    pub task_types: Vec<String>,
    #[serde(default = "ClaimRequest::default_lease")]
    pub lease_seconds: i64,
    #[serde(default = "ClaimRequest::default_limit")]
    pub limit: i64,
}

impl ClaimRequest {
    fn default_lease() -> i64 {
        30
    }

    fn default_limit() -> i64 {
        1
    }
}
