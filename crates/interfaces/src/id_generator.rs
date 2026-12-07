/// Source of unique identifiers, injected so ids are deterministic in tests.
pub trait IdGenerator: Send + Sync {
    /// Returns a new globally unique identifier, rendered as a string.
    fn next_id(&self) -> String;
}
