//! HTTP transport for the control-plane REST surface.

use std::time::Duration;

use errors::{AppError, ErrorKind};
use reqwest::Response;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::client_config::ClientConfig;

/// Bearer-authenticated JSON transport with a fixed request timeout.
#[derive(Debug, Clone)]
pub struct HttpTransport {
    client: reqwest::Client,
    base_url: String,
    token: String,
    timeout: Duration,
}

impl HttpTransport {
    /// Builds a transport from the configured engine URL, token, and timeout.
    #[must_use]
    pub fn new(config: &ClientConfig) -> Self {
        Self {
            client: reqwest::Client::new(),
            base_url: config.engine_url().trim_end_matches('/').to_owned(),
            token: config.api_token().to_owned(),
            timeout: Duration::from_secs(config.timeout_secs()),
        }
    }

    /// Sends `GET` to `path` and deserializes the JSON response.
    pub async fn get_json<T>(&self, path: &str) -> Result<T, AppError>
    where
        T: DeserializeOwned,
    {
        let mut request = self.client.get(self.url(path)).timeout(self.timeout);
        if !self.token.is_empty() {
            request = request.bearer_auth(&self.token);
        }
        let response = request.send().await.map_err(Self::transport_error)?;
        self.decode(response).await
    }

    /// Sends `PUT` with a JSON body and discards the response body.
    pub async fn put_json<B: Serialize>(&self, path: &str, body: &B) -> Result<(), AppError> {
        let mut request = self
            .client
            .put(self.url(path))
            .timeout(self.timeout)
            .json(body);
        if !self.token.is_empty() {
            request = request.bearer_auth(&self.token);
        }
        let response = request.send().await.map_err(Self::transport_error)?;
        let status = response.status().as_u16();
        let text = response.text().await.map_err(AppError::internal)?;
        Self::check_status(status, &text)
    }

    /// Sends `POST` with a JSON body to `path` and deserializes the response.
    pub async fn post_json<B, T>(&self, path: &str, body: &B) -> Result<T, AppError>
    where
        B: Serialize,
        T: DeserializeOwned,
    {
        let mut request = self
            .client
            .post(self.url(path))
            .timeout(self.timeout)
            .json(body);
        if !self.token.is_empty() {
            request = request.bearer_auth(&self.token);
        }
        let response = request.send().await.map_err(Self::transport_error)?;
        self.decode(response).await
    }

    /// Accepts any 2xx status and maps every other status to a categorized error
    /// carrying the response body.
    pub fn check_status(status: u16, body: &str) -> Result<(), AppError> {
        if (200..300).contains(&status) {
            Ok(())
        } else {
            Err(AppError::request(
                Self::kind_for_status(status),
                format!("HTTP {status}: {body}"),
            ))
        }
    }

    fn url(&self, path: &str) -> String {
        let path = path.trim_start_matches('/');
        format!("{}/{path}", self.base_url)
    }

    async fn decode<T>(&self, response: Response) -> Result<T, AppError>
    where
        T: DeserializeOwned,
    {
        let status = response.status().as_u16();
        let body = response.text().await.map_err(AppError::internal)?;
        Self::check_status(status, &body)?;
        serde_json::from_str(&body)
            .map_err(|error| AppError::internal(format!("invalid JSON response: {error}")))
    }

    fn transport_error(error: reqwest::Error) -> AppError {
        AppError::request(ErrorKind::Unavailable, error.to_string())
    }

    fn kind_for_status(status: u16) -> ErrorKind {
        match status {
            400 => ErrorKind::BadRequest,
            401 => ErrorKind::Unauthorized,
            403 => ErrorKind::Forbidden,
            404 => ErrorKind::NotFound,
            409 => ErrorKind::Conflict,
            422 => ErrorKind::Unprocessable,
            503 => ErrorKind::Unavailable,
            _ => ErrorKind::Internal,
        }
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;

    use super::HttpTransport;

    #[test]
    fn accepts_2xx_statuses() {
        assert!(HttpTransport::check_status(200, "{}").is_ok());
        assert!(HttpTransport::check_status(201, "{}").is_ok());
        assert!(HttpTransport::check_status(204, "").is_ok());
    }

    #[test]
    fn maps_client_errors_and_keeps_the_body() {
        let error = HttpTransport::check_status(401, "bad token").expect_err("401");
        assert_eq!(error.kind(), ErrorKind::Unauthorized);
        assert!(error.to_string().contains("bad token"));

        let error = HttpTransport::check_status(404, "missing").expect_err("404");
        assert_eq!(error.kind(), ErrorKind::NotFound);

        let error = HttpTransport::check_status(409, "conflict").expect_err("409");
        assert_eq!(error.kind(), ErrorKind::Conflict);
    }

    #[test]
    fn maps_server_errors() {
        let error = HttpTransport::check_status(500, "boom").expect_err("500");
        assert_eq!(error.kind(), ErrorKind::Internal);

        let error = HttpTransport::check_status(503, "down").expect_err("503");
        assert_eq!(error.kind(), ErrorKind::Unavailable);
    }
}
