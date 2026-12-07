use bytes::Bytes;

/// Decides whether a request may reach its operation.
pub trait Authorizer: Send + Sync {
    /// Returns `Ok(())` when the request is allowed.
    fn authorize(
        &self,
        operation: crate::ApiOperation,
        request: &http::Request<Bytes>,
    ) -> Result<(), errors::AppError>;
}
