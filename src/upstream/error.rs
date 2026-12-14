//! HTTP envelope of the upstream routes.
//!
//! The reference server answers validation failures with
//! `{"error": "Invalid parameters: <field>: <msg>; ...", "errors": {"<field>": ["<msg>"]}}`, other
//! client failures with `{"error": "<message>"}`, unknown entities with 404 and transport failures
//! with 500. [`UpstreamError`] keeps those four cases apart while [`crate::error::AppError`] stays
//! the internal error type.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::ser::{Serialize, SerializeMap, Serializer};
use serde_json::json;

use crate::error::AppError;
/// One upstream-route failure, rendered in the reference wire format.
#[derive(Debug)]
pub enum UpstreamError {
    /// Query validation failed: 400 with the field map.
    Invalid {
        /// Every failing `(field, message)` pair, in the order the schema found them.
        entries: Vec<(String, String)>,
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
            entries: vec![(field.to_owned(), message.into())],
        }
    }

    /// Validation failures of several query parameters, in the order the schema found them.
    #[must_use]
    pub fn invalid_entries(entries: Vec<(String, String)>) -> Self {
        Self::Invalid { entries }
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

/// The `error` line of the validation envelope: every failure, joined by `"; "`.
fn invalid_message(entries: &[(String, String)]) -> String {
    let joined = entries
        .iter()
        .map(|(field, message)| format!("{field}: {message}"))
        .collect::<Vec<_>>()
        .join("; ");
    format!("Invalid parameters: {joined}")
}

/// The `errors` object of the validation envelope, with the fields in first-failure order.
///
/// A `serde_json::Map` sorts its keys, so the entries are written by hand to keep the order the
/// schema found them in.
#[derive(Debug)]
struct FieldErrors(Vec<(String, Vec<String>)>);

impl FieldErrors {
    /// Groups the `(field, message)` pairs, keeping each field at its first failure.
    fn new(entries: Vec<(String, String)>) -> Self {
        let mut groups: Vec<(String, Vec<String>)> = Vec::new();
        for (field, message) in entries {
            match groups.iter_mut().find(|(known, _)| *known == field) {
                Some((_, messages)) => messages.push(message),
                None => groups.push((field, vec![message])),
            }
        }
        Self(groups)
    }
}

impl Serialize for FieldErrors {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (field, messages) in &self.0 {
            map.serialize_entry(field, messages)?;
        }
        map.end()
    }
}

/// Body of a 400 validation failure.
#[derive(Debug, serde::Serialize)]
struct InvalidBody {
    error: String,
    errors: FieldErrors,
}

impl IntoResponse for UpstreamError {
    fn into_response(self) -> Response {
        match self {
            Self::Invalid { entries } => (
                StatusCode::BAD_REQUEST,
                Json(InvalidBody {
                    error: invalid_message(&entries),
                    errors: FieldErrors::new(entries),
                }),
            )
                .into_response(),
            Self::Client(message) => {
                (StatusCode::BAD_REQUEST, Json(json!({"error": message}))).into_response()
            }
            Self::NotFound(message) => {
                (StatusCode::NOT_FOUND, Json(json!({"error": message}))).into_response()
            }
            Self::Internal(message) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error": message})),
            )
                .into_response(),
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::response::IntoResponse;
    use serde_json::Value;

    use super::UpstreamError;

    async fn body_of(error: UpstreamError) -> Value {
        let response = error.into_response();
        assert_eq!(response.status().as_u16(), 400);
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .expect("body");
        serde_json::from_slice(&bytes).expect("json")
    }

    #[tokio::test]
    async fn renders_the_validation_envelope() {
        let body = body_of(UpstreamError::invalid(
            "page_size",
            "Must be one of: 1..100.",
        ))
        .await;
        assert_eq!(
            body,
            serde_json::json!({
                "error": "Invalid parameters: page_size: Must be one of: 1..100.",
                "errors": {"page_size": ["Must be one of: 1..100."]},
            })
        );
    }

    #[tokio::test]
    async fn renders_every_failing_field_in_order() {
        let error = UpstreamError::invalid_entries(vec![
            ("foo".to_owned(), "Unknown field.".to_owned()),
            ("page_size".to_owned(), "Not a valid integer.".to_owned()),
            ("foo".to_owned(), "Second message.".to_owned()),
        ]);
        let response = error.into_response();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
            .await
            .expect("body");
        let text = String::from_utf8(bytes.to_vec()).expect("utf8");
        assert_eq!(
            text,
            r#"{"error":"Invalid parameters: foo: Unknown field.; page_size: Not a valid integer.; foo: Second message.","errors":{"foo":["Unknown field.","Second message."],"page_size":["Not a valid integer."]}}"#
        );
    }

    #[tokio::test]
    async fn keeps_client_errors_single_message() {
        let body = body_of(UpstreamError::client("min_price is above max_price.")).await;
        assert_eq!(
            body,
            serde_json::json!({"error": "min_price is above max_price."})
        );
    }

    #[test]
    fn maps_internal_errors() {
        assert_eq!(
            UpstreamError::from(crate::error::AppError::NotFound("x".to_owned())).status(),
            axum::http::StatusCode::NOT_FOUND
        );
    }
}
