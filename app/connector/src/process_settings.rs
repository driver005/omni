use std::collections::BTreeMap;

use errors::AppError;

use crate::settings_source::SettingsSource;

/// Reads credentials from the process environment and the `APP_CONFIG` file.
///
/// The file is read once when the source is built, so a running worker never re-parses it and a
/// malformed file fails at startup with the path in the message.
#[derive(Debug, Clone, Default)]
pub struct ProcessSettings {
    document: Option<toml::Value>,
}

impl ProcessSettings {
    /// Reads `APP_CONFIG` when the variable is set.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when the file is unreadable, not valid TOML, or not a table.
    pub fn load() -> Result<Self, AppError> {
        let Some(path) = std::env::var("APP_CONFIG")
            .ok()
            .filter(|value| !value.is_empty())
        else {
            return Ok(Self::default());
        };
        if !std::path::Path::new(&path).exists() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|error| AppError::Configuration(format!("{path}: {error}")))?;
        let document: toml::Value = toml::from_str(&text)
            .map_err(|error| AppError::Configuration(format!("{path}: {error}")))?;
        Ok(Self {
            document: Some(document),
        })
    }

    /// Builds a source from an already parsed document.
    #[must_use]
    pub fn with_document(document: toml::Value) -> Self {
        Self {
            document: Some(document),
        }
    }
}

impl SettingsSource for ProcessSettings {
    fn var(&self, name: &str) -> Option<String> {
        std::env::var(name).ok()
    }

    fn section(&self, provider_id: &str) -> Option<BTreeMap<String, String>> {
        let table = self.document.as_ref()?.get(provider_id)?.as_table()?;
        let mut values = BTreeMap::new();
        for (key, value) in table {
            let rendered = match value {
                toml::Value::String(text) => text.clone(),
                toml::Value::Boolean(flag) => flag.to_string(),
                toml::Value::Integer(number) => number.to_string(),
                toml::Value::Float(number) => number.to_string(),
                toml::Value::Array(_) | toml::Value::Table(_) | toml::Value::Datetime(_) => {
                    continue;
                }
            };
            values.insert(key.clone(), rendered);
        }
        Some(values)
    }
}

#[cfg(test)]
mod tests {
    use crate::process_settings::ProcessSettings;
    use crate::settings_source::SettingsSource;

    #[test]
    fn renders_config_values_as_text() {
        let document: toml::Value = toml::from_str(
            "[adyen]\napi_key = \"k\"\nbase_url = \"https://a.test\"\nsandbox = false\n",
        )
        .expect("toml");
        let source = ProcessSettings::with_document(document);
        let section = source.section("adyen").expect("section");
        assert_eq!(section["api_key"], "k");
        assert_eq!(section["sandbox"], "false");
        assert!(source.section("stripe").is_none());
    }
}
