use bytes::Bytes;
use errors::AppError;

use crate::{HyperServiceBackend, Router, RouterBackend};

/// Pure matching backend used by tests and by other backends.
///
/// Dispatch goes straight through the compiled route tree; serving delegates to the hyper
/// backend so tests can exercise real HTTP without pulling in a second server implementation.
#[derive(Debug, Default, Clone, Copy)]
pub struct TrieBackend;

impl TrieBackend {
    /// Creates the backend.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Matches and dispatches one buffered request.
    pub async fn dispatch(
        &self,
        router: &Router,
        request: http::Request<Bytes>,
    ) -> http::Response<Bytes> {
        router.dispatch(request).await
    }
}

#[async_trait::async_trait]
impl RouterBackend for TrieBackend {
    async fn serve(
        self,
        router: Router,
        listener: tokio::net::TcpListener,
    ) -> Result<(), AppError> {
        HyperServiceBackend::new().serve(router, listener).await
    }
}
