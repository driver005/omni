//! Final success line printed by the client.

use serde::Serialize;

/// Success payload with a stable field order on the wire.
#[derive(Debug, Clone, Serialize)]
pub struct FinalResult {
    result: String,
    execution_id: String,
}

impl FinalResult {
    /// Builds the final result for a completed execution.
    #[must_use]
    pub fn completed(execution_id: impl Into<String>) -> Self {
        Self {
            result: "COMPLETED".to_owned(),
            execution_id: execution_id.into(),
        }
    }

    /// Outcome label.
    #[must_use]
    pub fn result(&self) -> &str {
        &self.result
    }

    /// Identifier of the completed execution.
    #[must_use]
    pub fn execution_id(&self) -> &str {
        &self.execution_id
    }
}

#[cfg(test)]
mod tests {
    use super::FinalResult;

    #[test]
    fn serializes_result_before_execution_id() {
        let text = serde_json::to_string(&FinalResult::completed("exec-1")).expect("json");
        assert_eq!(text, r#"{"result":"COMPLETED","execution_id":"exec-1"}"#);
    }
}
