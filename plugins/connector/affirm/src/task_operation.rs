/// Task type to connector operation mapping.
///
/// Task types are part of the control-plane contract and therefore stable strings. An unknown
/// task type is never guessed; the worker rejects it before touching the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskOperation {
    /// `affirm.authorize`
    Authorize,
    /// `affirm.capture`
    Capture,
    /// `affirm.void`
    Void,
    /// `affirm.refund`
    Refund,
}

impl TaskOperation {
    /// Wire task type for this operation.
    #[must_use]
    pub fn task_type(&self) -> &'static str {
        match self {
            Self::Authorize => "affirm.authorize",
            Self::Capture => "affirm.capture",
            Self::Void => "affirm.void",
            Self::Refund => "affirm.refund",
        }
    }

    /// Parses a task type, returning `None` for unknown operation names.
    #[must_use]
    pub fn from_task_type(value: &str) -> Option<Self> {
        match value {
            "affirm.authorize" => Some(Self::Authorize),
            "affirm.capture" => Some(Self::Capture),
            "affirm.void" => Some(Self::Void),
            "affirm.refund" => Some(Self::Refund),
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
            ("affirm.authorize", TaskOperation::Authorize),
            ("affirm.capture", TaskOperation::Capture),
            ("affirm.void", TaskOperation::Void),
            ("affirm.refund", TaskOperation::Refund),
        ];
        for (task_type, operation) in cases {
            assert_eq!(TaskOperation::from_task_type(task_type), Some(operation));
            assert_eq!(operation.task_type(), task_type);
        }
    }

    #[test]
    fn unknown_task_type_is_unmapped() {
        assert!(TaskOperation::from_task_type("affirm.dispute").is_none());
        assert!(TaskOperation::from_task_type("affirm.payout").is_none());
        assert!(TaskOperation::from_task_type("echo").is_none());
    }

    #[test]
    fn defaults_cover_every_operation() {
        let defaults = TaskOperation::default_task_types();
        assert_eq!(defaults.len(), 4);
        for task_type in &defaults {
            assert!(TaskOperation::from_task_type(task_type).is_some());
        }
    }
}
