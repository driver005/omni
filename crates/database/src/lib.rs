//! PostgreSQL persistence for the control plane.
//!
//! Callers go through [`DatabaseBuilder`] → [`Database`] and the store traits; the raw
//! pool stays behind [`Database::pool`], which only this crate's implementations use.
//! Every `sqlx` failure is translated by [`SqlErrorMap`] into an `errors::AppError`.

mod database;
mod database_builder;
mod engine_task_store;
mod engine_workflow_store;
mod id_parser;
mod key_store;
mod message_store;
mod pg_key_store;
mod pg_message_store;
mod pg_task_store;
mod pg_workflow_store;
mod sql_error_map;
mod task_store;
mod workflow_store;

pub use database::Database;
pub use database_builder::DatabaseBuilder;
pub use engine_task_store::EngineTaskStore;
pub use engine_workflow_store::EngineWorkflowStore;
pub use id_parser::IdParser;
pub use key_store::KeyStore;
pub use message_store::MessageStore;
pub use pg_key_store::PgKeyStore;
pub use pg_message_store::PgMessageStore;
pub use pg_task_store::PgTaskStore;
pub use pg_workflow_store::PgWorkflowStore;
pub use sql_error_map::SqlErrorMap;
pub use task_store::TaskStore;
pub use workflow_store::WorkflowStore;
