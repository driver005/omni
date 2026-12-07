use errors::AppError;
use errors::ErrorKind;
use sqlx::Error;

/// Translates `sqlx` failures into shared application errors.
///
/// An instance method (not a free function) so call sites read as pipeline steps:
/// `.map_err(|error| SqlErrorMap.map(error))`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SqlErrorMap;

impl SqlErrorMap {
    /// Creates the mapper.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Maps one driver error onto [`AppError`].
    #[must_use]
    pub fn map(&self, error: sqlx::Error) -> AppError {
        match error {
            Error::RowNotFound => AppError::not_found("row not found"),
            Error::PoolTimedOut => {
                AppError::request(ErrorKind::Unavailable, "database pool timed out")
            }
            Error::PoolClosed => AppError::request(ErrorKind::Unavailable, "database pool closed"),
            Error::Database(database_error) => {
                if database_error.is_unique_violation() {
                    AppError::conflict("row already exists")
                } else if database_error.is_foreign_key_violation() {
                    AppError::bad_request("referenced row does not exist")
                } else if database_error.is_check_violation() {
                    AppError::request(
                        ErrorKind::Unprocessable,
                        "row violates a database constraint",
                    )
                } else {
                    AppError::Storage(database_error.message().to_owned())
                }
            }
            Error::ColumnNotFound(name) => {
                AppError::internal(format!("missing column in result set: {name}"))
            }
            other => AppError::Storage(other.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;

    use super::SqlErrorMap;

    #[test]
    fn missing_row_becomes_not_found() {
        let mapped = SqlErrorMap.map(sqlx::Error::RowNotFound);
        assert_eq!(mapped.kind(), ErrorKind::NotFound);
        assert_eq!(mapped.code(), "NOT_FOUND");
    }

    #[test]
    fn pool_timeout_becomes_unavailable() {
        let mapped = SqlErrorMap.map(sqlx::Error::PoolTimedOut);
        assert_eq!(mapped.kind(), ErrorKind::Unavailable);
        assert_eq!(mapped.code(), "UNAVAILABLE");
    }

    #[test]
    fn missing_column_becomes_internal() {
        let mapped = SqlErrorMap.map(sqlx::Error::ColumnNotFound("id".to_owned()));
        assert_eq!(mapped.kind(), ErrorKind::Internal);
    }
}
