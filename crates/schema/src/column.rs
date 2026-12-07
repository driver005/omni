use serde::{Deserialize, Serialize};

use crate::column_type::ColumnType;

/// One column in a table definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Column {
    name: String,
    sql_type: ColumnType,
    nullable: bool,
    primary_key: bool,
    encrypted: bool,
}

impl Column {
    /// Starts a non-null, non-key, non-encrypted column.
    #[must_use]
    pub fn new(name: impl Into<String>, sql_type: ColumnType) -> Self {
        Self {
            name: name.into(),
            sql_type,
            nullable: false,
            primary_key: false,
            encrypted: false,
        }
    }

    /// Starts a text column, the type used for ciphertext.
    #[must_use]
    pub fn text(name: impl Into<String>) -> Self {
        Self::new(name, ColumnType::Text)
    }

    /// Sets whether the column accepts nulls.
    #[must_use]
    pub fn nullable(mut self, value: bool) -> Self {
        self.nullable = value;
        self
    }

    /// Marks the column as (part of) the primary key.
    #[must_use]
    pub fn primary_key(mut self) -> Self {
        self.primary_key = true;
        self.nullable = false;
        self
    }

    /// Marks the column as holding ciphertext.
    #[must_use]
    pub fn encrypted(mut self) -> Self {
        self.encrypted = true;
        self
    }

    /// Column name as written in SQL.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Declared storage type.
    #[must_use]
    pub fn sql_type(&self) -> ColumnType {
        self.sql_type
    }

    /// Whether the column accepts nulls.
    #[must_use]
    pub fn is_nullable(&self) -> bool {
        self.nullable
    }

    /// Whether the column is part of the primary key.
    #[must_use]
    pub fn is_primary_key(&self) -> bool {
        self.primary_key
    }

    /// Whether the column holds ciphertext, explicitly or by naming convention.
    #[must_use]
    pub fn is_encrypted(&self) -> bool {
        self.effective_encrypted()
    }

    /// Declared encrypted flag, before normalization.
    #[must_use]
    pub fn declared_encrypted(&self) -> bool {
        self.encrypted
    }

    /// Forces the encrypted flag on.
    pub fn mark_encrypted(&mut self) {
        self.encrypted = true;
    }

    /// Whether the name ends in `_ciphertext` (or is exactly `ciphertext`).
    ///
    /// Normalization uses this so an introspector cannot smuggle plaintext payload
    /// columns past the schema graph.
    #[must_use]
    pub fn name_implies_encryption(&self) -> bool {
        let lower = self.name.to_ascii_lowercase();
        lower == "ciphertext" || lower.ends_with("_ciphertext")
    }

    /// Canonical text fragment used for schema hashing.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}",
            self.name,
            self.sql_type.as_tag(),
            self.nullable,
            self.primary_key,
            self.effective_encrypted()
        )
    }

    fn effective_encrypted(&self) -> bool {
        self.encrypted || self.name_implies_encryption()
    }
}

#[cfg(test)]
mod tests {
    use super::Column;
    use crate::column_type::ColumnType;

    #[test]
    fn primary_key_is_never_nullable() {
        let column = Column::new("id", ColumnType::Uuid)
            .nullable(true)
            .primary_key();
        assert!(column.is_primary_key());
        assert!(!column.is_nullable());
    }

    #[test]
    fn ciphertext_names_are_encrypted_before_normalization() {
        let payload = Column::text("payload_ciphertext");
        let bare = Column::text("ciphertext");
        let plain = Column::text("name");
        assert!(payload.is_encrypted());
        assert!(bare.is_encrypted());
        assert!(!plain.is_encrypted());
        assert!(!plain.declared_encrypted());
    }

    #[test]
    fn fingerprint_changes_with_type_and_encryption() {
        let base = Column::text("v");
        let numeric = Column::new("v", ColumnType::Integer);
        assert_ne!(base.fingerprint(), numeric.fingerprint());
        assert_ne!(base.fingerprint(), base.clone().encrypted().fingerprint());
    }
}
