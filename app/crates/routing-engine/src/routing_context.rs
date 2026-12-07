use serde::{Deserialize, Serialize};

/// Plaintext routing inputs for one payment attempt.
///
/// This value is decrypted and used only inside the worker. It is never serialized to the
/// control plane, never logged, and never stored. Only the resulting connector id and branch
/// index leave the worker, inside a signed [`contracts::ControlToken`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutingContext {
    /// Merchant identifier the payment belongs to.
    pub merchant_id: String,
    /// Amount in the currency's minor unit.
    pub amount_minor: i64,
    /// ISO-4217 currency code, for example `USD`.
    pub currency: String,
    /// Payment method, for example `card` or `bank_transfer`.
    pub method: String,
    /// Optional ISO-3166 country code of the buyer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Optional card network, for example `visa`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<String>,
    /// Optional issuer identification number prefix, digits only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issuer_bin_prefix: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::RoutingContext;

    #[test]
    fn optional_fields_default_to_none() {
        let context: RoutingContext = serde_json::from_str(
            r#"{"merchant_id":"m-1","amount_minor":1000,"currency":"USD","method":"card"}"#,
        )
        .expect("context");
        assert_eq!(context.merchant_id, "m-1");
        assert_eq!(context.amount_minor, 1000);
        assert!(context.country.is_none());
        assert!(context.network.is_none());
        assert!(context.issuer_bin_prefix.is_none());
    }
}
