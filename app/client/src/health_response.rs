//! Health endpoint payload.

use serde::Deserialize;

/// Response body returned by `GET /health`.
#[derive(Debug, Clone, Deserialize)]
pub struct HealthResponse {
    status: String,
}

impl HealthResponse {
    /// Reported health state.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.status
    }
}
