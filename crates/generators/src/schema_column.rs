use serde::{Deserialize, Serialize};

use crate::column_type::ColumnType;

/// One column of a [`crate::SchemaTable`].
///
/// `encrypted` means the stored value is ciphertext: it may appear in responses, but never in
/// filters, sort keys, or write payloads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaColumn {
    name: String,
    #[serde(default)]
    column_type: ColumnType,
    #[serde(default)]
    encrypted: bool,
    #[serde(default)]
    nullable: bool,
    #[serde(default)]
    primary_key: bool,
}

impl SchemaColumn {
    /// Starts a column with a name and physical type; flags default to `false`.
    #[must_use]
    pub fn new(name: impl Into<String>, column_type: ColumnType) -> Self {
        Self {
            name: name.into(),
            column_type,
            encrypted: false,
            nullable: false,
            primary_key: false,
        }
    }

    /// Marks the column as ciphertext: output-only, never filterable or writable.
    #[must_use]
    pub fn with_encrypted(mut self, encrypted: bool) -> Self {
        self.encrypted = encrypted;
        self
    }

    /// Marks the column as nullable.
    #[must_use]
    pub fn with_nullable(mut self, nullable: bool) -> Self {
        self.nullable = nullable;
        self
    }

    /// Marks the column as the table primary key.
    #[must_use]
    pub fn with_primary_key(mut self, primary_key: bool) -> Self {
        self.primary_key = primary_key;
        self
    }

    /// Column name as it appears in the schema.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Physical shape of the column.
    #[must_use]
    pub fn column_type(&self) -> ColumnType {
        self.column_type
    }

    /// Whether the stored value is ciphertext.
    #[must_use]
    pub fn is_encrypted(&self) -> bool {
        self.encrypted
    }

    /// Whether the column accepts null.
    #[must_use]
    pub fn is_nullable(&self) -> bool {
        self.nullable
    }

    /// Whether the column is the table primary key.
    #[must_use]
    pub fn is_primary_key(&self) -> bool {
        self.primary_key
    }

    /// Whether the column may be used in filters, sort keys, or write payloads.
    #[must_use]
    pub fn is_queryable(&self) -> bool {
        !self.encrypted
    }
}
