/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `applepay.authorize`
    Authorize,
    /// `applepay.capture`
    Capture,
    /// `applepay.void`
    Void,
    /// `applepay.refund`
    Refund,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "applepay.authorize",
            Self::Capture => "applepay.capture",
            Self::Void => "applepay.void",
            Self::Refund => "applepay.refund",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "applepay.authorize" => Some(Self::Authorize),
            "applepay.capture" => Some(Self::Capture),
            "applepay.void" => Some(Self::Void),
            "applepay.refund" => Some(Self::Refund),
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
            ("applepay.authorize", TaskOperation::Authorize),
            ("applepay.capture", TaskOperation::Capture),
            ("applepay.void", TaskOperation::Void),
            ("applepay.refund", TaskOperation::Refund),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_task_type_is_unmapped() {
        assert!(TaskOperation::from_task_type("applepay.payout").is_none());
        assert!(TaskOperation::from_task_type("stripe.authorize").is_none());
        assert!(TaskOperation::from_task_type("echo").is_none());
    }

    #[test]
    fn defaults_cover_every_operation() {
        assert_eq!(
            TaskOperation::default_task_types(),
            [
                "applepay.authorize",
                "applepay.capture",
                "applepay.void",
                "applepay.refund",
            ]
        );
        for task_type in TaskOperation::default_task_types() {
            assert!(TaskOperation::from_task_type(&task_type).is_some());
        }
    }
}
