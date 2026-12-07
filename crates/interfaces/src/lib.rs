//! Cross-cutting ports with no domain dependencies.
//!
//! Domain ports (`TaskStore`, `MessageStore`, `ArtifactGenerator`) live in the crate that
//! owns that domain, so this crate never has to depend on `schema`, `contracts`, or storage.

mod clock;
mod health;
mod id_generator;

pub use clock::Clock;
pub use health::Health;
pub use id_generator::IdGenerator;
