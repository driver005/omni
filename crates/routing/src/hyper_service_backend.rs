use std::sync::Arc;

use errors::AppError;
use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto;
use hyper_util::service::TowerToHyperService;

use crate::router_service::RouterService;
use crate::{Router, RouterBackend};

/// Backend that builds a hyper service directly from the frozen route table.
///
/// The auto connection builder serves HTTP/1 and HTTP/2 (h2c) on the same listener. TLS
/// termination, and enforcing HTTP/2 once TLS is on, belongs to the transport crate.
#[derive(Debug, Default, Clone, Copy)]
pub struct HyperServiceBackend;

impl HyperServiceBackend {
    /// Creates the backend.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl RouterBackend for HyperServiceBackend {
    async fn serve(
        self,
        router: Router,
        listener: tokio::net::TcpListener,
    ) -> Result<(), AppError> {
        let service = TowerToHyperService::new(RouterService::new(Arc::new(router)));
        loop {
            let (stream, _) = listener
                .accept()
                .await
                .map_err(|error| AppError::internal(format!("accept failed: {error}")))?;
            let service = service.clone();
            tokio::spawn(async move {
                let builder = auto::Builder::new(TokioExecutor::new());
                let _ = builder
                    .serve_connection_with_upgrades(TokioIo::new(stream), service)
                    .await;
            });
        }
    }
}
