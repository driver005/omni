/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `sepa.authorize`
    Authorize,
    /// `sepa.capture`
    Capture,
    /// `sepa.void`
    Void,
    /// `sepa.refund`
    Refund,
    /// `sepa.payout`
    Payout,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "sepa.authorize",
            Self::Capture => "sepa.capture",
            Self::Void => "sepa.void",
            Self::Refund => "sepa.refund",
            Self::Payout => "sepa.payout",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "sepa.authorize" => Some(Self::Authorize),
            "sepa.capture" => Some(Self::Capture),
            "sepa.void" => Some(Self::Void),
            "sepa.refund" => Some(Self::Refund),
            "sepa.payout" => Some(Self::Payout),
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
            ("sepa.authorize", TaskOperation::Authorize),
            ("sepa.capture", TaskOperation::Capture),
            ("sepa.void", TaskOperation::Void),
            ("sepa.refund", TaskOperation::Refund),
            ("sepa.payout", TaskOperation::Payout),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_task_type_is_unmapped() {
        assert!(TaskOperation::from_task_type("sepa.settle").is_none());
        assert!(TaskOperation::from_task_type("ach.authorize").is_none());
        assert!(TaskOperation::from_task_type("echo").is_none());
    }

    #[test]
    fn defaults_cover_every_operation() {
        assert_eq!(
            TaskOperation::default_task_types(),
            [
                "sepa.authorize",
                "sepa.capture",
                "sepa.void",
                "sepa.refund",
                "sepa.payout",
            ]
        );
        for task_type in TaskOperation::default_task_types() {
            assert!(TaskOperation::from_task_type(&task_type).is_some());
        }
    }
}
