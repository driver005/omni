use crate::core::ConnectorError;

/// Execution failure split by origin.
///
/// Connector failures get a stable `CONNECTOR_ERROR` control code; protocol and crypto
/// failures stay generic. Provider messages never cross the control plane.
#[derive(Debug)]
pub enum TaskFailure {
    /// Provider or connector rejection.
    Connector(ConnectorError),
    /// Decode, crypto, serialization, or transport failure inside this worker.
    Pipeline(errors::AppError),
}

impl From<ConnectorError> for TaskFailure {
    fn from(value: ConnectorError) -> Self {
        Self::Connector(value)
    }
}

impl From<errors::AppError> for TaskFailure {
    fn from(value: errors::AppError) -> Self {
        Self::Pipeline(value)
    }
}

#[cfg(test)]
mod tests {
    use crate::core::ConnectorError;
    use errors::AppError;

    use super::TaskFailure;

    #[test]
    fn keeps_connector_retry_classification() {
        let failure: TaskFailure =
            ConnectorError::from_provider_response(503, &serde_json::json!({})).into();
        match failure {
            TaskFailure::Connector(error) => {
                assert!(error.retryable());
                assert_eq!(error.code(), "http_503");
            }
            TaskFailure::Pipeline(_) => panic!("expected connector failure"),
        }
    }

    #[test]
    fn wraps_pipeline_errors() {
        let failure: TaskFailure = AppError::bad_request("bad payload").into();
        assert!(matches!(failure, TaskFailure::Pipeline(_)));
    }
}
