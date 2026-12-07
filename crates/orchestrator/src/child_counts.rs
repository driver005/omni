/// Aggregated state of the tasks feeding one join node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChildCounts {
    total: u32,
    succeeded: u32,
    finished: u32,
}

impl ChildCounts {
    /// Creates a count triple.
    #[must_use]
    pub fn new(total: u32, succeeded: u32, finished: u32) -> Self {
        Self {
            total,
            succeeded: succeeded.min(total),
            finished: finished.min(total),
        }
    }

    /// Children created for the join.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.total
    }

    /// Children that completed successfully.
    #[must_use]
    pub fn succeeded(&self) -> u32 {
        self.succeeded
    }

    /// Children in any terminal state (success, failure, cancellation, timeout).
    #[must_use]
    pub fn finished(&self) -> u32 {
        self.finished
    }

    /// Whether the join has no children at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }
}

#[cfg(test)]
mod tests {
    use super::ChildCounts;

    #[test]
    fn counts_are_clamped_to_total() {
        let counts = ChildCounts::new(2, 5, 7);

        assert_eq!(counts.total(), 2);
        assert_eq!(counts.succeeded(), 2);
        assert_eq!(counts.finished(), 2);
    }

    #[test]
    fn empty_join_is_detected() {
        assert!(ChildCounts::default().is_empty());
    }
}
