use crate::sepa_settings::SepaSettings;

/// Root of the optional `APP_CONFIG` TOML file.
#[derive(Debug, Default, Clone, serde::Deserialize)]
pub struct AppConfigFile {
    /// Optional `[sepa]` section.
    #[serde(default)]
    pub sepa: Option<SepaSettings>,
}
