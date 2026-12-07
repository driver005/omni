use bytes::Bytes;
use errors::AppError;

/// Parses and validates JSON request bodies.
#[derive(Debug, Default, Clone, Copy)]
pub struct JsonBody;

impl JsonBody {
    /// Deserializes the fully buffered body.
    pub fn parse<T: serde::de::DeserializeOwned>(
        &self,
        request: &http::Request<Bytes>,
    ) -> Result<T, AppError> {
        if request.body().is_empty() {
            return Err(AppError::bad_request("request body is required"));
        }
        serde_json::from_slice(request.body()).map_err(AppError::from)
    }
}
