use bytes::Bytes;
use errors::{AppError, ErrorKind};
use http::{HeaderValue, StatusCode, header};

/// JSON error envelope used by every backend.
///
/// The wire shape is `{"error":{"code":"...","message":"..."}}`.
#[derive(Debug, Clone)]
pub struct ErrorResponse {
    status: StatusCode,
    code: String,
    message: String,
}

impl ErrorResponse {
    /// Builds an envelope from an [`AppError`], using the error kind's HTTP status.
    #[must_use]
    pub fn new(error: AppError) -> Self {
        let status = StatusCode::from_u16(error.kind().status())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        let code = error.code();
        let message = match &error {
            AppError::Request { message, .. }
            | AppError::Coded { message, .. }
            | AppError::Configuration(message)
            | AppError::Storage(message)
            | AppError::Crypto(message)
            | AppError::Internal(message) => message.clone(),
        };
        Self {
            status,
            code,
            message,
        }
    }

    /// Overrides the HTTP status, used for `405` and `413` responses that do not map one-to-one
    /// onto an [`ErrorKind`].
    #[must_use]
    pub fn with_status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    /// HTTP status of this envelope.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// Stable machine-readable code.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Human-readable message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Serialized JSON body.
    #[must_use]
    pub fn body(&self) -> Bytes {
        let value = serde_json::json!({
            "error": {
                "code": self.code,
                "message": self.message,
            }
        });
        match serde_json::to_vec(&value) {
            Ok(bytes) => Bytes::from(bytes),
            Err(_) => Bytes::from_static(
                br#"{"error":{"code":"INTERNAL","message":"failed to encode error"}}"#,
            ),
        }
    }

    /// Builds the complete HTTP response.
    #[must_use]
    pub fn into_http(self) -> http::Response<Bytes> {
        let status = self.status;
        let body = self.body();
        let mut response = http::Response::new(body);
        *response.status_mut() = status;
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        response
    }

    /// Builds the method-not-allowed envelope and adds an `Allow` header.
    #[must_use]
    pub fn method_not_allowed(methods: &[crate::Method], path: &str) -> http::Response<Bytes> {
        let mut response = Self::new(AppError::coded(
            ErrorKind::BadRequest,
            "METHOD_NOT_ALLOWED",
            format!("method not allowed for {path}"),
        ))
        .with_status(StatusCode::METHOD_NOT_ALLOWED)
        .into_http();

        let allow = methods
            .iter()
            .map(|method| method.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        if let Ok(value) = HeaderValue::from_str(&allow) {
            response.headers_mut().insert(header::ALLOW, value);
        }
        response
    }
}
