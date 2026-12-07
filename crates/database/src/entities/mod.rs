//! SeaORM entities mirroring the hand-written SQL migrations.
//!
//! The SQL under `crates/migrations/sql` stays the source of truth; these structs only
//! describe the columns the stores read and write. Payload columns keep their
//! `*_ciphertext` names and no convenience plaintext field is exposed.

pub mod decisions;
pub mod edges;
pub mod join_children;
pub mod key_bundles;
pub mod messages;
pub mod outbox;
pub mod task_instances;
pub mod workflow_executions;
pub mod workflows;
