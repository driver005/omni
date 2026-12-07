use serde::{Deserialize, Serialize};

/// One routing target advertised by a connector deployment.
///
/// Capabilities are opaque tags. Rules translate their conditions into tags with the
/// `currency:`, `country:`, `method:` and `bin:` prefixes, so a slot only receives traffic it
/// declares support for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectorSlot {
    /// Stable connector identifier, used in rule splits and fallbacks.
    pub id: String,
    /// Task type the connector worker claims.
    pub task_type: String,
    /// Capability tags, for example `currency:USD` or `method:card`.
    pub capabilities: Vec<String>,
}

impl ConnectorSlot {
    /// Builds a slot from its identifier, task type, and capability tags.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        task_type: impl Into<String>,
        capabilities: Vec<String>,
    ) -> Self {
        Self {
            id: id.into(),
            task_type: task_type.into(),
            capabilities,
        }
    }

    /// Whether the slot advertises `tag` exactly.
    #[must_use]
    pub fn advertises(&self, tag: &str) -> bool {
        self.capabilities.iter().any(|item| item == tag)
    }

    /// Whether any capability starts with `prefix`.
    #[must_use]
    pub fn advertises_prefix(&self, prefix: &str) -> bool {
        self.capabilities
            .iter()
            .any(|item| item.starts_with(prefix))
    }
}

#[cfg(test)]
mod tests {
    use super::ConnectorSlot;

    #[test]
    fn capability_matching_is_exact_or_prefix() {
        let slot = ConnectorSlot::new(
            "stripe",
            "connector.stripe",
            vec!["currency:USD".to_owned(), "bin:424242".to_owned()],
        );
        assert!(slot.advertises("currency:USD"));
        assert!(!slot.advertises("currency:EUR"));
        assert!(slot.advertises_prefix("bin:42"));
        assert!(!slot.advertises_prefix("bin:53"));
    }
}
