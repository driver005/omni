use serde::{Deserialize, Serialize};

/// One foreign key from a local column to a referenced column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForeignKey {
    column: String,
    table: String,
    ref_column: String,
}

impl ForeignKey {
    /// Builds a foreign key declaration.
    #[must_use]
    pub fn new(
        column: impl Into<String>,
        table: impl Into<String>,
        ref_column: impl Into<String>,
    ) -> Self {
        Self {
            column: column.into(),
            table: table.into(),
            ref_column: ref_column.into(),
        }
    }

    /// Local column holding the reference.
    #[must_use]
    pub fn column(&self) -> &str {
        &self.column
    }

    /// Referenced table.
    #[must_use]
    pub fn table(&self) -> &str {
        &self.table
    }

    /// Referenced column.
    #[must_use]
    pub fn ref_column(&self) -> &str {
        &self.ref_column
    }

    /// Canonical text fragment used for schema hashing.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        format!("{}->{}.{}", self.column, self.table, self.ref_column)
    }
}

#[cfg(test)]
mod tests {
    use super::ForeignKey;

    #[test]
    fn exposes_its_parts() {
        let key = ForeignKey::new("client_id", "clients", "id");
        assert_eq!(key.column(), "client_id");
        assert_eq!(key.table(), "clients");
        assert_eq!(key.ref_column(), "id");
        assert_eq!(key.fingerprint(), "client_id->clients.id");
    }
}
