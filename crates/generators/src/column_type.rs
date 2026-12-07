use serde::{Deserialize, Serialize};

/// Physical shape of a schema column, independent of the database dialect.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnType {
    /// Variable-length text.
    #[default]
    Text,
    /// 64-bit signed integer.
    Integer,
    /// Double-precision float.
    Float,
    /// Boolean flag.
    Boolean,
    /// Timestamp stored as RFC 3339 text.
    Timestamp,
    /// JSON document of arbitrary shape.
    Json,
}

impl ColumnType {
    /// The Rust type used for this column in generated models.
    #[must_use]
    pub fn rust_type(&self) -> &'static str {
        match self {
            Self::Text | Self::Timestamp => "String",
            Self::Integer => "i64",
            Self::Float => "f64",
            Self::Boolean => "bool",
            Self::Json => "serde_json::Value",
        }
    }
}
