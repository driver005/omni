use crate::{ExecutionState, ExecutionStatus};

/// Builder for [`ExecutionState`].
///
/// Defaults describe a freshly started execution: running, next sequence `1` and zeroed
/// counters.
#[derive(Debug)]
pub struct ExecutionStateBuilder {
    status: ExecutionStatus,
    next_sequence: i64,
    scheduled: usize,
    completed: usize,
    failed: usize,
    signals: usize,
    timers_pending: usize,
    children_pending: usize,
}

impl Default for ExecutionStateBuilder {
    fn default() -> Self {
        Self {
            status: ExecutionStatus::Running,
            next_sequence: 1,
            scheduled: 0,
            completed: 0,
            failed: 0,
            signals: 0,
            timers_pending: 0,
            children_pending: 0,
        }
    }
}

impl ExecutionStateBuilder {
    /// Starts a builder with the default running state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the lifecycle status.
    #[must_use]
    pub fn status(mut self, value: ExecutionStatus) -> Self {
        self.status = value;
        self
    }

    /// Sets the next sequence to append.
    #[must_use]
    pub fn next_sequence(mut self, value: i64) -> Self {
        self.next_sequence = value;
        self
    }

    /// Sets the scheduling counter.
    #[must_use]
    pub fn scheduled(mut self, value: usize) -> Self {
        self.scheduled = value;
        self
    }

    /// Sets the successful completion counter.
    #[must_use]
    pub fn completed(mut self, value: usize) -> Self {
        self.completed = value;
        self
    }

    /// Sets the failure counter.
    #[must_use]
    pub fn failed(mut self, value: usize) -> Self {
        self.failed = value;
        self
    }

    /// Sets the signal counter.
    #[must_use]
    pub fn signals(mut self, value: usize) -> Self {
        self.signals = value;
        self
    }

    /// Sets the pending timer counter.
    #[must_use]
    pub fn timers_pending(mut self, value: usize) -> Self {
        self.timers_pending = value;
        self
    }

    /// Sets the pending child-execution counter.
    #[must_use]
    pub fn children_pending(mut self, value: usize) -> Self {
        self.children_pending = value;
        self
    }

    /// Builds the state.
    #[must_use]
    pub fn build(self) -> ExecutionState {
        ExecutionState::from_parts(
            self.status,
            self.next_sequence,
            self.scheduled,
            self.completed,
            self.failed,
            self.signals,
            self.timers_pending,
            self.children_pending,
        )
    }
}
