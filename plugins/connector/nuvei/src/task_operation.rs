/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `nuvei.authorize`
    Authorize,
    /// `nuvei.capture`
    Capture,
    /// `nuvei.void`
    Void,
    /// `nuvei.refund`
    Refund,
    /// `nuvei.payout`
    Payout,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "nuvei.authorize",
            Self::Capture => "nuvei.capture",
            Self::Void => "nuvei.void",
            Self::Refund => "nuvei.refund",
            Self::Payout => "nuvei.payout",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "nuvei.authorize" => Some(Self::Authorize),
            "nuvei.capture" => Some(Self::Capture),
            "nuvei.void" => Some(Self::Void),
            "nuvei.refund" => Some(Self::Refund),
            "nuvei.payout" => Some(Self::Payout),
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
            ("nuvei.authorize", TaskOperation::Authorize),
            ("nuvei.capture", TaskOperation::Capture),
            ("nuvei.void", TaskOperation::Void),
            ("nuvei.refund", TaskOperation::Refund),
            ("nuvei.payout", TaskOperation::Payout),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_task_type_is_unmapped() {
        assert!(TaskOperation::from_task_type("nuvei.dispute").is_none());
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
