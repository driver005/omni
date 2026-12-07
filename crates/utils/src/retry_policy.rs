use std::time::Duration;

/// Attempt budget and exponential backoff shared by every retry loop.
///
/// Delays grow as `base * 2^(attempt-1)` and are capped, so a long outage cannot turn into
/// multi-minute sleeps. `attempt` is one-based: the delay after the first failure is `base`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    attempts: u32,
    base: Duration,
    cap: Duration,
}

impl RetryPolicy {
    /// Builds a policy. The attempt count is rounded up to one.
    #[must_use]
    pub fn new(attempts: u32, base: Duration, cap: Duration) -> Self {
        Self {
            attempts: attempts.max(1),
            base,
            cap,
        }
    }

    /// Total attempts allowed, including the first one.
    #[must_use]
    pub fn attempts(&self) -> u32 {
        self.attempts
    }

    /// Delay before retry `attempt`, where `attempt` is one-based.
    #[must_use]
    pub fn delay(&self, attempt: u32) -> Duration {
        let exponent = attempt.saturating_sub(1).min(9);
        let factor = 1u32 << exponent;
        self.base.saturating_mul(factor).min(self.cap)
    }

    /// Whether another attempt is allowed after `completed` attempts.
    #[must_use]
    pub fn allows_retry(&self, completed: u32) -> bool {
        completed < self.attempts
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::RetryPolicy;

    fn policy() -> RetryPolicy {
        RetryPolicy::new(5, Duration::from_millis(100), Duration::from_secs(1))
    }

    #[test]
    fn delay_doubles_from_the_base() {
        let policy = policy();
        assert_eq!(policy.delay(1), Duration::from_millis(100));
        assert_eq!(policy.delay(2), Duration::from_millis(200));
        assert_eq!(policy.delay(3), Duration::from_millis(400));
        assert_eq!(policy.delay(4), Duration::from_millis(800));
    }

    #[test]
    fn delay_is_capped() {
        assert_eq!(policy().delay(9), Duration::from_secs(1));
        assert_eq!(policy().delay(100), Duration::from_secs(1));
    }

    #[test]
    fn attempt_count_is_at_least_one() {
        let policy = RetryPolicy::new(0, Duration::from_millis(10), Duration::from_millis(10));
        assert_eq!(policy.attempts(), 1);
        assert!(!policy.allows_retry(1));
        assert!(policy.allows_retry(0));
    }
}
