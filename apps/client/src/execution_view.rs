//! Execution status payload.

use serde::Deserialize;

/// Subset of the execution record the client polls.
#[derive(Debug, Clone, Deserialize)]
pub struct ExecutionView {
    status: String,
}

impl ExecutionView {
    /// Current execution state.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.status
    }
}
