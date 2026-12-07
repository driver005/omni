//! Durable execution history and deterministic replay.
//!
//! The crate owns an append-only log of execution events and the pure fold that rebuilds an
//! [`ExecutionState`] from that log. Storage is abstracted behind [`HistoryStore`] so the
//! replay logic stays independent of PostgreSQL and can be exercised in memory.
//!
//! Payloads are opaque. Nothing in this crate inspects or logs them.

mod event_kind;
mod execution_event;
mod execution_event_builder;
mod execution_state;
mod execution_state_builder;
mod execution_status;
mod history_store;
mod in_memory_history_store;
mod postgres_history_store;
mod replay;

pub use event_kind::EventKind;
pub use execution_event::ExecutionEvent;
pub use execution_event_builder::ExecutionEventBuilder;
pub use execution_state::ExecutionState;
pub use execution_state_builder::ExecutionStateBuilder;
pub use execution_status::ExecutionStatus;
pub use history_store::HistoryStore;
pub use in_memory_history_store::InMemoryHistoryStore;
pub use postgres_history_store::PostgresHistoryStore;
pub use replay::Replay;
