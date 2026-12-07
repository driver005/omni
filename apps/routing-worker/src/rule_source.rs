use std::path::PathBuf;

use errors::AppError;
use routing_engine::{RoutingRule, RuleSet};

use crate::default_rules::DefaultRules;

/// Loads the rule set from a local JSON file.
///
/// The file is worker-local plaintext and never leaves the process. A missing file is not an
/// error: the worker falls back to [`DefaultRules`]. A present but invalid file is an error, so a
/// typo does not silently reroute traffic with the defaults.
#[derive(Debug, Clone)]
pub struct RuleSource {
    path: PathBuf,
}

impl RuleSource {
    /// Creates a source rooted at `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Loads the rule set, falling back to the built-in defaults when the file is absent.
    pub fn load(&self) -> Result<RuleSet, AppError> {
        if !self.path.exists() {
            tracing::info!(
                path = %self.path.display(),
                "routing rules file missing, using built-in defaults"
            );
            return DefaultRules::build();
        }
        let text = std::fs::read_to_string(&self.path).map_err(|error| {
            AppError::Configuration(format!("{}: {error}", self.path.display()))
        })?;
        Self::parse_rules(&text)
    }

    /// Parses and validates a JSON array of routing rules.
    pub fn parse_rules(text: &str) -> Result<RuleSet, AppError> {
        let rules: Vec<RoutingRule> = serde_json::from_str(text)
            .map_err(|error| AppError::Configuration(format!("routing rules: {error}")))?;
        RuleSet::from_rules(rules)
    }
}

#[cfg(test)]
mod tests {
    use super::RuleSource;
    use crate::default_rules::DefaultRules;

    #[test]
    fn missing_file_uses_builtin_defaults() {
        let source = RuleSource::new("/nonexistent/routing-rules-test.json");
        let rules = source.load().expect("default rules");
        assert_eq!(rules.len(), 2);
        assert_eq!(rules.rules()[0].id, "stripe-preferred");
        assert_eq!(rules.rules()[1].id, "always");
    }

    #[test]
    fn checked_in_file_parses_and_matches_defaults() {
        let source = RuleSource::new("routing-rules.json");
        let rules = source.load().expect("checked-in rules");
        let defaults = DefaultRules::build().expect("default rules");
        let loaded: Vec<&str> = rules.rules().iter().map(|rule| rule.id.as_str()).collect();
        let builtin: Vec<&str> = defaults
            .rules()
            .iter()
            .map(|rule| rule.id.as_str())
            .collect();
        assert_eq!(loaded, builtin);
        assert_eq!(rules.len(), 2);
    }

    #[test]
    fn malformed_json_is_rejected() {
        assert!(RuleSource::parse_rules("{ not json").is_err());
        assert!(RuleSource::parse_rules("[]").is_ok());
    }

    #[test]
    fn duplicate_priority_in_file_is_rejected() {
        let text = r#"[
            {
                "id": "one",
                "name": "one",
                "priority": 5,
                "enabled": true,
                "condition": { "kind": "always" },
                "split": [ { "connector_id": "stripe", "weight": 1 } ],
                "fallback": []
            },
            {
                "id": "two",
                "name": "two",
                "priority": 5,
                "enabled": true,
                "condition": { "kind": "always" },
                "split": [ { "connector_id": "adyen", "weight": 1 } ],
                "fallback": []
            }
        ]"#;
        assert!(RuleSource::parse_rules(text).is_err());
    }
}
