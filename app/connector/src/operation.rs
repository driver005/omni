use crate::core::Capability;

/// One connector operation, shared by every provider.
///
/// The operation set is the vocabulary the routing layer and the worker share. Providers
/// advertise a subset through their `OPERATIONS` constant, so a worker can never claim a verb
/// the provider does not implement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operation {
    /// Authorize a payment.
    Authorize,
    /// Capture an authorization.
    Capture,
    /// Void an authorization.
    Void,
    /// Refund a captured payment.
    Refund,
    /// Send money to a recipient.
    Payout,
}

impl Operation {
    /// Every operation, in lifecycle order.
    #[must_use]
    pub fn all() -> &'static [Operation] {
        &[
            Self::Authorize,
            Self::Capture,
            Self::Void,
            Self::Refund,
            Self::Payout,
        ]
    }

    /// Task verb, for example `authorize`.
    #[must_use]
    pub fn verb(&self) -> &'static str {
        match self {
            Self::Authorize => "authorize",
            Self::Capture => "capture",
            Self::Void => "void",
            Self::Refund => "refund",
            Self::Payout => "payout",
        }
    }

    /// Capability this operation needs from a connector manifest.
    #[must_use]
    pub fn capability(&self) -> Capability {
        match self {
            Self::Authorize => Capability::Authorize,
            Self::Capture => Capability::Capture,
            Self::Void => Capability::Void,
            Self::Refund => Capability::Refund,
            Self::Payout => Capability::Payout,
        }
    }

    /// Qualified task type for a provider, for example `stripe.capture`.
    #[must_use]
    pub fn task_type(&self, connector_id: &str) -> String {
        format!("{connector_id}.{}", self.verb())
    }

    /// Parses a qualified task type, returning `None` when the provider prefix or verb is unknown.
    #[must_use]
    pub fn from_task_type(connector_id: &str, value: &str) -> Option<Self> {
        let (prefix, verb) = value.split_once('.')?;
        if prefix != connector_id {
            return None;
        }
        Self::all()
            .iter()
            .copied()
            .find(|operation| operation.verb() == verb)
    }
}

#[cfg(test)]
mod tests {
    use crate::core::Capability;
    use crate::operation::Operation;

    #[test]
    fn verbs_round_trip_through_task_types() {
        for operation in Operation::all() {
            let task_type = operation.task_type("stripe");
            assert_eq!(task_type, format!("stripe.{}", operation.verb()));
            assert_eq!(
                Operation::from_task_type("stripe", &task_type),
                Some(*operation)
            );
        }
    }

    #[test]
    fn rejects_foreign_prefix_and_unknown_verb() {
        assert_eq!(Operation::from_task_type("stripe", "adyen.authorize"), None);
        assert_eq!(Operation::from_task_type("stripe", "stripe.dispute"), None);
        assert_eq!(Operation::from_task_type("stripe", "authorize"), None);
        assert_eq!(Operation::from_task_type("stripe", "stripe."), None);
    }

    #[test]
    fn every_operation_declares_a_capability() {
        let capabilities: Vec<Capability> =
            Operation::all().iter().map(Operation::capability).collect();
        assert_eq!(capabilities.len(), 5);
        assert_eq!(capabilities[0], Capability::Authorize);
        assert_eq!(capabilities[4], Capability::Payout);
    }
}
