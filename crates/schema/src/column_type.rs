use serde::{Deserialize, Serialize};

/// Storage type of one schema column.
///
/// Deliberately dialect-neutral: generators translate these onto the concrete SQL
/// dialect they target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ColumnType {
    /// Universally unique identifier.
    Uuid,
    /// Variable-length text (ciphertext, names, status labels).
    Text,
    /// 32-bit signed integer.
    Integer,
    /// 64-bit signed integer.
    BigInteger,
    /// Boolean flag.
    Boolean,
    /// Timestamp with time zone.
    TimestampTz,
    /// Structured JSON document.
    Json,
    /// Raw binary payload.
    Bytea,
}

impl ColumnType {
    /// Canonical SQL type name emitted by generators.
    #[must_use]
    pub fn as_sql(&self) -> &'static str {
        match self {
            Self::Uuid => "UUID",
            Self::Text => "TEXT",
            Self::Integer => "INTEGER",
            Self::BigInteger => "BIGINT",
            Self::Boolean => "BOOLEAN",
            Self::TimestampTz => "TIMESTAMPTZ",
            Self::Json => "JSONB",
            Self::Bytea => "BYTEA",
        }
    }

    /// Stable lowercase tag used in schema fingerprints.
    #[must_use]
    pub fn as_tag(&self) -> &'static str {
        match self {
            Self::Uuid => "uuid",
            Self::Text => "text",
            Self::Integer => "integer",
            Self::BigInteger => "biginteger",
            Self::Boolean => "boolean",
            Self::TimestampTz => "timestamptz",
            Self::Json => "json",
            Self::Bytea => "bytea",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ColumnType;

    #[test]
    fn every_variant_has_distinct_sql_and_tag() {
        let all = [
            ColumnType::Uuid,
            ColumnType::Text,
            ColumnType::Integer,
            ColumnType::BigInteger,
            ColumnType::Boolean,
            ColumnType::TimestampTz,
            ColumnType::Json,
            ColumnType::Bytea,
        ];
        let mut sql = Vec::new();
        let mut tags = Vec::new();
        for column_type in all {
            sql.push(column_type.as_sql());
            tags.push(column_type.as_tag());
        }
        sql.sort_unstable();
        sql.dedup();
        tags.sort_unstable();
        tags.dedup();
        assert_eq!(sql.len(), all.len());
        assert_eq!(tags.len(), all.len());
        assert_eq!(ColumnType::Uuid.as_sql(), "UUID");
        assert_eq!(ColumnType::TimestampTz.as_sql(), "TIMESTAMPTZ");
    }
}
