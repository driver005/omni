//! Typed API calls with the upstream failure taxonomy.
//!
//! The reference maps a 404 to "not found", an upstream 400 to a client error and everything else
//! (transport, 5xx, parse) to a 500 that names the endpoint. [`api`] and [`api_missing`] keep that
//! mapping in one place so handlers read like the reference functions.

use serde_json::Value;

use crate::error::AppError;

use super::error::UpstreamError;
use super::source::ApiSource;

/// Fetches one JSON document; failures get the endpoint label for the 500 message.
///
/// # Errors
///
/// Returns a not-found, client or internal error as classified by [`failure`].
pub async fn api<S: ApiSource + ?Sized>(
    source: &S,
    label: &str,
    path: &str,
    query: Vec<(String, String)>,
) -> Result<Value, UpstreamError> {
    source
        .api_json(path, query)
        .await
        .map_err(|error| failure(label, error))
}

/// Fetches one JSON document, answering `missing` when the API says 404.
///
/// # Errors
///
/// Returns [`UpstreamError::NotFound`] for a 404 and the [`api`] classification otherwise.
pub async fn api_missing<S: ApiSource + ?Sized>(
    source: &S,
    label: &str,
    path: &str,
    query: Vec<(String, String)>,
    missing: &str,
) -> Result<Value, UpstreamError> {
    match source.api_json(path, query).await {
        Ok(value) => Ok(value),
        Err(AppError::BadRequest(message)) if message.contains("404") => {
            Err(UpstreamError::not_found(missing))
        }
        Err(error) => Err(failure(label, error)),
    }
}

/// Fetches one site page, answering `missing` when the page is gone.
///
/// # Errors
///
/// Returns a not-found, client or internal error as classified by [`failure`].
pub async fn site<S: ApiSource + ?Sized>(
    source: &S,
    label: &str,
    path: &str,
    missing: &str,
) -> Result<String, UpstreamError> {
    match source.site_html(path).await {
        Ok(html) => Ok(html),
        Err(AppError::BadRequest(message)) if message.contains("404") => {
            Err(UpstreamError::not_found(missing))
        }
        Err(error) => Err(failure(label, error)),
    }
}

/// Classifies an internal error for the wire format, using `label` in the 500 message.
#[must_use]
pub fn failure(label: &str, error: AppError) -> UpstreamError {
    match error {
        AppError::NotFound(message) => UpstreamError::not_found(message),
        AppError::BadRequest(message) if message.contains("404") => {
            UpstreamError::not_found(format!("{label}: not found on Kleinanzeigen"))
        }
        AppError::BadRequest(message) => {
            UpstreamError::client(format!("kleinanzeigen rejected the request: {message}"))
        }
        other => UpstreamError::internal(format!("kleinanzeigen {label} failed: {other}")),
    }
}
