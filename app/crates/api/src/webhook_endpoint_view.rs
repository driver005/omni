use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Public projection of one merchant webhook endpoint.
///
/// The signing secret is never included; the URL is returned because the caller supplied it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebhookEndpointView {
    /// Endpoint id.
    pub id: String,
    /// Owning merchant id.
    pub merchant_id: String,
    /// Delivery URL.
    pub url: String,
    /// Event topics the endpoint subscribes to; empty means all.
    pub event_types: Vec<String>,
    /// `active` or `disabled`.
    pub status: String,
    /// Creation time.
    pub created_at: DateTime<Utc>,
}
