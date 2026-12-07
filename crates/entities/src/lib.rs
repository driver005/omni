//! Plain row structs mirroring the SQL migrations.
//!
//! These are `sqlx::FromRow` records, not an ORM: the database crate owns the queries.
//! Payload columns are ciphertext strings plus their `*_key_id` companion.

pub mod generated;

mod api_key;
mod client;
mod decision;
mod key_bundle;
mod message;
mod outbox_event;
mod task_instance;
mod workflow;
mod workflow_execution;

pub use api_key::ApiKey;
pub use client::Client;
pub use decision::Decision;
pub use key_bundle::KeyBundle;
pub use message::Message;
pub use outbox_event::OutboxEvent;
pub use task_instance::TaskInstance;
pub use workflow::Workflow;
pub use workflow_execution::WorkflowExecution;
