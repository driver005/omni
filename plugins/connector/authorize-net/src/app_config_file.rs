use serde::Deserialize;

use crate::authorize_net_settings::AuthorizeNetSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Authorize.net
/// section lives here because the connector-specific fields are not part of the shared settings
/// crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[authorize_net]` section.
    #[serde(default)]
    pub authorize_net: Option<AuthorizeNetSettings>,
}
