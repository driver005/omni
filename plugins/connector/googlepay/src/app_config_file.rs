use serde::Deserialize;

use crate::googlepay_settings::GooglePaySettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Google Pay
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[googlepay]` section.
    #[serde(default)]
    pub googlepay: Option<GooglePaySettings>,
}
