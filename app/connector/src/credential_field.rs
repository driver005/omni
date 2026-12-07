use crate::credential_kind::CredentialKind;

/// One declared credential of a provider.
///
/// The declaration is the single source of truth for the environment variable names, the config
/// key, the default, and whether the value must be redacted. The loader derives everything else
/// from it, so adding a provider never adds loader code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CredentialField {
    key: &'static str,
    env: &'static [&'static str],
    kind: CredentialKind,
    secret: bool,
    required: bool,
    default: Option<&'static str>,
}

impl CredentialField {
    /// Declares a redacted text credential such as an API key.
    #[must_use]
    pub const fn secret(key: &'static str, env: &'static [&'static str]) -> Self {
        Self {
            key,
            env,
            kind: CredentialKind::Text,
            secret: true,
            required: true,
            default: None,
        }
    }

    /// Declares a non-secret text credential.
    #[must_use]
    pub const fn plain(key: &'static str, env: &'static [&'static str]) -> Self {
        Self {
            key,
            env,
            kind: CredentialKind::Text,
            secret: false,
            required: false,
            default: None,
        }
    }

    /// Declares an endpoint credential validated as an absolute HTTP URL.
    #[must_use]
    pub const fn url(key: &'static str, env: &'static [&'static str]) -> Self {
        Self {
            key,
            env,
            kind: CredentialKind::Url,
            secret: false,
            required: true,
            default: None,
        }
    }

    /// Declares a boolean flag credential.
    #[must_use]
    pub const fn flag(key: &'static str, env: &'static [&'static str]) -> Self {
        Self {
            key,
            env,
            kind: CredentialKind::Flag,
            secret: false,
            required: false,
            default: Some("true"),
        }
    }

    /// Marks the credential as required.
    #[must_use]
    pub const fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Marks the credential as optional.
    #[must_use]
    pub const fn optional(mut self) -> Self {
        self.required = false;
        self
    }

    /// Sets the value used when neither the config file nor the environment provides one.
    #[must_use]
    pub const fn default(mut self, value: &'static str) -> Self {
        self.default = Some(value);
        self
    }

    /// Config key and env-suffix name.
    #[must_use]
    pub fn key(&self) -> &'static str {
        self.key
    }

    /// Environment variables read in order; the first one set wins.
    #[must_use]
    pub fn env(&self) -> &'static [&'static str] {
        self.env
    }

    /// Primary environment variable used in error messages.
    #[must_use]
    pub fn primary_env(&self) -> &'static str {
        self.env.first().copied().unwrap_or(self.key)
    }

    /// Parsing and validation rule.
    #[must_use]
    pub fn kind(&self) -> CredentialKind {
        self.kind
    }

    /// Whether the value must be redacted in `Debug` output.
    #[must_use]
    pub fn is_secret(&self) -> bool {
        self.secret
    }

    /// Whether a value must be present.
    #[must_use]
    pub fn is_required(&self) -> bool {
        self.required
    }

    /// Declared fallback value.
    #[must_use]
    pub fn default_value(&self) -> Option<&'static str> {
        self.default
    }
}
