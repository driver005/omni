use bytes::Bytes;
use errors::AppError;

use crate::{ErrorResponse, Handler};

/// Built-in handler that always produces the `404` JSON envelope.
#[derive(Debug, Default, Clone, Copy)]
pub struct NotFoundHandler;

impl NotFoundHandler {
    /// Creates the handler.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl Handler for NotFoundHandler {
    async fn handle(
        &self,
        request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError> {
        let path = request.uri().path();
        Ok(ErrorResponse::new(AppError::not_found(format!("no route for {path}"))).into_http())
    }
}
