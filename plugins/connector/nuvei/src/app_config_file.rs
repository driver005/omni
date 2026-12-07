use serde::Deserialize;

use crate::nuvei_settings::NuveiSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Nuvei
/// section lives here because the connector-specific fields are not part of the shared settings
/// crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[nuvei]` section.
    #[serde(default)]
    pub nuvei: Option<NuveiSettings>,
}
