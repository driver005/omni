//! Provider-neutral worker runtime.
//!
//! A connector binary names one provider and runs [`Worker`], which loads that provider's
//! credentials, publishes its prekey bundle, and claims only its task namespace.

pub mod config;
pub mod context;
pub mod dispatcher;
pub mod encryptor;
pub mod failure;
pub mod identity;
pub mod mapper;
pub mod session;
pub mod worker;

pub use config::ConnectorConfig;
pub use context::WorkerContext;
pub use dispatcher::TaskDispatcher;
pub use encryptor::ResultEncryptor;
pub use failure::TaskFailure;
pub use identity::WorkerIdentity;
pub use mapper::ResultMapper;
pub use session::SessionResponder;
pub use worker::Worker;
