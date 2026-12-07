use std::collections::{BTreeMap, BTreeSet};

use crate::core::ConnectorError;

/// Validated credential values for one provider, loaded from config and the environment.
///
/// Values are keyed by credential name rather than by environment variable, so provider code
/// never reads the process environment. [`std::fmt::Debug`] prints every secret as redacted.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Credentials {
    values: BTreeMap<&'static str, String>,
    secrets: BTreeSet<&'static str>,
}

impl Credentials {
    /// Creates an empty credential set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores one value, marking it secret when `secret` is set.
    pub fn insert(&mut self, key: &'static str, value: impl Into<String>, secret: bool) {
        if secret {
            self.secrets.insert(key);
        }
        self.values.insert(key, value.into());
    }

    /// Returns a value that must be present and non-empty.
    ///
    /// # Errors
    ///
    /// Returns an internal connector error when the value is missing or blank; the loader
    /// rejects those before a connector is built.
    pub fn required(&self, key: &str) -> Result<&str, ConnectorError> {
        self.values
            .get(key)
            .map(String::as_str)
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| {
                ConnectorError::new(
                    "missing_credential",
                    format!("credential {key} is required"),
                    false,
                )
            })
    }

    /// Returns a value, defaulting to an empty string when it was not declared.
    #[must_use]
    pub fn text(&self, key: &str) -> &str {
        self.values.get(key).map_or("", String::as_str)
    }

    /// Parses a boolean flag.
    ///
    /// # Errors
    ///
    /// Returns an internal connector error when the stored value is not a boolean form.
    pub fn flag(&self, key: &str) -> Result<bool, ConnectorError> {
        match self.text(key) {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(ConnectorError::new(
                "invalid_credential",
                format!("credential {key} is not a boolean: {other}"),
                false,
            )),
        }
    }

    /// Parses a boolean flag, falling back when it is absent or unparsable.
    #[must_use]
    pub fn flag_or(&self, key: &str, fallback: bool) -> bool {
        self.flag(key).unwrap_or(fallback)
    }

    /// Whether a key holds a secret value.
    #[must_use]
    pub fn is_secret(&self, key: &str) -> bool {
        self.secrets.contains(key)
    }

    /// Declared keys in sorted order.
    pub fn keys(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.values.keys().copied()
    }
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut values = formatter.debug_map();
        for (key, value) in &self.values {
            if self.secrets.contains(key) {
                values.entry(key, &"<redacted>");
            } else {
                values.entry(key, value);
            }
        }
        values.finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::credentials::Credentials;

    fn credentials() -> Credentials {
        let mut credentials = Credentials::new();
        credentials.insert("api_key", "sk_live_secret", true);
        credentials.insert("base_url", "https://api.example.test", false);
        credentials.insert("sandbox", "false", false);
        credentials
    }

    #[test]
    fn reads_required_and_typed_values() {
        let credentials = credentials();
        assert_eq!(
            credentials.required("api_key").expect("key"),
            "sk_live_secret"
        );
        assert_eq!(credentials.text("base_url"), "https://api.example.test");
        assert!(!credentials.flag("sandbox").expect("flag"));
        assert!(credentials.flag("absent").is_err());
        assert!(credentials.flag_or("absent", true));
    }

    #[test]
    fn rejects_blank_required_values() {
        let mut credentials = Credentials::new();
        credentials.insert("api_key", "   ", true);
        let error = credentials.required("api_key").expect_err("blank");
        assert_eq!(error.code(), "missing_credential");
        assert!(!error.retryable());
    }

    #[test]
    fn debug_redacts_declared_secrets() {
        let rendered = format!("{:?}", credentials());
        assert!(!rendered.contains("sk_live_secret"));
        assert!(rendered.contains("<redacted>"));
        assert!(rendered.contains("https://api.example.test"));
    }
}
