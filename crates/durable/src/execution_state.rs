use crate::ExecutionStatus;

/// Aggregate state rebuilt by folding an execution history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionState {
    status: ExecutionStatus,
    next_sequence: i64,
    scheduled: usize,
    completed: usize,
    failed: usize,
}

impl ExecutionState {
    /// Starts building a state with running status and zeroed counters.
    #[must_use]
    pub fn builder() -> crate::ExecutionStateBuilder {
        crate::ExecutionStateBuilder::new()
    }

    /// Creates a state from already resolved parts.
    #[must_use]
    pub fn new(
        status: ExecutionStatus,
        next_sequence: i64,
        scheduled: usize,
        completed: usize,
        failed: usize,
    ) -> Self {
        Self {
            status,
            next_sequence,
            scheduled,
            completed,
            failed,
        }
    }

    /// Current lifecycle status.
    #[must_use]
    pub fn status(&self) -> ExecutionStatus {
        self.status
    }

    /// Sequence the next appended event should use.
    #[must_use]
    pub fn next_sequence(&self) -> i64 {
        self.next_sequence
    }

    /// Number of scheduling events observed.
    #[must_use]
    pub fn scheduled(&self) -> usize {
        self.scheduled
    }

    /// Number of successful task completions observed.
    #[must_use]
    pub fn completed(&self) -> usize {
        self.completed
    }

    /// Number of task failures observed.
    #[must_use]
    pub fn failed(&self) -> usize {
        self.failed
    }

    /// Whether the state is terminal and accepts no more events.
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        self.status.is_terminal()
    }
}
