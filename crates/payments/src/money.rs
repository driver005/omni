use errors::AppError;
use serde::{Deserialize, Serialize};

/// Non-negative money amount in the currency's minor unit.
///
/// Currencies with more than two decimal places are rejected by the caller before the amount
/// reaches this type; `amount_minor` is interpreted with the currency exponent the merchant
/// agreed on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    pub amount_minor: i64,
    pub currency: String,
}

impl Money {
    /// Validates and builds an amount.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the amount is negative or the currency is not a
    /// three-letter uppercase ISO-4217 code.
    pub fn new(amount_minor: i64, currency: impl Into<String>) -> Result<Self, AppError> {
        if amount_minor < 0 {
            return Err(AppError::bad_request("amount must not be negative"));
        }
        let currency = currency.into();
        if !Self::is_iso_currency(&currency) {
            return Err(AppError::bad_request(
                "currency must be a three-letter uppercase ISO-4217 code",
            ));
        }
        Ok(Self {
            amount_minor,
            currency,
        })
    }

    /// A zero amount in `currency`.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the currency code is invalid.
    pub fn zero(currency: impl Into<String>) -> Result<Self, AppError> {
        Self::new(0, currency)
    }

    /// Whether the amount is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.amount_minor == 0
    }

    fn is_iso_currency(currency: &str) -> bool {
        currency.len() == 3 && currency.bytes().all(|byte| byte.is_ascii_uppercase())
    }
}

#[cfg(test)]
mod tests {
    use super::Money;

    #[test]
    fn accepts_positive_amount_and_uppercase_currency() {
        let money = Money::new(1999, "USD").expect("valid money");
        assert_eq!(money.amount_minor, 1999);
        assert_eq!(money.currency, "USD");
        assert!(!money.is_zero());
    }

    #[test]
    fn accepts_zero_amount() {
        let money = Money::zero("EUR").expect("valid money");
        assert!(money.is_zero());
    }

    #[test]
    fn rejects_negative_amount() {
        assert!(Money::new(-1, "USD").is_err());
    }

    #[test]
    fn rejects_lowercase_currency() {
        assert!(Money::new(100, "usd").is_err());
    }

    #[test]
    fn rejects_wrong_length_currency() {
        assert!(Money::new(100, "US").is_err());
        assert!(Money::new(100, "USDT").is_err());
    }

    #[test]
    fn rejects_non_letter_currency() {
        assert!(Money::new(100, "U5D").is_err());
    }

    #[test]
    fn roundtrips_through_json() {
        let money = Money::new(250, "GBP").expect("valid money");
        let encoded = serde_json::to_string(&money).expect("serialize");
        let decoded: Money = serde_json::from_str(&encoded).expect("deserialize");
        assert_eq!(decoded, money);
    }
}
