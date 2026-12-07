use rust_decimal::Decimal;
use serde_json::Value;

use crate::core::ConnectorError;

/// A monetary amount rendered as a decimal string for a provider.
///
/// `amount_minor` is expressed in the currency's smallest unit. Most currencies use two decimals,
/// a handful use none, and a handful use three. Currency exponents live here once so every provider
/// formats amounts the same way; the provider decides the JSON shape from [`Self::currency`] and
/// [`Self::value`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyAmount {
    currency: String,
    value: String,
}

impl MoneyAmount {
    /// Converts a minor-unit amount to a decimal string for `currency`.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error for a malformed currency code or a negative amount.
    pub fn from_minor(currency: &str, amount_minor: i64) -> Result<Self, ConnectorError> {
        let currency = currency.trim().to_ascii_uppercase();
        if currency.len() != 3
            || !currency
                .chars()
                .all(|character| character.is_ascii_alphabetic())
        {
            return Err(ConnectorError::invalid_request(
                "currency must be a three-letter ISO-4217 code",
            ));
        }
        if amount_minor < 0 {
            return Err(ConnectorError::invalid_request(
                "amount must not be negative",
            ));
        }
        let exponent = Self::exponent(&currency);
        let value = Decimal::from_i128_with_scale(i128::from(amount_minor), exponent).to_string();
        Ok(Self { currency, value })
    }

    /// Uppercase ISO-4217 currency code.
    #[must_use]
    pub fn currency(&self) -> &str {
        &self.currency
    }

    /// Decimal amount string, for example `10.05`.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Amount as a bare JSON string, the shape Braintree expects.
    #[must_use]
    pub fn as_json_string(&self) -> Value {
        Value::String(self.value.clone())
    }

    /// Amount as `{"value", "currency"}`, the shape Mollie expects.
    #[must_use]
    pub fn as_value_currency(&self) -> Value {
        serde_json::json!({ "value": self.value, "currency": self.currency })
    }

    /// Amount as `{"currency_code", "value"}`, the shape PayPal expects.
    #[must_use]
    pub fn as_currency_code_value(&self) -> Value {
        serde_json::json!({ "currency_code": self.currency, "value": self.value })
    }

    fn exponent(currency: &str) -> u32 {
        match currency {
            "HUF" | "JPY" | "TWD" => 0,
            "BHD" | "JOD" | "KWD" | "OMR" | "TND" => 3,
            _ => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MoneyAmount;

    #[test]
    fn formats_two_decimal_currencies() {
        let amount = MoneyAmount::from_minor("usd", 1_005).expect("amount");
        assert_eq!(amount.currency(), "USD");
        assert_eq!(amount.value(), "10.05");
        assert_eq!(amount.as_json_string(), "10.05");
        assert_eq!(
            amount.as_value_currency(),
            serde_json::json!({"value": "10.05", "currency": "USD"})
        );
        assert_eq!(
            amount.as_currency_code_value(),
            serde_json::json!({"currency_code": "USD", "value": "10.05"})
        );
    }

    #[test]
    fn formats_zero_decimal_currencies() {
        let amount = MoneyAmount::from_minor("JPY", 500).expect("amount");
        assert_eq!(amount.value(), "500");
    }

    #[test]
    fn formats_three_decimal_currencies() {
        let amount = MoneyAmount::from_minor("KWD", 1_234).expect("amount");
        assert_eq!(amount.value(), "1.234");
    }

    #[test]
    fn keeps_small_amounts_exact() {
        assert_eq!(
            MoneyAmount::from_minor("USD", 1).expect("amount").value(),
            "0.01"
        );
        assert_eq!(
            MoneyAmount::from_minor("USD", 0).expect("amount").value(),
            "0.00"
        );
        assert_eq!(
            MoneyAmount::from_minor("KWD", 7).expect("amount").value(),
            "0.007"
        );
    }

    #[test]
    fn rejects_negative_and_malformed_amounts() {
        assert!(MoneyAmount::from_minor("USD", -1).is_err());
        assert!(MoneyAmount::from_minor("US", 100).is_err());
        assert!(MoneyAmount::from_minor("U1D", 100).is_err());
    }
}
