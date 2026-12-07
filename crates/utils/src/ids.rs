use interfaces::IdGenerator;

/// UUID v7 identifier source, time-ordered for index locality.
#[derive(Debug, Default, Clone, Copy)]
pub struct UuidV7;

impl UuidV7 {
    /// Creates the generator.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl IdGenerator for UuidV7 {
    fn next_id(&self) -> String {
        uuid::Uuid::now_v7().to_string()
    }
}
