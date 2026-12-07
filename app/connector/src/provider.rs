use std::sync::Arc;

use crate::core::{Capability, Connector, ConnectorError, ConnectorManifest, HttpTransport};
use crate::credential_field::CredentialField;
use crate::credentials::Credentials;
use crate::operation::Operation;

/// Static description and factory for one connector.
///
/// Implemented by a zero-sized type per provider. Every piece of manifest data and every task verb
/// is an associated constant, so a worker binary that names one provider cannot claim another
/// provider's namespace at runtime.
pub trait Provider: Send + Sync + 'static {
    /// Stable connector id, also the task namespace prefix, for example `stripe`.
    const ID: &'static str;

    /// Human-readable connector name.
    const DISPLAY_NAME: &'static str;

    /// Operations this provider implements, in lifecycle order.
    const OPERATIONS: &'static [Operation];

    /// Currencies advertised in the manifest.
    const CURRENCIES: &'static [&'static str];

    /// Countries advertised in the manifest.
    const COUNTRIES: &'static [&'static str];

    /// Credentials the worker loads, in declaration order.
    const CREDENTIALS: &'static [CredentialField];

    /// Capabilities advertised beyond the ones implied by [`Self::OPERATIONS`].
    const EXTRA_CAPABILITIES: &'static [Capability] = &[];

    /// Whether the provider implements the read-only `sync` operation.
    const SUPPORTS_SYNC: bool = false;

    /// Whether the provider can cancel a payout after it was created.
    const SUPPORTS_PAYOUT_CANCEL: bool = false;

    /// Builds the connector from validated credentials.
    ///
    /// # Errors
    ///
    /// Returns a connector error when a credential is unusable or the manifest is invalid.
    fn build(
        credentials: &Credentials,
        transport: Arc<dyn HttpTransport>,
    ) -> Result<Arc<dyn Connector>, ConnectorError>;

    /// Whether the manifest advertises a sandbox endpoint.
    ///
    /// Providers without an explicit sandbox credential decide from their endpoint instead.
    #[must_use]
    fn sandbox(credentials: &Credentials) -> bool {
        credentials.flag_or("sandbox", true)
    }

    /// Assembles the manifest from the provider constants.
    ///
    /// # Errors
    ///
    /// Returns a connector error when the assembled manifest fails validation.
    fn manifest(credentials: &Credentials) -> Result<ConnectorManifest, ConnectorError> {
        let mut builder = ConnectorManifest::builder()
            .id(Self::ID)
            .display_name(Self::DISPLAY_NAME)
            .sandbox(Self::sandbox(credentials));
        for currency in Self::CURRENCIES {
            builder = builder.currency(*currency);
        }
        for country in Self::COUNTRIES {
            builder = builder.country(*country);
        }
        for operation in Self::OPERATIONS {
            builder = builder.capability(operation.capability());
        }
        for capability in Self::EXTRA_CAPABILITIES {
            builder = builder.capability(*capability);
        }
        builder
            .build()
            .map_err(|error| ConnectorError::new("invalid_manifest", error.to_string(), false))
    }

    /// Qualified task types for this provider, in lifecycle order.
    #[must_use]
    fn task_types() -> Vec<String> {
        let mut task_types: Vec<String> = Self::OPERATIONS
            .iter()
            .map(|operation| operation.task_type(Self::ID))
            .collect();
        if Self::SUPPORTS_SYNC {
            task_types.push(format!("{}.sync", Self::ID));
        }
        if Self::SUPPORTS_PAYOUT_CANCEL {
            task_types.push(format!("{}.payout_cancel", Self::ID));
        }
        task_types
    }

    /// Whether a qualified task type belongs to this provider and an implemented operation.
    #[must_use]
    fn accepts_task_type(value: &str) -> bool {
        if Self::SUPPORTS_SYNC && value == format!("{}.sync", Self::ID) {
            return true;
        }
        if Self::SUPPORTS_PAYOUT_CANCEL && value == format!("{}.payout_cancel", Self::ID) {
            return true;
        }
        Operation::from_task_type(Self::ID, value)
            .is_some_and(|operation| Self::OPERATIONS.contains(&operation))
    }
}
