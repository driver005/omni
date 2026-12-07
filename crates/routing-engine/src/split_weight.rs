use serde::{Deserialize, Serialize};

use crate::connector_slot::ConnectorSlot;

/// One weighted edge from a rule to a connector.
///
/// A weight of zero is invalid: a split entry that must never be chosen should be removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitWeight {
    /// Connector identifier, or [`SplitWeight::WILDCARD`] for the first eligible slot.
    pub connector_id: String,
    /// Relative weight inside the rule's total weight.
    pub weight: u32,
}

impl SplitWeight {
    /// Connector id that resolves to the first eligible slot instead of a named connector.
    pub const WILDCARD: &'static str = "*";

    /// Builds a weighted edge.
    #[must_use]
    pub fn new(connector_id: impl Into<String>, weight: u32) -> Self {
        Self {
            connector_id: connector_id.into(),
            weight,
        }
    }

    /// Whether the entry routes to whichever slot is eligible first.
    #[must_use]
    pub fn is_wildcard(&self) -> bool {
        self.connector_id == Self::WILDCARD
    }

    /// Resolves the entry against the eligible slots.
    #[must_use]
    pub fn resolve<'a>(&self, eligible: &[&'a ConnectorSlot]) -> Option<&'a ConnectorSlot> {
        if self.is_wildcard() {
            return eligible.first().copied();
        }
        eligible
            .iter()
            .find(|slot| slot.id == self.connector_id)
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::SplitWeight;
    use crate::connector_slot::ConnectorSlot;

    #[test]
    fn wildcard_resolves_to_first_eligible_slot() {
        let first = ConnectorSlot::new("a", "connector.a", Vec::new());
        let second = ConnectorSlot::new("b", "connector.b", Vec::new());
        let eligible = vec![&first, &second];

        assert_eq!(
            SplitWeight::new(SplitWeight::WILDCARD, 1).resolve(&eligible),
            Some(&first)
        );
        assert_eq!(SplitWeight::new("b", 1).resolve(&eligible), Some(&second));
        assert!(SplitWeight::new("missing", 1).resolve(&eligible).is_none());
    }
}
