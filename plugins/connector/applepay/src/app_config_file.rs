use serde::Deserialize;

use crate::applepay_settings::ApplePaySettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Apple Pay
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[applepay]` section.
    #[serde(default)]
    pub applepay: Option<ApplePaySettings>,
}
