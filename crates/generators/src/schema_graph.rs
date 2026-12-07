use serde::{Deserialize, Serialize};

use crate::schema_table::SchemaTable;

/// The schema graph generators read from.
///
/// [`crate::schema::SchemaGraph`] is the upstream type once the `schema` crate lands; this
/// mirror exists so the generator pipeline can be built and tested independently. Both sides
/// share the same JSON shape.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaGraph {
    tables: Vec<SchemaTable>,
}

impl SchemaGraph {
    /// Starts an empty graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds a graph from an existing table vector.
    #[must_use]
    pub fn with_tables(tables: Vec<SchemaTable>) -> Self {
        Self { tables }
    }

    /// Appends one table.
    #[must_use]
    pub fn with_table(mut self, table: SchemaTable) -> Self {
        self.tables.push(table);
        self
    }

    /// Tables in declaration order.
    #[must_use]
    pub fn tables(&self) -> &[SchemaTable] {
        &self.tables
    }

    /// Looks up a table by name.
    #[must_use]
    pub fn table(&self, name: &str) -> Option<&SchemaTable> {
        self.tables.iter().find(|table| table.name() == name)
    }

    /// Whether the graph declares no tables.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// Number of tables in the graph.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tables.len()
    }
}
