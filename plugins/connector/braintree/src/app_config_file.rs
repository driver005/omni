use serde::Deserialize;

use crate::braintree_settings::BraintreeSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Braintree
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[braintree]` section.
    #[serde(default)]
    pub braintree: Option<BraintreeSettings>,
}
