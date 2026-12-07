use connector::{Connector, ConnectorError, ConnectorRequest, ConnectorResponse};

use crate::task_operation::TaskOperation;

/// Routes a decoded connector request to the matching [`Connector`] method.
#[derive(Debug, Default, Clone, Copy)]
pub struct TaskDispatcher;

impl TaskDispatcher {
    /// Dispatches one operation and returns the provider-neutral response.
    pub async fn dispatch(
        connector: &dyn Connector,
        operation: TaskOperation,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        match operation {
            TaskOperation::Authorize => connector.authorize(request).await,
            TaskOperation::Capture => connector.capture(request).await,
            TaskOperation::Void => connector.void(request).await,
            TaskOperation::Refund => connector.refund(request).await,
            TaskOperation::Payout => connector.payout(request).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use connector::{
        Capability, Connector, ConnectorError, ConnectorManifest, ConnectorRequest,
        ConnectorResponse,
    };
    use serde_json::json;

    use super::TaskDispatcher;
    use crate::task_operation::TaskOperation;

    struct FakeConnector {
        manifest: ConnectorManifest,
        seen: Mutex<Vec<TaskOperation>>,
    }

    impl FakeConnector {
        fn new() -> Self {
            let mut builder = ConnectorManifest::builder()
                .id("fake")
                .display_name("Fake")
                .currency("USD")
                .country("US");
            for capability in [
                Capability::Authorize,
                Capability::Capture,
                Capability::Void,
                Capability::Refund,
                Capability::Payout,
            ] {
                builder = builder.capability(capability);
            }
            Self {
                manifest: builder.build().expect("manifest"),
                seen: Mutex::new(Vec::new()),
            }
        }

        fn record(&self, operation: TaskOperation) -> Result<ConnectorResponse, ConnectorError> {
            self.seen.lock().expect("seen").push(operation);
            Ok(ConnectorResponse::new("ref-1", "ok", json!({})))
        }

        fn seen(&self) -> Vec<TaskOperation> {
            self.seen.lock().expect("seen").clone()
        }
    }

    #[async_trait]
    impl Connector for FakeConnector {
        fn manifest(&self) -> &ConnectorManifest {
            &self.manifest
        }

        async fn authorize(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(TaskOperation::Authorize)
        }

        async fn capture(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(TaskOperation::Capture)
        }

        async fn void(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(TaskOperation::Void)
        }

        async fn refund(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(TaskOperation::Refund)
        }

        async fn payout(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(TaskOperation::Payout)
        }
    }

    #[tokio::test]
    async fn dispatches_every_operation() {
        let connector = FakeConnector::new();
        let request = ConnectorRequest::new("idem-1", 100, "USD", "pm_1");
        for operation in [
            TaskOperation::Authorize,
            TaskOperation::Capture,
            TaskOperation::Void,
            TaskOperation::Refund,
            TaskOperation::Payout,
        ] {
            TaskDispatcher::dispatch(&connector, operation, &request)
                .await
                .expect("dispatch");
        }
        assert_eq!(
            connector.seen(),
            [
                TaskOperation::Authorize,
                TaskOperation::Capture,
                TaskOperation::Void,
                TaskOperation::Refund,
                TaskOperation::Payout,
            ]
        );
    }
}
