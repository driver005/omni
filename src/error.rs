use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

/// Every failure the application can return.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Invalid configuration.
    #[error(transparent)]
    Config(#[from] crate::config::errors::ConfigError),
    /// Storage failure.
    #[error("storage error: {0}")]
    Database(#[from] sea_orm::DbErr),
    /// Upstream request failure.
    #[error("request error: {0}")]
    Http(#[from] reqwest::Error),
    /// The requested resource does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The caller sent something unusable.
    #[error("bad request: {0}")]
    BadRequest(String),
    /// The upstream site blocked the request or the crawler is paused.
    #[error("blocked: {0}")]
    Blocked(String),
    /// The upstream page did not match the expected markup.
    #[error("parse error: {0}")]
    Parse(String),
    /// The configured AI backend failed.
    #[error("ai error: {0}")]
    Ai(String),
    /// Filesystem or process failure.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl AppError {
    /// Stable machine code for the JSON envelope.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Config(_) => "CONFIG",
            Self::Database(_) => "STORAGE",
            Self::Http(_) => "UPSTREAM",
            Self::NotFound(_) => "NOT_FOUND",
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::Blocked(_) => "BLOCKED",
            Self::Parse(_) => "PARSE",
            Self::Ai(_) => "AI",
            Self::Io(_) => "IO",
        }
    }

    fn status(&self) -> StatusCode {
        match self {
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::BadRequest(_) | Self::Parse(_) => StatusCode::BAD_REQUEST,
            Self::Config(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Database(_) | Self::Http(_) | Self::Ai(_) | Self::Io(_) => {
                StatusCode::BAD_GATEWAY
            }
            Self::Blocked(_) => StatusCode::TOO_MANY_REQUESTS,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = Json(json!({
            "error": { "code": self.code(), "message": self.to_string() }
        }));
        (self.status(), body).into_response()
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        Self::Parse(error.to_string())
    }
}

impl From<url::ParseError> for AppError {
    fn from(error: url::ParseError) -> Self {
        Self::Parse(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::AppError;

    #[test]
    fn not_found_maps_to_404() {
        let error = AppError::NotFound("listing".to_owned());
        assert_eq!(error.code(), "NOT_FOUND");
        assert_eq!(error.status().as_u16(), 404);
    }

    #[test]
    fn bad_request_maps_to_400() {
        assert_eq!(AppError::BadRequest("x".to_owned()).status().as_u16(), 400);
    }
}
