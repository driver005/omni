use crate::kind::ErrorKind;

/// Error type shared by every crate in the workspace.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{kind}: {message}")]
    Request { kind: ErrorKind, message: String },
    #[error("{code}: {message}")]
    Coded {
        kind: ErrorKind,
        code: String,
        message: String,
    },
    #[error("configuration error: {0}")]
    Configuration(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error("crypto error: {0}")]
    Crypto(String),
    #[error("internal error: {0}")]
    Internal(String),
}

impl AppError {
    /// Builds a request error of `kind` with a human-readable message.
    #[must_use]
    pub fn request(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self::Request {
            kind,
            message: message.into(),
        }
    }

    /// Builds a bad-request error.
    #[must_use]
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::request(ErrorKind::BadRequest, message)
    }

    /// Builds an unauthorized error.
    #[must_use]
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::request(ErrorKind::Unauthorized, message)
    }

    /// Builds a forbidden error.
    #[must_use]
    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::request(ErrorKind::Forbidden, message)
    }

    /// Builds a not-found error.
    #[must_use]
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::request(ErrorKind::NotFound, message)
    }

    /// Builds a conflict error.
    #[must_use]
    pub fn conflict(message: impl Into<String>) -> Self {
        Self::request(ErrorKind::Conflict, message)
    }

    /// Builds an internal error from any displayable value.
    #[must_use]
    pub fn internal(message: impl std::fmt::Display) -> Self {
        Self::Internal(message.to_string())
    }

    /// Builds a coded request error, used where clients branch on a stable code.
    #[must_use]
    pub fn coded(kind: ErrorKind, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Coded {
            kind,
            code: code.into(),
            message: message.into(),
        }
    }

    /// Category of the error, for status mapping and metrics.
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::Request { kind, .. } | Self::Coded { kind, .. } => *kind,
            Self::Configuration(_) | Self::Internal(_) => ErrorKind::Internal,
            Self::Storage(_) | Self::Crypto(_) => ErrorKind::Internal,
        }
    }

    /// Stable code for the JSON envelope.
    #[must_use]
    pub fn code(&self) -> String {
        match self {
            Self::Coded { code, .. } => code.clone(),
            Self::Request { kind, .. } => kind.as_str().to_owned(),
            Self::Configuration(_) => "CONFIGURATION".to_owned(),
            Self::Storage(_) => "STORAGE".to_owned(),
            Self::Crypto(_) => "CRYPTO".to_owned(),
            Self::Internal(_) => "INTERNAL".to_owned(),
        }
    }
}

impl From<serde_json::Error> for AppError {
    fn from(value: serde_json::Error) -> Self {
        Self::bad_request(format!("invalid JSON: {value}"))
    }
}
