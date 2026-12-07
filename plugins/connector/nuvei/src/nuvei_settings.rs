use serde::{Deserialize, Serialize};

use crate::nuvei_settings_builder::NuveiSettingsBuilder;

/// Nuvei credentials and endpoint selection for the connector worker.
///
/// Merchant credentials are loaded from configuration or from `NUVEI_MERCHANT_ID`,
/// `NUVEI_MERCHANT_SITE_ID`, and `NUVEI_SECRET_KEY`. The secret key is never exposed through
/// `Debug`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NuveiSettings {
    /// Merchant id sent with every request.
    pub merchant_id: String,
    /// Merchant site id sent with every request.
    pub merchant_site_id: String,
    /// Secret key used to authenticate the merchant.
    pub secret_key: String,
    /// Provider API root, without a trailing slash.
    pub base_url: String,
    /// Whether the manifest advertises a sandbox endpoint.
    pub sandbox: bool,
}

impl Default for NuveiSettings {
    fn default() -> Self {
        Self {
            merchant_id: String::new(),
            merchant_site_id: String::new(),
            secret_key: String::new(),
            base_url: connector_nuvei::DEFAULT_NUVEI_BASE_URL.to_owned(),
            sandbox: true,
        }
    }
}

impl NuveiSettings {
    /// Starts a settings builder.
    #[must_use]
    pub fn builder() -> NuveiSettingsBuilder {
        NuveiSettingsBuilder::new()
    }

    /// Validates the credentials and endpoint.
    pub fn validate(&self) -> Result<(), errors::AppError> {
        if self.merchant_id.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "NUVEI_MERCHANT_ID is required".to_owned(),
            ));
        }
        if self.merchant_site_id.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "NUVEI_MERCHANT_SITE_ID is required".to_owned(),
            ));
        }
        if self.secret_key.trim().is_empty() {
            return Err(errors::AppError::Configuration(
                "NUVEI_SECRET_KEY is required".to_owned(),
            ));
        }
        let base = self.base_url.trim();
        if base.is_empty() || !(base.starts_with("https://") || base.starts_with("http://")) {
            return Err(errors::AppError::Configuration(
                "NUVEI_BASE_URL must start with http:// or https://".to_owned(),
            ));
        }
        Ok(())
    }
}

impl std::fmt::Debug for NuveiSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("NuveiSettings")
            .field("merchant_id", &self.merchant_id)
            .field("merchant_site_id", &self.merchant_site_id)
            .field("secret_key", &"<redacted>")
            .field("base_url", &self.base_url)
            .field("sandbox", &self.sandbox)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::NuveiSettings;

    #[test]
    fn rejects_missing_merchant_id() {
        let error = NuveiSettings::default()
            .validate()
            .expect_err("merchant id");
        assert!(error.to_string().contains("NUVEI_MERCHANT_ID"));
    }

    #[test]
    fn rejects_missing_merchant_site_id() {
        let error = NuveiSettings::builder()
            .merchant_id("merchant-1")
            .build()
            .expect_err("merchant site id");
        assert!(error.to_string().contains("NUVEI_MERCHANT_SITE_ID"));
    }

    #[test]
    fn rejects_missing_secret_key() {
        let error = NuveiSettings::builder()
            .merchant_id("merchant-1")
            .merchant_site_id("site-1")
            .build()
            .expect_err("secret key");
        assert!(error.to_string().contains("NUVEI_SECRET_KEY"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = NuveiSettings::builder()
            .merchant_id("merchant-1")
            .merchant_site_id("site-1")
            .secret_key("secret")
            .base_url("ppp-test.nuvei.com/ppp")
            .build()
            .expect_err("base url");
        assert!(error.to_string().contains("NUVEI_BASE_URL"));
    }

    #[test]
    fn debug_redacts_the_secret_key() {
        let settings = NuveiSettings::builder()
            .merchant_id("merchant-1")
            .merchant_site_id("site-1")
            .secret_key("nuvei_secret_key")
            .build()
            .expect("settings");
        let rendered = format!("{settings:?}");
        assert!(!rendered.contains("nuvei_secret_key"));
        assert!(rendered.contains("<redacted>"));
    }
}
