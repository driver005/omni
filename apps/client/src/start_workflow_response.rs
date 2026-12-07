//! Response body returned when a workflow execution starts.

use serde::Deserialize;

/// Response body returned by `POST /v1/workflows/start`.
#[derive(Debug, Clone, Deserialize)]
pub struct StartWorkflowResponse {
    execution_id: String,
}

impl StartWorkflowResponse {
    /// Identifier of the newly created execution.
    #[must_use]
    pub fn execution_id(&self) -> &str {
        &self.execution_id
    }
}
