use crate::core::{Connector, ConnectorError, ConnectorRequest, ConnectorResponse};
use crate::operation::Operation;

/// Routes a decoded connector request to the matching [`Connector`] method.
#[derive(Debug, Default, Clone, Copy)]
pub struct TaskDispatcher;

impl TaskDispatcher {
    /// Dispatches one operation and returns the provider-neutral response.
    ///
    /// # Errors
    ///
    /// Returns the provider's error unchanged.
    pub async fn dispatch(
        connector: &dyn Connector,
        operation: Operation,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        match operation {
            Operation::Authorize => connector.authorize(request).await,
            Operation::Capture => connector.capture(request).await,
            Operation::Void => connector.void(request).await,
            Operation::Refund => connector.refund(request).await,
            Operation::Payout => connector.payout(request).await,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;
    use serde_json::json;

    use crate::core::{
        Capability, Connector, ConnectorError, ConnectorManifest, ConnectorRequest,
        ConnectorResponse,
    };
    use crate::operation::Operation;
    use crate::runtime::dispatcher::TaskDispatcher;

    struct FakeConnector {
        manifest: ConnectorManifest,
        seen: Mutex<Vec<Operation>>,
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

        fn record(&self, operation: Operation) -> Result<ConnectorResponse, ConnectorError> {
            self.seen.lock().expect("seen").push(operation);
            Ok(ConnectorResponse::new("ref-1", "ok", json!({})))
        }

        fn seen(&self) -> Vec<Operation> {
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
            self.record(Operation::Authorize)
        }

        async fn capture(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(Operation::Capture)
        }

        async fn void(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(Operation::Void)
        }

        async fn refund(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(Operation::Refund)
        }

        async fn payout(
            &self,
            _request: &ConnectorRequest,
        ) -> Result<ConnectorResponse, ConnectorError> {
            self.record(Operation::Payout)
        }
    }

    #[tokio::test]
    async fn dispatches_every_operation() {
        let connector = FakeConnector::new();
        let request = ConnectorRequest::new("idem-1", 100, "USD", "pm_1");
        for operation in Operation::all() {
            TaskDispatcher::dispatch(&connector, *operation, &request)
                .await
                .expect("dispatch");
        }
        assert_eq!(connector.seen(), Operation::all());
    }
}
