/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider. Braintree
/// does not support payouts, so no payout task type exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `braintree.authorize`
    Authorize,
    /// `braintree.capture`
    Capture,
    /// `braintree.void`
    Void,
    /// `braintree.refund`
    Refund,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "braintree.authorize",
            Self::Capture => "braintree.capture",
            Self::Void => "braintree.void",
            Self::Refund => "braintree.refund",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "braintree.authorize" => Some(Self::Authorize),
            "braintree.capture" => Some(Self::Capture),
            "braintree.void" => Some(Self::Void),
            "braintree.refund" => Some(Self::Refund),
            _ => None,
        }
    }

    /// Default task type list sent in a claim request.
    #[must_use]
    pub fn default_task_types() -> Vec<String> {
        [Self::Authorize, Self::Capture, Self::Void, Self::Refund]
            .into_iter()
            .map(|operation| operation.task_type().to_owned())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::TaskOperation;

    #[test]
    fn every_task_type_maps_to_an_operation() {
        let cases = [
            ("braintree.authorize", TaskOperation::Authorize),
            ("braintree.capture", TaskOperation::Capture),
            ("braintree.void", TaskOperation::Void),
            ("braintree.refund", TaskOperation::Refund),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_and_unsupported_task_types_are_unmapped() {
        assert!(TaskOperation::from_task_type("braintree.dispute").is_none());
        assert!(TaskOperation::from_task_type("braintree.payout").is_none());
        assert!(TaskOperation::from_task_type("echo").is_none());
    }

    #[test]
    fn defaults_cover_every_supported_operation() {
        let defaults = TaskOperation::default_task_types();
        assert_eq!(defaults.len(), 4);
        for task_type in &defaults {
            assert!(TaskOperation::from_task_type(task_type).is_some());
        }
    }
}
