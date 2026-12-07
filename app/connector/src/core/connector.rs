use async_trait::async_trait;

use crate::core::connector_error::ConnectorError;
use crate::core::connector_manifest::ConnectorManifest;
use crate::core::connector_request::ConnectorRequest;
use crate::core::connector_response::ConnectorResponse;

/// One payment provider behind a stable, provider-neutral surface.
///
/// `authorize` is required; the remaining operations default to
/// [`ConnectorError::unsupported`] so a connector only implements what its provider allows.
#[async_trait]
pub trait Connector: Send + Sync {
    /// Static provider description.
    fn manifest(&self) -> &ConnectorManifest;

    /// Reserves funds on a payment method.
    async fn authorize(
        &self,
        request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError>;

    /// Captures a previously authorized payment.
    async fn capture(
        &self,
        _request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        Err(ConnectorError::unsupported("capture"))
    }

    /// Cancels an uncaptured authorization.
    async fn void(&self, _request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        Err(ConnectorError::unsupported("void"))
    }

    /// Returns captured funds to the payment method.
    async fn refund(
        &self,
        _request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        Err(ConnectorError::unsupported("refund"))
    }

    /// Transfers funds to a connected account or bank account.
    async fn payout(
        &self,
        _request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        Err(ConnectorError::unsupported("payout"))
    }

    /// Cancels a payout that has not settled.
    async fn cancel_payout(
        &self,
        _request: &ConnectorRequest,
    ) -> Result<ConnectorResponse, ConnectorError> {
        Err(ConnectorError::unsupported("cancel_payout"))
    }

    /// Pulls the provider's current state for a payment reference.
    ///
    /// Read-only: nothing is reserved, captured or refunded. The response carries the provider
    /// status so the caller can reconcile its own view.
    async fn sync(&self, _request: &ConnectorRequest) -> Result<ConnectorResponse, ConnectorError> {
        Err(ConnectorError::unsupported("sync"))
    }
}
