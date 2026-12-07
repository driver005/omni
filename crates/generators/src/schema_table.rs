use serde::{Deserialize, Serialize};

use crate::schema_column::SchemaColumn;
use crate::schema_foreign_key::SchemaForeignKey;

/// One table in the schema graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaTable {
    name: String,
    #[serde(default)]
    columns: Vec<SchemaColumn>,
    #[serde(default)]
    foreign_keys: Vec<SchemaForeignKey>,
}

impl SchemaTable {
    /// Starts a table with no columns.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            columns: Vec::new(),
            foreign_keys: Vec::new(),
        }
    }

    /// Appends one column, keeping declaration order.
    #[must_use]
    pub fn with_column(mut self, column: SchemaColumn) -> Self {
        self.columns.push(column);
        self
    }

    /// Appends one foreign key.
    #[must_use]
    pub fn with_foreign_key(mut self, key: SchemaForeignKey) -> Self {
        self.foreign_keys.push(key);
        self
    }

    /// Foreign keys declared on this table.
    #[must_use]
    pub fn foreign_keys(&self) -> &[SchemaForeignKey] {
        &self.foreign_keys
    }

    /// Table name as it appears in the schema.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Columns in declaration order.
    #[must_use]
    pub fn columns(&self) -> &[SchemaColumn] {
        &self.columns
    }

    /// Primary-key column, when the table declares one.
    #[must_use]
    pub fn primary_key(&self) -> Option<&SchemaColumn> {
        self.columns.iter().find(|column| column.is_primary_key())
    }

    /// Name of the primary key used in generated item paths, defaulting to `id`.
    #[must_use]
    pub fn key_name(&self) -> &str {
        self.primary_key().map_or("id", SchemaColumn::name)
    }

    /// Columns that may appear in filters, sort keys, and write payloads.
    #[must_use]
    pub fn query_columns(&self) -> Vec<&SchemaColumn> {
        self.columns
            .iter()
            .filter(|column| column.is_queryable())
            .collect()
    }

    /// Columns accepted in create/patch payloads.
    ///
    /// Ciphertext columns are writable: the server stores opaque bytes and never inspects
    /// them. Primary keys and timestamp columns managed by the database are excluded.
    #[must_use]
    pub fn writable_columns(&self) -> Vec<&SchemaColumn> {
        self.columns
            .iter()
            .filter(|column| !column.is_primary_key() && !self.is_server_generated(column))
            .collect()
    }

    /// Whether the database owns this column's value.
    #[must_use]
    pub fn is_server_generated(&self, column: &SchemaColumn) -> bool {
        matches!(column.name(), "created_at" | "updated_at" | "finished_at")
    }

    /// Whether the table is a task queue, which gets claim/result operations.
    #[must_use]
    pub fn is_task_table(&self) -> bool {
        let has = |name: &str| self.columns.iter().any(|column| column.name() == name);
        has("task_type") && has("status") && has("lease_until")
    }
}
