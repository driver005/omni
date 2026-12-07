//! Transactional outbox: append inside a business action, drain into adapters later.
//!
//! The payload of an [`OutboxEvent`] is opaque. Only the event type and aggregate id are
//! ever inspected, and only those two are safe to log.

mod adapter;
mod event;
mod event_builder;
mod memory_store;
mod outbox;
mod outbox_builder;
mod outbox_dispatcher;
mod outbox_dispatcher_builder;
mod postgres_outbox_store;
mod store;

pub use adapter::Adapter;
pub use event::OutboxEvent;
pub use event_builder::OutboxEventBuilder;
pub use memory_store::InMemoryOutboxStore;
pub use outbox::Outbox;
pub use outbox_builder::OutboxBuilder;
pub use outbox_dispatcher::OutboxDispatcher;
pub use outbox_dispatcher_builder::OutboxDispatcherBuilder;
pub use postgres_outbox_store::PostgresOutboxStore;
pub use store::OutboxStore;
