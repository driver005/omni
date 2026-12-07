//! Provider-neutral connector surface.
//!
//! These modules are the original SDK types, moved here unchanged so provider modules and the
//! worker runtime share one compilation unit.

pub mod capability;
pub mod connector;
pub mod connector_error;
pub mod connector_manifest;
pub mod connector_manifest_builder;
pub mod connector_request;
pub mod connector_response;
pub mod http_transport;
pub mod reqwest_transport;

pub use capability::Capability;
pub use connector::Connector;
pub use connector_error::ConnectorError;
pub use connector_manifest::ConnectorManifest;
pub use connector_manifest_builder::ConnectorManifestBuilder;
pub use connector_request::ConnectorRequest;
pub use connector_response::ConnectorResponse;
pub use http_transport::HttpTransport;
pub use reqwest_transport::ReqwestTransport;
