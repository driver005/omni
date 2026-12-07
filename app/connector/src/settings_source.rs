use std::collections::BTreeMap;

/// Origin of credential values.
///
/// Production code reads the process environment and `APP_CONFIG`; tests inject a fixed map so a
/// single test binary never mutates global state.
pub trait SettingsSource: Send + Sync {
    /// Returns one environment variable when it is set.
    fn var(&self, name: &str) -> Option<String>;

    /// Returns the `APP_CONFIG` table for a provider id, with values rendered as text.
    fn section(&self, provider_id: &str) -> Option<BTreeMap<String, String>>;
}
