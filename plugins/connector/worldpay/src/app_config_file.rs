use serde::Deserialize;

use crate::worldpay_settings::WorldpaySettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Worldpay
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[worldpay]` section.
    #[serde(default)]
    pub worldpay: Option<WorldpaySettings>,
}
