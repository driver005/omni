use crate::schema_graph::SchemaGraph;
use crate::schema_table::SchemaTable;

/// Read-only view of a schema graph, so generators depend on the shape and not the concrete
/// upstream graph type.
pub trait SchemaGraphView {
    /// Tables exposed by the graph, in declaration order.
    fn tables(&self) -> &[SchemaTable];

    /// Looks up a table by name.
    fn table(&self, name: &str) -> Option<&SchemaTable>;
}

impl SchemaGraphView for crate::schema_graph::SchemaGraph {
    fn tables(&self) -> &[SchemaTable] {
        SchemaGraph::tables(self)
    }

    fn table(&self, name: &str) -> Option<&SchemaTable> {
        SchemaGraph::table(self, name)
    }
}
