use bytes::Bytes;
use errors::AppError;

/// Builds JSON responses for the REST surface.
#[derive(Debug, Default, Clone, Copy)]
pub struct JsonResponse;

impl JsonResponse {
    /// Serializes `value` with the given status code.
    pub fn build<T: serde::Serialize>(
        &self,
        status: u16,
        value: &T,
    ) -> Result<http::Response<Bytes>, AppError> {
        let body = serde_json::to_vec(value).map_err(AppError::internal)?;
        http::Response::builder()
            .status(status)
            .header(http::header::CONTENT_TYPE, "application/json")
            .body(Bytes::from(body))
            .map_err(AppError::internal)
    }

    /// `200 OK` with a JSON body.
    pub fn ok<T: serde::Serialize>(&self, value: &T) -> Result<http::Response<Bytes>, AppError> {
        self.build(200, value)
    }

    /// `201 Created` with a JSON body.
    pub fn created<T: serde::Serialize>(
        &self,
        value: &T,
    ) -> Result<http::Response<Bytes>, AppError> {
        self.build(201, value)
    }

    /// `204 No Content`.
    pub fn no_content(&self) -> Result<http::Response<Bytes>, AppError> {
        http::Response::builder()
            .status(204)
            .body(Bytes::new())
            .map_err(AppError::internal)
    }
}
