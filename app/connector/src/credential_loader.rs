use std::sync::Arc;

use errors::AppError;

use crate::credential_field::CredentialField;
use crate::credential_kind::CredentialKind;
use crate::credentials::Credentials;
use crate::process_settings::ProcessSettings;
use crate::provider::Provider;
use crate::settings_source::SettingsSource;

/// Loads and validates the credentials a provider declares.
///
/// Precedence is `APP_CONFIG` section, then the declared environment variables in order, then the
/// declared default. Every failure names the environment variable, matching the messages the
/// per-provider loaders used.
pub struct CredentialLoader {
    source: Arc<dyn SettingsSource>,
}

impl CredentialLoader {
    /// Builds a loader over the process environment and `APP_CONFIG`.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when `APP_CONFIG` cannot be parsed.
    pub fn from_process() -> Result<Self, AppError> {
        Ok(Self {
            source: Arc::new(ProcessSettings::load()?),
        })
    }

    /// Builds a loader over an injected source.
    #[must_use]
    pub fn with_source(source: Arc<dyn SettingsSource>) -> Self {
        Self { source }
    }

    /// Loads every declared credential of `P`.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for a missing required value, a malformed URL, or an
    /// unparsable boolean flag.
    pub fn load<P: Provider>(&self) -> Result<Credentials, AppError> {
        let section = self.source.section(P::ID);
        let mut credentials = Credentials::new();
        for field in P::CREDENTIALS {
            let raw = self.raw_value(field, section.as_ref());
            let normalized = Self::normalize(field, raw)?;
            credentials.insert(field.key(), normalized, field.is_secret());
        }
        Ok(credentials)
    }

    fn raw_value(
        &self,
        field: &CredentialField,
        section: Option<&std::collections::BTreeMap<String, String>>,
    ) -> Option<String> {
        if let Some(value) = section.and_then(|values| values.get(field.key())) {
            return Some(value.clone());
        }
        for name in field.env() {
            if let Some(value) = self.source.var(name) {
                if field.kind() == CredentialKind::Url && value.trim().is_empty() {
                    continue;
                }
                return Some(value);
            }
        }
        field.default_value().map(str::to_owned)
    }

    fn normalize(field: &CredentialField, raw: Option<String>) -> Result<String, AppError> {
        let name = field.primary_env();
        let value = raw.unwrap_or_default();
        match field.kind() {
            CredentialKind::Text => {
                if field.is_required() && value.trim().is_empty() {
                    return Err(AppError::Configuration(format!("{name} is required")));
                }
                Ok(value)
            }
            CredentialKind::Url => {
                let trimmed = value.trim().trim_end_matches('/');
                if trimmed.is_empty() {
                    return Err(AppError::Configuration(format!("{name} is required")));
                }
                if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
                    return Err(AppError::Configuration(format!(
                        "{name} must start with http:// or https://"
                    )));
                }
                Ok(trimmed.to_owned())
            }
            CredentialKind::Flag => {
                let normalized = Self::parse_flag(&value).ok_or_else(|| {
                    AppError::Configuration(format!("{name} must be true or false"))
                })?;
                Ok(normalized.to_string())
            }
        }
    }

    fn parse_flag(value: &str) -> Option<bool> {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Some(true),
            "0" | "false" | "no" | "off" => Some(false),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use crate::credential_loader::CredentialLoader;
    use crate::settings_source::SettingsSource;

    struct FakeSource {
        vars: BTreeMap<String, String>,
        sections: BTreeMap<String, BTreeMap<String, String>>,
    }

    impl FakeSource {
        fn new() -> Self {
            Self {
                vars: BTreeMap::new(),
                sections: BTreeMap::new(),
            }
        }

        fn with_var(mut self, name: &str, value: &str) -> Self {
            self.vars.insert(name.to_owned(), value.to_owned());
            self
        }

        fn with_section(mut self, id: &str, values: BTreeMap<String, String>) -> Self {
            self.sections.insert(id.to_owned(), values);
            self
        }
    }

    impl SettingsSource for FakeSource {
        fn var(&self, name: &str) -> Option<String> {
            self.vars.get(name).cloned()
        }

        fn section(&self, provider_id: &str) -> Option<BTreeMap<String, String>> {
            self.sections.get(provider_id).cloned()
        }
    }

    fn loader(source: FakeSource) -> CredentialLoader {
        CredentialLoader::with_source(Arc::new(source))
    }

    #[test]
    fn parses_boolean_forms() {
        for value in ["1", "true", "TRUE", "yes", "on"] {
            assert_eq!(CredentialLoader::parse_flag(value), Some(true));
        }
        for value in ["0", "false", "FALSE", "no", "off"] {
            assert_eq!(CredentialLoader::parse_flag(value), Some(false));
        }
        assert_eq!(CredentialLoader::parse_flag("sometimes"), None);
    }

    #[test]
    fn rejects_unknown_boolean_names_the_variable() {
        let error = loader(
            FakeSource::new()
                .with_var("ADYEN_API_KEY", "k")
                .with_var("ADYEN_SANDBOX", "sometimes"),
        )
        .load::<crate::providers::adyen::Adyen>()
        .expect_err("flag");
        assert!(
            error
                .to_string()
                .contains("ADYEN_SANDBOX must be true or false")
        );
    }

    #[test]
    fn rejects_missing_required_secret() {
        let error = loader(FakeSource::new().with_var("ADYEN_BASE_URL", "https://a.test"))
            .load::<crate::providers::adyen::Adyen>()
            .expect_err("api key");
        assert!(error.to_string().contains("ADYEN_API_KEY is required"));
    }

    #[test]
    fn rejects_non_http_base_url() {
        let error = loader(
            FakeSource::new()
                .with_var("ADYEN_API_KEY", "k")
                .with_var("ADYEN_BASE_URL", "checkout-test.adyen.com"),
        )
        .load::<crate::providers::adyen::Adyen>()
        .expect_err("url");
        assert!(
            error
                .to_string()
                .contains("ADYEN_BASE_URL must start with http:// or https://")
        );
    }

    #[test]
    fn config_section_wins_over_environment() {
        let mut section = BTreeMap::new();
        section.insert("api_key".to_owned(), "from-file".to_owned());
        let credentials = loader(
            FakeSource::new()
                .with_var("ADYEN_API_KEY", "from-env")
                .with_section("adyen", section),
        )
        .load::<crate::providers::adyen::Adyen>()
        .expect("credentials");
        assert_eq!(credentials.required("api_key").expect("key"), "from-file");
        assert_eq!(
            credentials.text("base_url"),
            "https://checkout-test.adyen.com"
        );
        assert!(credentials.flag("sandbox").expect("sandbox"));
    }

    #[test]
    fn env_alias_is_used_when_the_primary_name_is_absent() {
        let credentials = loader(FakeSource::new().with_var("ADYEN_SECRET_KEY", "alias"))
            .load::<crate::providers::adyen::Adyen>()
            .expect("credentials");
        assert_eq!(credentials.required("api_key").expect("key"), "alias");
    }

    #[test]
    fn debug_never_prints_the_secret() {
        let credentials = loader(FakeSource::new().with_var("ADYEN_API_KEY", "sk_secret"))
            .load::<crate::providers::adyen::Adyen>()
            .expect("credentials");
        let rendered = format!("{credentials:?}");
        assert!(!rendered.contains("sk_secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
