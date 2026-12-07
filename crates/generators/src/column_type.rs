use serde::{Deserialize, Serialize};

/// Physical shape of a schema column, independent of the database dialect.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnType {
    /// Universally unique identifier.
    Uuid,
    /// Variable-length text.
    #[default]
    Text,
    /// 32-bit signed integer.
    Integer,
    /// 64-bit signed integer.
    BigInteger,
    /// Double-precision float.
    Float,
    /// Boolean flag.
    Boolean,
    /// Timestamp with time zone, stored as RFC 3339 text.
    Timestamp,
    /// JSON document of arbitrary shape.
    Json,
    /// Raw binary payload.
    Bytea,
}

impl ColumnType {
    /// The Rust type used for this column in generated REST models.
    ///
    /// The REST surface renders identifiers and binary payloads as strings so generated DTOs
    /// stay free of extra imports; entity generation maps to the precise type instead.
    #[must_use]
    pub fn rust_type(&self) -> &'static str {
        match self {
            Self::Uuid | Self::Text | Self::Timestamp | Self::Bytea => "String",
            Self::Integer | Self::BigInteger => "i64",
            Self::Float => "f64",
            Self::Boolean => "bool",
            Self::Json => "serde_json::Value",
        }
    }
}
