//! Encrypted message relay: append-only store plus worker leases.
//!
//! Envelopes are ciphertext. The relay validates emptiness and size only, and never inspects
//! or logs `ciphertext`.

mod leased_message;
mod memory_store;
mod message_store;
mod relay_config;
mod relay_service;

pub use leased_message::LeasedMessage;
pub use memory_store::InMemoryMessageStore;
pub use message_store::MessageStore;
pub use relay_config::{RelayConfig, RelayConfigBuilder};
pub use relay_service::RelayService;
