/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `square.authorize`
    Authorize,
    /// `square.capture`
    Capture,
    /// `square.void`
    Void,
    /// `square.refund`
    Refund,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "square.authorize",
            Self::Capture => "square.capture",
            Self::Void => "square.void",
            Self::Refund => "square.refund",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "square.authorize" => Some(Self::Authorize),
            "square.capture" => Some(Self::Capture),
            "square.void" => Some(Self::Void),
            "square.refund" => Some(Self::Refund),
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
            ("square.authorize", TaskOperation::Authorize),
            ("square.capture", TaskOperation::Capture),
            ("square.void", TaskOperation::Void),
            ("square.refund", TaskOperation::Refund),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_task_type_is_unmapped() {
        assert!(TaskOperation::from_task_type("square.payout").is_none());
        assert!(TaskOperation::from_task_type("stripe.authorize").is_none());
        assert!(TaskOperation::from_task_type("echo").is_none());
    }

    #[test]
    fn defaults_cover_every_operation() {
        assert_eq!(
            TaskOperation::default_task_types(),
            [
                "square.authorize",
                "square.capture",
                "square.void",
                "square.refund",
            ]
        );
        for task_type in TaskOperation::default_task_types() {
            assert!(TaskOperation::from_task_type(&task_type).is_some());
        }
    }
}
