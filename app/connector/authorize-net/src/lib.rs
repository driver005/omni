//! Authorize.net connector over the provider-neutral `connector` surface.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Authorize.net
//! REST calls and normalizes Authorize.net failures into [`connector::ConnectorError`].
//! Credentials and payment tokens are never logged.

mod authorize_net_connector;
mod authorize_net_connector_builder;

pub use authorize_net_connector::{AuthorizeNetConnector, DEFAULT_AUTHORIZE_NET_BASE_URL};
pub use authorize_net_connector_builder::AuthorizeNetConnectorBuilder;
