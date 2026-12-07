use serde::Deserialize;

use crate::square_settings::SquareSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Square
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[square]` section.
    #[serde(default)]
    pub square: Option<SquareSettings>,
}
