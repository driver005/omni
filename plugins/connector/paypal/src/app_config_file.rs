use serde::Deserialize;

use crate::paypal_settings::PayPalSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the PayPal
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[paypal]` section.
    #[serde(default)]
    pub paypal: Option<PayPalSettings>,
}
