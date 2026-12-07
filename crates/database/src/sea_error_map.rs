use errors::AppError;
use errors::ErrorKind;
use sea_orm::ConnAcquireErr;
use sea_orm::DbErr;
use sea_orm::SqlErr;

/// Translates `sea_orm` failures into shared application errors.
///
/// Covers missing rows, connection-acquire failures, unique/foreign-key violations and
/// everything else the driver reports.
#[derive(Debug, Default, Clone, Copy)]
pub struct SeaErrorMap;

impl SeaErrorMap {
    /// Creates the mapper.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Maps one `SeaORM` error onto [`AppError`].
    #[must_use]
    pub fn map(&self, error: DbErr) -> AppError {
        match &error {
            DbErr::RecordNotFound(_) => AppError::not_found("row not found"),
            DbErr::ConnectionAcquire(ConnAcquireErr::Timeout) => {
                AppError::request(ErrorKind::Unavailable, "database pool timed out")
            }
            DbErr::ConnectionAcquire(ConnAcquireErr::ConnectionClosed) => {
                AppError::request(ErrorKind::Unavailable, "database pool closed")
            }
            other => match other.sql_err() {
                Some(SqlErr::UniqueConstraintViolation(_)) => {
                    AppError::conflict("row already exists")
                }
                Some(SqlErr::ForeignKeyConstraintViolation(_)) => {
                    AppError::bad_request("referenced row does not exist")
                }
                _ => AppError::Storage(other.to_string()),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use errors::ErrorKind;

    use super::SeaErrorMap;

    #[test]
    fn missing_row_becomes_not_found() {
        let mapped = SeaErrorMap.map(sea_orm::DbErr::RecordNotFound("messages".to_owned()));
        assert_eq!(mapped.kind(), ErrorKind::NotFound);
        assert_eq!(mapped.code(), "NOT_FOUND");
    }

    #[test]
    fn pool_timeout_becomes_unavailable() {
        let mapped = SeaErrorMap.map(sea_orm::DbErr::ConnectionAcquire(
            sea_orm::ConnAcquireErr::Timeout,
        ));
        assert_eq!(mapped.kind(), ErrorKind::Unavailable);
        assert_eq!(mapped.code(), "UNAVAILABLE");
    }

    #[test]
    fn unknown_failure_stays_internal() {
        let mapped = SeaErrorMap.map(sea_orm::DbErr::Custom("boom".to_owned()));
        assert_eq!(mapped.kind(), ErrorKind::Internal);
    }
}
