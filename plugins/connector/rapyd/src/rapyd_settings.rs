use serde::{Deserialize, Serialize};

use crate::rapyd_settings_builder::RapydSettingsBuilder;

/// Rapyd credentials and endpoint selection for the connector worker.
///
/// The access key and secret key are loaded from configuration or the `RAPYD_ACCESS_KEY` and
/// `RAPYD_SECRET_KEY` environment variables and are never exposed through `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RapydSettings {
    /// Access key sent in the `access_key` header.
    pub access_key: String,
    /// Secret key used to sign each request.
    pub secret_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
}

impl Default for RapydSettings {
    fn default() -> Self {
        Self {
            access_key: String::new(),
            secret_key: String::new(),
            base_url: connector_rapyd::DEFAULT_RAPYD_BASE_URL.to_owned(),
        }
    }
}

impl RapydSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> RapydSettingsBuilder {
        RapydSettingsBuilder::new()
    }

    /// Validates both keys and the endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.access_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "RAPYD_ACCESS_KEY is required".to_owned(),
            ));
        }
        if self.secret_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "RAPYD_SECRET_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "RAPYD_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for RapydSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RapydSettings")
            .field("access_key", &"<redacted>")
            .field("secret_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::RapydSettings;

    #[test]
    fn rejects_missing_access_key() {
        let error = RapydSettings::default().validate().expect_err("access key");
        assert!(error.to_string().contains("RAPYD_ACCESS_KEY"));
    }

    #[test]
    fn rejects_missing_secret_key() {
        let error = RapydSettings::builder()
            .access_key("rapyd_access")
            .build()
            .expect_err("secret key");
        assert!(error.to_string().contains("RAPYD_SECRET_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = RapydSettings::builder()
            .access_key("rapyd_access")
            .secret_key("rapyd_secret")
            .base_url("sandboxapi.rapyd.net/v1")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("RAPYD_BASE_URL"));
    }

    #[test]
    fn debug_redacts_both_keys() {
        let settings = RapydSettings::builder()
            .access_key("rapyd_access_secret")
            .secret_key("rapyd_secret_key")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("rapyd_access_secret"));
        assert!(!rendered.contains("rapyd_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
