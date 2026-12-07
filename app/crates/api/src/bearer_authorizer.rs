use bytes::Bytes;
use errors::AppError;

use crate::ApiOperation;
use crate::authorizer::Authorizer;

/// Bearer-token gate over the generated REST surface.
///
/// An empty token means "open" mode for local development. Health is always public; result
/// webhooks authenticate with their HMAC signature instead of a bearer token.
#[derive(Debug, Clone, Default)]
pub struct BearerAuthorizer {
    token: Option<String>,
}

impl BearerAuthorizer {
    /// Creates an authorizer; an empty token disables the check.
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        let token = token.into();
        Self {
            token: (!token.is_empty()).then_some(token),
        }
    }

    /// Open mode: every request is allowed.
    #[must_use]
    pub fn open() -> Self {
        Self { token: None }
    }

    fn presented<'a>(&self, request: &'a http::Request<Bytes>) -> Option<&'a str> {
        request
            .headers()
            .get(http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
    }
}

impl Authorizer for BearerAuthorizer {
    fn authorize(
        &self,
        operation: ApiOperation,
        request: &http::Request<Bytes>,
    ) -> Result<(), AppError> {
        if operation.is_public() || operation.is_signature_protected() {
            return Ok(());
        }
        let Some(expected) = self.token.as_deref() else {
            return Ok(());
        };
        match self.presented(request) {
            Some(presented) if presented == expected => Ok(()),
            Some(_) => Err(AppError::forbidden("invalid token")),
            None => Err(AppError::unauthorized("missing bearer token")),
        }
    }
}
