/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `rapyd.authorize`
    Authorize,
    /// `rapyd.capture`
    Capture,
    /// `rapyd.void`
    Void,
    /// `rapyd.refund`
    Refund,
    /// `rapyd.payout`
    Payout,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "rapyd.authorize",
            Self::Capture => "rapyd.capture",
            Self::Void => "rapyd.void",
            Self::Refund => "rapyd.refund",
            Self::Payout => "rapyd.payout",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "rapyd.authorize" => Some(Self::Authorize),
            "rapyd.capture" => Some(Self::Capture),
            "rapyd.void" => Some(Self::Void),
            "rapyd.refund" => Some(Self::Refund),
            "rapyd.payout" => Some(Self::Payout),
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
            ("rapyd.authorize", TaskOperation::Authorize),
            ("rapyd.capture", TaskOperation::Capture),
            ("rapyd.void", TaskOperation::Void),
            ("rapyd.refund", TaskOperation::Refund),
            ("rapyd.payout", TaskOperation::Payout),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_task_type_is_unmapped() {
        assert!(TaskOperation::from_task_type("rapyd.dispute").is_none());
        assert!(TaskOperation::from_task_type("rapyd.payouts").is_none());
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
