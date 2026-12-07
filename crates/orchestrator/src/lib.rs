//! Blind DAG walker over workflow control metadata.
//!
//! # Blindness contract
//!
//! The engine receives workflow definitions that contain *routing metadata only*: node kinds,
//! edges, join policies, attempt budgets, loop caps. Worker results arrive as
//! [`TaskOutcome`] values whose payload fields are ciphertext strings.
//!
//! The engine copies `input_ciphertext` / `output_ciphertext` and their key ids between tasks
//! and stores, verifies the plaintext [`contracts::ControlToken`], and stops there. It never
//! decrypts, never parses payload bytes, and never logs a payload. Only ids, node kinds,
//! statuses and attempt counters reach `tracing`.
//!
//! # Node kinds
//!
//! | Kind | Behaviour |
//! |------|-----------|
//! | `TASK` | create one task |
//! | `FORK` | one task per outgoing edge, same ciphertext, `branch_index` set |
//! | `JOIN` | evaluate [`contracts::JoinPolicy`] over child tasks, then spawn successors |
//! | `SWITCH` | activate the edge whose `branch_index` matches the control token |
//! | `DO_WHILE` | loop while `continue_loop`, capped by `max_iterations` |
//! | `DYNAMIC_FORK` | `branch_count` tasks for the single successor |
//! | `SUB_WORKFLOW` | create a child execution and record its id on the parent |
//! | `EVENT` | append one [`outbox::OutboxEvent`], then continue |
//! | `TERMINATE` | mark the execution completed |

mod child_counts;
mod control_token_verifier;
mod dag_index;
mod engine;
mod engine_builder;
mod execution_record;
mod execution_status;
mod join_verdict;
mod memory_task_store;
mod memory_workflow_store;
mod new_execution;
mod new_task;
mod new_task_builder;
mod task_outcome;
mod task_record;
mod task_store;
mod workflow_store;

pub use child_counts::ChildCounts;
pub use control_token_verifier::ControlTokenVerifier;
pub use dag_index::DagIndex;
pub use engine::Engine;
pub use engine_builder::EngineBuilder;
pub use execution_record::ExecutionRecord;
pub use execution_status::ExecutionStatus;
pub use join_verdict::JoinVerdict;
pub use memory_task_store::InMemoryTaskStore;
pub use memory_workflow_store::InMemoryWorkflowStore;
pub use new_execution::{NewExecution, NewExecutionBuilder};
pub use new_task::NewTask;
pub use new_task_builder::NewTaskBuilder;
pub use task_outcome::TaskOutcome;
pub use task_record::TaskRecord;
pub use task_store::TaskStore;
pub use workflow_store::WorkflowStore;
