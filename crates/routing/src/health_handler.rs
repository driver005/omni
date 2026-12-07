use bytes::Bytes;
use errors::AppError;

use crate::Handler;

/// Built-in liveness handler returning `{"status":"ok"}`.
#[derive(Debug, Default, Clone, Copy)]
pub struct HealthHandler;

impl HealthHandler {
    /// Creates the handler.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl Handler for HealthHandler {
    async fn handle(
        &self,
        _request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError> {
        let mut response = http::Response::new(Bytes::from_static(br#"{"status":"ok"}"#));
        response.headers_mut().insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("application/json"),
        );
        Ok(response)
    }
}
