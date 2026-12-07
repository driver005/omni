/// Category of a durable execution history event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventKind {
    /// The execution was created and began running.
    ExecutionStarted,
    /// A node was scheduled for execution.
    TaskScheduled,
    /// A scheduled node completed successfully.
    TaskCompleted,
    /// A scheduled node failed.
    TaskFailed,
    /// A branch decision was recorded.
    BranchChosen,
    /// A timer elapsed and woke the execution.
    TimerFired,
    /// The execution finished successfully.
    ExecutionCompleted,
    /// The execution finished with a failure.
    ExecutionFailed,
}

impl EventKind {
    /// Stable representation stored in the `kind` column.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ExecutionStarted => "EXECUTION_STARTED",
            Self::TaskScheduled => "TASK_SCHEDULED",
            Self::TaskCompleted => "TASK_COMPLETED",
            Self::TaskFailed => "TASK_FAILED",
            Self::BranchChosen => "BRANCH_CHOSEN",
            Self::TimerFired => "TIMER_FIRED",
            Self::ExecutionCompleted => "EXECUTION_COMPLETED",
            Self::ExecutionFailed => "EXECUTION_FAILED",
        }
    }

    /// Parses a stored event kind, returning `None` for an unknown value.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "EXECUTION_STARTED" => Some(Self::ExecutionStarted),
            "TASK_SCHEDULED" => Some(Self::TaskScheduled),
            "TASK_COMPLETED" => Some(Self::TaskCompleted),
            "TASK_FAILED" => Some(Self::TaskFailed),
            "BRANCH_CHOSEN" => Some(Self::BranchChosen),
            "TIMER_FIRED" => Some(Self::TimerFired),
            "EXECUTION_COMPLETED" => Some(Self::ExecutionCompleted),
            "EXECUTION_FAILED" => Some(Self::ExecutionFailed),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EventKind;

    #[test]
    fn every_kind_round_trips_through_text() {
        for kind in [
            EventKind::ExecutionStarted,
            EventKind::TaskScheduled,
            EventKind::TaskCompleted,
            EventKind::TaskFailed,
            EventKind::BranchChosen,
            EventKind::TimerFired,
            EventKind::ExecutionCompleted,
            EventKind::ExecutionFailed,
        ] {
            assert_eq!(EventKind::parse(kind.as_str()), Some(kind));
        }
    }

    #[test]
    fn unknown_and_miscased_kinds_are_rejected() {
        assert_eq!(EventKind::parse("UNKNOWN"), None);
        assert_eq!(EventKind::parse(""), None);
        assert_eq!(EventKind::parse("execution_started"), None);
    }
}
