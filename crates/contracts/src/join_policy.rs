use serde::{Deserialize, Serialize};

/// How many child tasks must finish before a join advances.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum JoinPolicy {
    /// Every child must complete.
    #[default]
    All,
    /// One successful child is enough.
    Any,
    /// A fixed number of successful children is enough.
    Quorum(u32),
}

impl JoinPolicy {
    /// Evaluates the policy against child counts.
    #[must_use]
    pub fn is_satisfied(&self, succeeded: u32, finished: u32, total: u32) -> bool {
        let _ = finished;
        match self {
            Self::All => succeeded == total,
            Self::Any => succeeded >= 1,
            Self::Quorum(required) => succeeded >= *required,
        }
    }

    /// Whether the join can no longer be satisfied and should fail fast.
    #[must_use]
    pub fn is_failed(&self, finished: u32, total: u32) -> bool {
        let remaining = total.saturating_sub(finished);
        match self {
            Self::All => false,
            Self::Any => remaining == 0,
            Self::Quorum(required) => (*required).saturating_sub(1) > remaining,
        }
    }
}
