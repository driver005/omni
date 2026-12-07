/// Source of wall-clock time, injected so orchestration stays testable.
pub trait Clock: Send + Sync {
    /// Current time in Unix milliseconds.
    fn now_millis(&self) -> i64;
}
