use serde::{Deserialize, Serialize};

use crate::task_view::TaskView;

/// Claimed tasks returned to a worker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaimResponse {
    pub tasks: Vec<TaskView>,
}
