use serde::Deserialize;

use crate::adyen_settings::AdyenSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Adyen
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[adyen]` section.
    #[serde(default)]
    pub adyen: Option<AdyenSettings>,
}
