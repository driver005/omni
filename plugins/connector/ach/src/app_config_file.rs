use crate::ach_settings::AchSettings;

/// Root of the optional `APP_CONFIG` TOML file.
#[derive(Debug, Default, Clone, serde::Deserialize)]
pub struct AppConfigFile {
    /// Optional `[ach]` section.
    #[serde(default)]
    pub ach: Option<AchSettings>,
}
