use serde::{Deserialize, Serialize};

/// Compute lease extension request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenewTask {
    pub worker_id: String,
    #[serde(default = "RenewTask::default_lease")]
    pub lease_seconds: i64,
}

impl RenewTask {
    fn default_lease() -> i64 {
        30
    }
}
