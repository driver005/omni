use errors::AppError;

/// Shared validators for blind inputs: text fields, ciphertext, and idempotency keys.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Checks;

impl Checks {
    /// Rejects blank text.
    pub(crate) fn text(value: &str, field: &str) -> Result<(), AppError> {
        if value.trim().is_empty() {
            return Err(AppError::bad_request(format!("{field} must not be empty")));
        }
        Ok(())
    }

    /// Rejects blank ciphertext.
    pub(crate) fn ciphertext(value: &str, field: &str) -> Result<(), AppError> {
        Self::text(value, field)
    }

    /// Enforces length `8..=128` and the `[A-Za-z0-9_-]` alphabet.
    pub(crate) fn idempotency_key(value: &str) -> Result<(), AppError> {
        if value.len() < 8 || value.len() > 128 {
            return Err(AppError::bad_request(
                "idempotency_key must be 8..=128 characters",
            ));
        }
        if !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
        {
            return Err(AppError::bad_request(
                "idempotency_key may only contain [A-Za-z0-9_-]",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Checks;

    #[test]
    fn text_rejects_blank_values() {
        assert!(Checks::text("", "field").is_err());
        assert!(Checks::text("   ", "field").is_err());
        assert!(Checks::text("value", "field").is_ok());
    }

    #[test]
    fn idempotency_key_accepts_valid_alphabet() {
        assert!(Checks::idempotency_key("abcDEF_123-xyz").is_ok());
    }

    #[test]
    fn idempotency_key_rejects_bad_alphabet() {
        assert!(Checks::idempotency_key("abc def 123").is_err());
        assert!(Checks::idempotency_key("abc.def.123").is_err());
    }

    #[test]
    fn idempotency_key_enforces_length_bounds() {
        assert!(Checks::idempotency_key("1234567").is_err());
        assert!(Checks::idempotency_key("12345678").is_ok());
        assert!(Checks::idempotency_key(&"a".repeat(128)).is_ok());
        assert!(Checks::idempotency_key(&"a".repeat(129)).is_err());
    }
}
