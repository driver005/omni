//! HTTP envelope of the upstream routes.
//!
//! The reference server answers validation failures with
//! `{"error": "Invalid parameters: <field>: <msg>", "errors": {"<field>": ["<msg>"]}}`, other
//! client failures with `{"error": "<message>"}`, unknown entities with 404 and transport failures
//! with 500. [`UpstreamError`] keeps those four cases apart while [`crate::error::AppError`] stays
//! the internal error type.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use crate::error::AppError;

/// One upstream-route failure, rendered in the reference wire format.
#[derive(Debug)]
pub enum UpstreamError {
    /// Query validation failed: 400 with the field map.
    Invalid {
        /// Query parameter that failed.
        field: String,
        /// Why it failed.
        message: String,
    },
    /// A single-message 400 (bad ref, price order, radius without location, upstream rejection).
    Client(String),
    /// Unknown listing / seller / store / location: 404.
    NotFound(String),
    /// Transport, parse or block failure: 500.
    Internal(String),
}

impl UpstreamError {
    /// Validation failure of one query parameter.
    #[must_use]
    pub fn invalid(field: &str, message: impl Into<String>) -> Self {
        Self::Invalid {
            field: field.to_owned(),
            message: message.into(),
        }
    }

    /// Single-message client error.
    #[must_use]
    pub fn client(message: impl Into<String>) -> Self {
        Self::Client(message.into())
    }

    /// Unknown entity.
    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    /// Everything else.
    #[must_use]
    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }

    /// HTTP status this error maps to.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        match self {
            Self::Invalid { .. } | Self::Client(_) => StatusCode::BAD_REQUEST,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Maps an internal error to the wire format, without the label context.
    #[must_use]
    pub fn from_app(error: &AppError) -> Self {
        match error {
            AppError::NotFound(message) => Self::NotFound(message.clone()),
            AppError::BadRequest(message) => Self::Client(message.clone()),
            other => Self::Internal(other.to_string()),
        }
    }
}

impl From<AppError> for UpstreamError {
    fn from(error: AppError) -> Self {
        match error {
            AppError::NotFound(message) => Self::NotFound(message),
            AppError::BadRequest(message) => Self::Client(message),
            other => Self::Internal(other.to_string()),
        }
    }
}

impl IntoResponse for UpstreamError {
    fn into_response(self) -> Response {
        let (status, body) = match self {
            Self::Invalid { field, message } => (
                StatusCode::BAD_REQUEST,
                json!({
                    "error": format!("Invalid parameters: {field}: {message}"),
                    "errors": { field: [message] },
                }),
            ),
            Self::Client(message) => (StatusCode::BAD_REQUEST, json!({"error": message})),
            Self::NotFound(message) => (StatusCode::NOT_FOUND, json!({"error": message})),
            Self::Internal(message) => {
                (StatusCode::INTERNAL_SERVER_ERROR, json!({"error": message}))
            }
        };
        (status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::response::IntoResponse;

    use super::UpstreamError;

    #[test]
    fn renders_the_validation_envelope() {
        let response =
            UpstreamError::invalid("page_size", "Must be one of: 1..100.").into_response();
        assert_eq!(response.status().as_u16(), 400);
    }

    #[test]
    fn maps_internal_errors() {
        assert_eq!(
            UpstreamError::from(crate::error::AppError::NotFound("x".to_owned())).status(),
            axum::http::StatusCode::NOT_FOUND
        );
    }
}
