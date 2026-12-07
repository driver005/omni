use serde::Deserialize;

use crate::stripe_settings::StripeSettings;

/// Subset of `APP_CONFIG` that this worker reads directly.
///
/// The shared [`settings::SettingsLoader`] reads the worker and auth sections; the Stripe
/// section lives here because the connector-specific fields are not part of the shared
/// settings crate.
#[derive(Debug, Default, Deserialize)]
pub struct AppConfigFile {
    /// Optional `[stripe]` section.
    #[serde(default)]
    pub stripe: Option<StripeSettings>,
}
