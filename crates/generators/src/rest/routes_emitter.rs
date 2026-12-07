use std::fmt::Write;

use errors::AppError;

use crate::generate_options::GenerateOptions;
use crate::rest::header::GeneratedHeader;
use crate::schema_graph::SchemaGraph;

/// Emits `generated/rest_routes.rs`: a backend-agnostic route table.
#[derive(Debug, Clone, Copy, Default)]
pub struct RoutesEmitter;

impl RoutesEmitter {
    /// Builds the emitter.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Renders the route table source.
    ///
    /// # Errors
    ///
    /// Returns an error if writing into the source buffer fails.
    pub fn emit(
        &self,
        graph: &SchemaGraph,
        options: &GenerateOptions,
        header: &GeneratedHeader,
    ) -> Result<String, AppError> {
        let mut source = String::new();
        writeln!(source, "{}", header.comment_line())
            .map_err(|error| AppError::Internal(error.to_string()))?;
        source.push_str(
            "\n//! Generated REST route table. Backend-agnostic data only.\n\
             //! Mount this in front of any HTTP framework; no axum/hyper types appear here.\n\n\
             /// HTTP method of a generated route.\n\
             #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n\
             pub enum GeneratedMethod {\n\
             \x20   Get,\n\
             \x20   Post,\n\
             \x20   Patch,\n\
             \x20   Delete,\n\
             }\n\n\
             /// Operation a generated route performs.\n\
             #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]\n\
             pub enum GeneratedOp {\n\
             \x20   List,\n\
             \x20   Get,\n\
             \x20   Create,\n\
             \x20   Patch,\n\
             \x20   Delete,\n\
             \x20   Claim,\n\
             \x20   Result,\n\
             }\n\n\
             /// One REST route derived from the schema.\n\
             #[derive(Debug, Clone, PartialEq, Eq)]\n\
             pub struct GeneratedRoute {\n\
             \x20   method: GeneratedMethod,\n\
             \x20   path: String,\n\
             \x20   table: String,\n\
             \x20   op: GeneratedOp,\n\
             }\n\n\
             impl GeneratedRoute {\n\
             \x20   /// Builds a route.\n\
             \x20   #[must_use]\n\
             \x20   pub fn new(\n\
             \x20       method: GeneratedMethod,\n\
             \x20       path: impl Into<String>,\n\
             \x20       table: impl Into<String>,\n\
             \x20       op: GeneratedOp,\n\
             \x20   ) -> Self {\n\
             \x20       Self { method, path: path.into(), table: table.into(), op }\n\
             \x20   }\n\n\
             \x20   /// HTTP method.\n\
             \x20   #[must_use]\n\
             \x20   pub fn method(&self) -> GeneratedMethod { self.method }\n\n\
             \x20   /// Full path, including the versioned base path.\n\
             \x20   #[must_use]\n\
             \x20   pub fn path(&self) -> &str { &self.path }\n\n\
             \x20   /// Schema table this route serves.\n\
             \x20   #[must_use]\n\
             \x20   pub fn table(&self) -> &str { &self.table }\n\n\
             \x20   /// Operation kind.\n\
             \x20   #[must_use]\n\
             \x20   pub fn op(&self) -> GeneratedOp { self.op }\n\
             }\n\n\
             /// Route table for every schema table.\n\
             #[derive(Debug, Clone, Copy, Default)]\n\
             pub struct GeneratedRoutes;\n\n\
             impl GeneratedRoutes {\n\
             \x20   /// Builds the route table.\n\
             \x20   #[must_use]\n\
             \x20   pub fn new() -> Self { Self }\n\n\
             \x20   /// Every generated route, in schema order.\n\
             \x20   #[must_use]\n\
             \x20   pub fn routes(&self) -> Vec<GeneratedRoute> {\n\
             \x20       vec![\n",
        );

        for table in graph.tables() {
            let collection = options.route_path(table.name());
            let item = format!("{collection}/{{id}}");
            let table_name = table.name();
            let mut routes = vec![
                (
                    "GeneratedMethod::Get",
                    collection.clone(),
                    "GeneratedOp::List",
                ),
                (
                    "GeneratedMethod::Post",
                    collection.clone(),
                    "GeneratedOp::Create",
                ),
                ("GeneratedMethod::Get", item.clone(), "GeneratedOp::Get"),
                ("GeneratedMethod::Patch", item.clone(), "GeneratedOp::Patch"),
                (
                    "GeneratedMethod::Delete",
                    item.clone(),
                    "GeneratedOp::Delete",
                ),
            ];
            if table.is_task_table() {
                routes.push((
                    "GeneratedMethod::Post",
                    format!("{collection}/claim"),
                    "GeneratedOp::Claim",
                ));
                routes.push((
                    "GeneratedMethod::Post",
                    format!("{item}/result"),
                    "GeneratedOp::Result",
                ));
            }
            for (method, path, op) in routes {
                writeln!(
                    source,
                    "            GeneratedRoute::new({method}, \"{path}\", \"{table_name}\", {op}),"
                )
                .map_err(|error| AppError::Internal(error.to_string()))?;
            }
        }

        source.push_str("        ]\n    }\n}\n");
        Ok(source)
    }
}
