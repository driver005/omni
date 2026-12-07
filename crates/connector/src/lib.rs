//! Provider-neutral connector abstraction and the Stripe implementation.
//!
//! Connectors translate typed [`ConnectorRequest`] values into provider calls and normalize
//! provider failures into [`ConnectorError`]. Secrets and payment tokens are never logged.

mod capability;
mod connector;
mod connector_error;
mod connector_manifest;
mod connector_manifest_builder;
mod connector_request;
mod connector_response;
mod http_transport;
mod reqwest_transport;
mod stripe_connector;
mod stripe_connector_builder;

pub use capability::Capability;
pub use connector::Connector;
pub use connector_error::ConnectorError;
pub use connector_manifest::ConnectorManifest;
pub use connector_manifest_builder::ConnectorManifestBuilder;
pub use connector_request::ConnectorRequest;
pub use connector_response::ConnectorResponse;
pub use http_transport::HttpTransport;
pub use reqwest_transport::ReqwestTransport;
pub use stripe_connector::{DEFAULT_STRIPE_BASE_URL, StripeConnector};
pub use stripe_connector_builder::StripeConnectorBuilder;
