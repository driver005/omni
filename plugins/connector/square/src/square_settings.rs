use serde::{Deserialize, Serialize};

use crate::square_settings_builder::SquareSettingsBuilder;

/// Square credentials and endpoint selection for the connector worker.
///
/// The access token is loaded from configuration or `SQUARE_ACCESS_TOKEN` and is never exposed
/// through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SquareSettings {
    /// Sandbox or production access token used as the bearer token.
    pub access_token: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for SquareSettings {
    fn default() -> Self {
        Self {
            access_token: String::new(),
            base_url: connector_square::DEFAULT_SQUARE_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl SquareSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> SquareSettingsBuilder {
        SquareSettingsBuilder::new()
    }

    /// Validates the token and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.access_token.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "SQUARE_ACCESS_TOKEN is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "SQUARE_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for SquareSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SquareSettings")
            .field("access_token", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::SquareSettings;

    #[test]
    fn rejects_missing_access_token() {
        let error = SquareSettings::default().validate().expect_err("token");
        assert!(error.to_string().contains("SQUARE_ACCESS_TOKEN"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = SquareSettings::builder()
            .access_token("sq0atp-test")
            .base_url("connect.squareup.com")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("SQUARE_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_access_token() {
        let settings = SquareSettings::builder()
            .access_token("sq0atp-secret-token")
            .build()
            .expect("settings");

        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("sq0atp-secret-token"));
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("https://connect.squareup.com"));
    }

    #[test]
    fn sandbox_flag_survives_a_debug_render() {
        let settings = SquareSettings::builder()
            .access_token("sq0atp-test")
            .sandbox(false)
            .build()
            .expect("settings");

        assert!(!settings.sandbox);
        assert!(format!("{settings:?}").contains("sandbox: false"));
    }
}
