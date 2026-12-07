use async_trait::async_trait;
use errors::AppError;

use crate::schema_graph::SchemaGraph;

/// Reads a live database's schema into a [`SchemaGraph`].
///
/// Implementations live in the database crate; the generators only ever see the trait.
#[async_trait]
pub trait SchemaIntrospector: Send + Sync {
    /// Captures the current schema, or fails when the database cannot be read.
    async fn introspect(&self) -> Result<SchemaGraph, AppError>;
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use errors::AppError;

    use super::SchemaIntrospector;
    use crate::column::Column;
    use crate::schema_graph::SchemaGraph;
    use crate::table::Table;

    struct Fixture;

    #[async_trait]
    impl SchemaIntrospector for Fixture {
        async fn introspect(&self) -> Result<SchemaGraph, AppError> {
            Ok(SchemaGraph::new().table(Table::new("clients").column(Column::text("name"))))
        }
    }

    #[tokio::test]
    async fn trait_can_be_used_as_a_port() {
        let graph = Fixture.introspect().await.expect("introspection");
        assert_eq!(graph.tables().len(), 1);
        assert_eq!(graph.tables()[0].name(), "clients");
    }
}
