//! Generated REST surface: resource handlers over the control stores.
//!
//! Handlers are transport-agnostic service types. `ApiRouter` mounts them on the
//! routing table, which the transport layer serves through axum.

mod api_config;
mod api_handler;
mod api_operation;
mod api_router;
mod api_state;
mod api_state_builder;
mod authorizer;
mod bearer_authorizer;
#[path = "generated/rest_routes.rs"]
pub mod generated_routes;
#[path = "generated/tables.rs"]
pub mod generated_tables;

mod connector_workflow;
mod create_webhook_endpoint;
mod crud_handler;
mod crud_op;
mod crud_query;
mod crud_router;
mod crud_service;
mod json_body;
mod json_response;
mod key_api;
mod mandate_api;
mod mandate_view;
mod message_api;
mod payment_api;
mod payment_api_config;
mod payment_attempt_view;
mod payment_row;
mod payment_view;
mod payout_api;
mod payout_view;
mod query_params;
mod refund_view;
mod renew_task;
mod task_api;
mod webhook_endpoint_api;
mod webhook_endpoint_view;
mod workflow_api;

pub use api_config::ApiConfig;
pub use api_handler::ApiHandler;
pub use api_operation::ApiOperation;
pub use api_router::ApiRouter;
pub use api_state::ApiState;
pub use api_state_builder::ApiStateBuilder;
pub use authorizer::Authorizer;
pub use bearer_authorizer::BearerAuthorizer;
pub use connector_workflow::ConnectorWorkflow;
pub use create_webhook_endpoint::CreateWebhookEndpoint;
pub use crud_handler::CrudHandler;
pub use crud_op::CrudOp;
pub use crud_query::{CrudSql, ListQuery, SortSpec};
pub use crud_router::CrudRouter;
pub use crud_service::CrudService;
pub use json_body::JsonBody;
pub use json_response::JsonResponse;
pub use key_api::KeyApi;
pub use mandate_api::MandateApi;
pub use mandate_view::MandateView;
pub use message_api::{EnqueueMessage, MessageApi, PullMessages};
pub use payment_api::PaymentApi;
pub use payment_api_config::PaymentApiConfig;
pub use payment_attempt_view::PaymentAttemptView;
pub use payment_view::PaymentView;
pub use payout_api::PayoutApi;
pub use payout_view::PayoutView;
pub use query_params::QueryParams;
pub use refund_view::RefundView;
pub use renew_task::RenewTask;
pub use task_api::TaskApi;
pub use webhook_endpoint_api::WebhookEndpointApi;
pub use webhook_endpoint_view::WebhookEndpointView;
pub use workflow_api::{StartExecution, WorkflowApi};
