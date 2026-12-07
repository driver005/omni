use bytes::Bytes;
use errors::AppError;

/// A backend-agnostic request handler.
///
/// Handlers receive the fully buffered request body and return a fully buffered response.
/// Routing metadata (path parameters, headers, authenticated principal) is available through
/// [`crate::RequestContext`] in the request extensions.
#[async_trait::async_trait]
pub trait Handler: Send + Sync {
    /// Handles one request.
    ///
    /// Returning [`AppError`] produces the workspace JSON error envelope.
    async fn handle(
        &self,
        request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError>;
}
