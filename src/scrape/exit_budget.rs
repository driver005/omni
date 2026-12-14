use std::sync::atomic::{AtomicU32, Ordering};

/// Counts requests made through one proxy exit.
///
/// After the budget is spent the client rotates to the next proxy, matching the upstream policy of
/// rebuilding the session every few hundred requests.
#[derive(Debug)]
pub struct ExitBudget {
    budget: u32,
    used: AtomicU32,
}

impl ExitBudget {
    /// Builds a budget of `budget` requests per exit.
    #[must_use]
    pub fn new(budget: u32) -> Self {
        Self {
            budget: budget.max(1),
            used: AtomicU32::new(0),
        }
    }

    /// Records one request and reports whether the exit is now exhausted.
    pub fn consume(&self) -> bool {
        self.used.fetch_add(1, Ordering::SeqCst) + 1 >= self.budget
    }

    /// Resets the counter after rotating to a new exit.
    pub fn reset(&self) {
        self.used.store(0, Ordering::SeqCst);
    }

    /// Requests made through the current exit.
    #[must_use]
    pub fn used(&self) -> u32 {
        self.used.load(Ordering::SeqCst)
    }

    /// Requests allowed per exit.
    #[must_use]
    pub fn budget(&self) -> u32 {
        self.budget
    }
}

#[cfg(test)]
mod tests {
    use super::ExitBudget;

    #[test]
    fn exhausts_after_the_budget() {
        let budget = ExitBudget::new(3);
        assert!(!budget.consume());
        assert!(!budget.consume());
        assert!(budget.consume(), "third request exhausts a budget of three");
        assert_eq!(budget.used(), 3);
        budget.reset();
        assert_eq!(budget.used(), 0);
    }
}
