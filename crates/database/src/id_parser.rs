use errors::AppError;
use uuid::Uuid;

/// Parses string identifiers into UUIDs, returning a request error on malformed input.
#[derive(Debug, Default, Clone, Copy)]
pub struct IdParser;

impl IdParser {
    /// Creates the parser.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Parses one UUID or fails with a bad-request error naming the field.
    pub fn uuid(&self, value: &str) -> Result<Uuid, AppError> {
        Uuid::parse_str(value)
            .map_err(|_| AppError::bad_request(format!("invalid identifier: {value}")))
    }
}

#[cfg(test)]
mod tests {
    use super::IdParser;

    #[test]
    fn accepts_a_canonical_uuid() {
        let id = uuid::Uuid::now_v7().to_string();
        assert_eq!(IdParser.uuid(&id).expect("valid uuid").to_string(), id);
    }

    #[test]
    fn rejects_garbage_as_bad_request() {
        let error = IdParser.uuid("nope").expect_err("must fail");
        assert_eq!(error.kind(), errors::ErrorKind::BadRequest);
    }
}
