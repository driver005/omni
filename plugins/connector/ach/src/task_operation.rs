/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `ach.authorize`
    Authorize,
    /// `ach.capture`
    Capture,
    /// `ach.void`
    Void,
    /// `ach.refund`
    Refund,
    /// `ach.payout`
    Payout,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "ach.authorize",
            Self::Capture => "ach.capture",
            Self::Void => "ach.void",
            Self::Refund => "ach.refund",
            Self::Payout => "ach.payout",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "ach.authorize" => Some(Self::Authorize),
            "ach.capture" => Some(Self::Capture),
            "ach.void" => Some(Self::Void),
            "ach.refund" => Some(Self::Refund),
            "ach.payout" => Some(Self::Payout),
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
            ("ach.authorize", TaskOperation::Authorize),
            ("ach.capture", TaskOperation::Capture),
            ("ach.void", TaskOperation::Void),
            ("ach.refund", TaskOperation::Refund),
            ("ach.payout", TaskOperation::Payout),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_task_type_is_unmapped() {
        assert!(TaskOperation::from_task_type("ach.settle").is_none());
        assert!(TaskOperation::from_task_type("sepa.authorize").is_none());
        assert!(TaskOperation::from_task_type("echo").is_none());
    }

    #[test]
    fn defaults_cover_every_operation() {
        assert_eq!(
            TaskOperation::default_task_types(),
            [
                "ach.authorize",
                "ach.capture",
                "ach.void",
                "ach.refund",
                "ach.payout",
            ]
        );
        for task_type in TaskOperation::default_task_types() {
            assert!(TaskOperation::from_task_type(&task_type).is_some());
        }
    }
}
