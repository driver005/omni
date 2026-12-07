//! End-to-end demo client for the workflow control plane.
//!
//! The client registers a two-node `TASK(echo) -> TERMINATE` workflow, starts
//! it with the configured marker as input ciphertext, then polls the execution
//! until it reaches a terminal state.

mod client;
mod client_config;
mod client_identity;
mod execution_view;
mod final_result;
mod health_response;
mod http_transport;
mod result_decryptor;
mod start_workflow_response;
mod task_encryptor;
mod workflow_spec;
mod workflow_spec_builder;

pub use client::Client;
pub use client_config::ClientConfig;
pub use client_identity::ClientIdentity;
pub use execution_view::ExecutionView;
pub use final_result::FinalResult;
pub use health_response::HealthResponse;
pub use http_transport::HttpTransport;
pub use result_decryptor::ResultDecryptor;
pub use start_workflow_response::StartWorkflowResponse;
pub use task_encryptor::TaskEncryptor;
pub use workflow_spec::WorkflowSpec;
pub use workflow_spec_builder::WorkflowSpecBuilder;
