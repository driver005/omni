use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;

use sea_orm::DbErr;

/// Failure while applying the embedded migration set.
#[derive(Debug)]
pub enum MigrationError {
    /// A previously applied file changed after it was recorded.
    ChecksumMismatch {
        /// Version key of the changed script.
        version: String,
        /// Checksum recorded when the script was applied.
        recorded: String,
        /// Checksum of the script on disk.
        current: String,
    },
    /// The database rejected a statement or the migration bookkeeping query.
    Database(DbErr),
}

impl Display for MigrationError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChecksumMismatch {
                version,
                recorded,
                current,
            } => write!(
                formatter,
                "migration {version} was modified after it was applied (recorded {recorded}, current {current})"
            ),
            Self::Database(error) => write!(formatter, "migration failed: {error}"),
        }
    }
}

impl std::error::Error for MigrationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            Self::ChecksumMismatch { .. } => None,
        }
    }
}

impl From<DbErr> for MigrationError {
    fn from(error: DbErr) -> Self {
        Self::Database(error)
    }
}
