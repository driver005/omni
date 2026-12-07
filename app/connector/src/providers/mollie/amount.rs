use crate::core::ConnectorError;
use serde_json::{Value, json};

/// Amount converted to Mollie's decimal string representation.
///
/// `amount_minor` is expressed in the currency's smallest unit. Most currencies use two
/// decimals, a handful use none, and a handful use three. An unsupported or negative amount is
/// rejected before a request is built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MollieAmount {
    currency: String,
    value: String,
}

impl MollieAmount {
    /// Converts a minor-unit amount to a decimal string for `currency`.
    pub fn from_minor(currency: &str, amount_minor: i64) -> Result<Self, ConnectorError> {
        let currency = currency.trim().to_ascii_uppercase();
        if currency.len() != 3 || !currency.chars().all(|value| value.is_ascii_alphabetic()) {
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
        let value = if exponent == 0 {
            amount_minor.to_string()
        } else {
            let factor = 10_i64.pow(u32::from(exponent));
            let whole = amount_minor / factor;
            let fraction = amount_minor % factor;
            format!("{whole}.{fraction:0width$}", width = usize::from(exponent))
        };
        Ok(Self { currency, value })
    }

    /// Uppercase ISO-4217 currency code.
    #[cfg(test)]
    #[must_use]
    pub fn currency(&self) -> &str {
        &self.currency
    }

    /// Decimal amount string, for example `12.34`.
    #[cfg(test)]
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Mollie `amount` object.
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "value": self.value,
            "currency": self.currency,
        })
    }

    fn exponent(currency: &str) -> u8 {
        match currency {
            "HUF" | "JPY" | "TWD" => 0,
            "BHD" | "JOD" | "KWD" | "OMR" | "TND" => 3,
            _ => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MollieAmount;

    #[test]
    fn formats_two_decimal_currencies() {
        let amount = MollieAmount::from_minor("eur", 1_234).expect("amount");
        assert_eq!(amount.currency(), "EUR");
        assert_eq!(amount.value(), "12.34");
        assert_eq!(amount.to_json()["value"], "12.34");
        assert_eq!(amount.to_json()["currency"], "EUR");
    }

    #[test]
    fn formats_zero_decimal_currencies() {
        let amount = MollieAmount::from_minor("JPY", 500).expect("amount");
        assert_eq!(amount.value(), "500");
    }

    #[test]
    fn formats_three_decimal_currencies() {
        let amount = MollieAmount::from_minor("KWD", 1_234).expect("amount");
        assert_eq!(amount.value(), "1.234");
    }

    #[test]
    fn rejects_negative_and_malformed_amounts() {
        assert!(MollieAmount::from_minor("EUR", -1).is_err());
        assert!(MollieAmount::from_minor("EU", 100).is_err());
    }
}
