use serde::{Deserialize, Serialize};

/// A payment operation a connector can advertise.
///
/// Capabilities are declarative: a connector lists them in its [`crate::core::ConnectorManifest`]
/// and the routing layer refuses to send an unsupported operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Reserve funds on a payment method.
    Authorize,
    /// Capture a previously authorized payment.
    Capture,
    /// Cancel an authorization that has not been captured.
    Void,
    /// Return captured funds to the payment method.
    Refund,
    /// Transfer funds to a connected account or bank account.
    Payout,
    /// Store or reference a reusable payment mandate.
    Mandate,
    /// Open or manage a chargeback.
    Dispute,
}

impl Capability {
    /// Stable lowercase wire name.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Authorize => "authorize",
            Self::Capture => "capture",
            Self::Void => "void",
            Self::Refund => "refund",
            Self::Payout => "payout",
            Self::Mandate => "mandate",
            Self::Dispute => "dispute",
        }
    }

    /// Parses a wire name, returning `None` for unknown capabilities.
    #[must_use]
    pub fn from_wire(value: &str) -> Option<Self> {
        match value {
            "authorize" => Some(Self::Authorize),
            "capture" => Some(Self::Capture),
            "void" => Some(Self::Void),
            "refund" => Some(Self::Refund),
            "payout" => Some(Self::Payout),
            "mandate" => Some(Self::Mandate),
            "dispute" => Some(Self::Dispute),
            _ => None,
        }
    }
}

impl std::fmt::Display for Capability {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::Capability;

    #[test]
    fn wire_names_round_trip() {
        for capability in [
            Capability::Authorize,
            Capability::Capture,
            Capability::Void,
            Capability::Refund,
            Capability::Payout,
            Capability::Mandate,
            Capability::Dispute,
        ] {
            assert_eq!(Capability::from_wire(capability.as_str()), Some(capability));
        }
    }

    #[test]
    fn unknown_capability_is_rejected() {
        assert!(Capability::from_wire("settle").is_none());
    }
}
