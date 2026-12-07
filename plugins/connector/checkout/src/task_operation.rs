/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `checkout.authorize`
    Authorize,
    /// `checkout.capture`
    Capture,
    /// `checkout.void`
    Void,
    /// `checkout.refund`
    Refund,
    /// `checkout.payout`
    Payout,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "checkout.authorize",
            Self::Capture => "checkout.capture",
            Self::Void => "checkout.void",
            Self::Refund => "checkout.refund",
            Self::Payout => "checkout.payout",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "checkout.authorize" => Some(Self::Authorize),
            "checkout.capture" => Some(Self::Capture),
            "checkout.void" => Some(Self::Void),
            "checkout.refund" => Some(Self::Refund),
            "checkout.payout" => Some(Self::Payout),
            _ => None,
        }
    }

    /// Default task type list sent in a claim request.
    #[must_use]
    pub fn default_task_types() -> Vec<String> {
        [
            Self::Authorize,
            Self::Capture,
            Self::Void,
            Self::Refund,
            Self::Payout,
        ]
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
            ("checkout.authorize", TaskOperation::Authorize),
            ("checkout.capture", TaskOperation::Capture),
            ("checkout.void", TaskOperation::Void),
            ("checkout.refund", TaskOperation::Refund),
            ("checkout.payout", TaskOperation::Payout),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_task_type_is_unmapped() {
        assert!(TaskOperation::from_task_type("checkout.dispute").is_none());
        assert!(TaskOperation::from_task_type("echo").is_none());
    }

    #[test]
    fn defaults_cover_every_operation() {
        let defaults = TaskOperation::default_task_types();
        assert_eq!(defaults.len(), 5);
        for task_type in &defaults {
            assert!(TaskOperation::from_task_type(task_type).is_some());
        }
    }
}
