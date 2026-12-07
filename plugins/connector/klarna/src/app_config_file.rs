use serde::Deserialize;

use crate::klarna_settings::KlarnaSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Klarna
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[klarna]` section.
    #[serde(default)]
    pub klarna: Option<KlarnaSettings>,
}
