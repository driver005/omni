/// Outcome of evaluating a JOIN node.
#[derive(Debug, Clone, Default)]
pub enum JoinVerdict {
    /// Not enough children finished yet.
    #[default]
    Wait,
    /// The policy is satisfied; spawn these successors.
    Advance(Vec<(String, u32, Option<u32>)>),
    /// The policy can no longer be satisfied.
    Fail,
}

impl JoinVerdict {
    /// Whether the join is still waiting.
    #[must_use]
    pub fn is_wait(&self) -> bool {
        matches!(self, Self::Wait)
    }
}

#[cfg(test)]
mod tests {
    use super::JoinVerdict;

    #[test]
    fn default_is_wait() {
        assert!(JoinVerdict::default().is_wait());
    }

    #[test]
    fn advance_is_not_wait() {
        assert!(!JoinVerdict::Advance(Vec::new()).is_wait());
        assert!(!JoinVerdict::Fail.is_wait());
    }
}
