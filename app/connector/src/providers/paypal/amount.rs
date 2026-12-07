use crate::core::ConnectorError;
use serde_json::{Value, json};

/// Amount converted to PayPal's decimal string representation.
///
/// `amount_minor` is expressed in the currency's smallest unit. Most currencies use two
/// decimals, a handful use none, and a handful use three. An unsupported or negative amount is
/// rejected before a request is built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayPalAmount {
    currency_code: String,
    value: String,
}

impl PayPalAmount {
    /// Converts a minor-unit amount to a decimal string for `currency`.
    pub fn from_minor(currency: &str, amount_minor: i64) -> Result<Self, ConnectorError> {
        let currency_code = currency.trim().to_ascii_uppercase();
        if currency_code.len() != 3
            || !currency_code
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
        let exponent = Self::exponent(&currency_code);
        let value = if exponent == 0 {
            amount_minor.to_string()
        } else {
            let factor = 10_i64.pow(u32::from(exponent));
            let whole = amount_minor / factor;
            let fraction = amount_minor % factor;
            format!("{whole}.{fraction:0width$}", width = usize::from(exponent))
        };
        Ok(Self {
            currency_code,
            value,
        })
    }

    /// Uppercase ISO-4217 currency code.
    #[cfg(test)]
    #[must_use]
    pub fn currency_code(&self) -> &str {
        &self.currency_code
    }

    /// Decimal amount string, for example `10.00`.
    #[cfg(test)]
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// PayPal `amount` object.
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "currency_code": self.currency_code,
            "value": self.value,
        })
    }

    fn exponent(currency_code: &str) -> u8 {
        match currency_code {
            "HUF" | "JPY" | "TWD" => 0,
            "BHD" | "JOD" | "KWD" | "OMR" | "TND" => 3,
            _ => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PayPalAmount;

    #[test]
    fn formats_two_decimal_currencies() {
        let amount = PayPalAmount::from_minor("usd", 1_005).expect("amount");
        assert_eq!(amount.currency_code(), "USD");
        assert_eq!(amount.value(), "10.05");
        assert_eq!(amount.to_json()["value"], "10.05");
    }

    #[test]
    fn formats_zero_decimal_currencies() {
        let amount = PayPalAmount::from_minor("JPY", 500).expect("amount");
        assert_eq!(amount.value(), "500");
    }

    #[test]
    fn formats_three_decimal_currencies() {
        let amount = PayPalAmount::from_minor("KWD", 1_234).expect("amount");
        assert_eq!(amount.value(), "1.234");
    }

    #[test]
    fn rejects_negative_and_malformed_amounts() {
        assert!(PayPalAmount::from_minor("USD", -1).is_err());
        assert!(PayPalAmount::from_minor("US", 100).is_err());
    }
}
