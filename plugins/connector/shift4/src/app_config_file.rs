use serde::Deserialize;

use crate::shift4_settings::Shift4Settings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Shift4
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[shift4]` section.
    #[serde(default)]
    pub shift4: Option<Shift4Settings>,
}
