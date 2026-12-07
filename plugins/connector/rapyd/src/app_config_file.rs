use serde::Deserialize;

use crate::rapyd_settings::RapydSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Rapyd
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[rapyd]` section.
    #[serde(default)]
    pub rapyd: Option<RapydSettings>,
}
