use serde::{Deserialize, Serialize};

/// One foreign key in the generator schema graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaForeignKey {
    column: String,
    table: String,
    ref_column: String,
}

impl SchemaForeignKey {
    /// Builds a foreign key description.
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

    /// Local column.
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
}
