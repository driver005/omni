use errors::AppError;
use quote::quote;

use crate::generate_options::GenerateOptions;
use crate::rest::header::GeneratedHeader;
use crate::rest::rust_source::RustSource;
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
    /// Returns an error if the generated tokens cannot be parsed back into Rust.
    pub fn emit(
        &self,
        graph: &SchemaGraph,
        options: &GenerateOptions,
        header: &GeneratedHeader,
    ) -> Result<String, AppError> {
        let mut entries = Vec::new();
        for table in graph.tables() {
            let collection = options.route_path(table.name());
            let item = format!("{collection}/{{id}}");
            let table_name = table.name();
            let mut routes = vec![
                ("Get", collection.clone(), "List"),
                ("Post", collection.clone(), "Create"),
                ("Get", item.clone(), "Get"),
                ("Patch", item.clone(), "Patch"),
                ("Delete", item.clone(), "Delete"),
            ];
            if table.is_task_table() {
                routes.push(("Post", format!("{collection}/claim"), "Claim"));
                routes.push(("Post", format!("{item}/result"), "Result"));
            }
            for (method, path, op) in routes {
                let method = RustSource::new().ident(method)?;
                let op = RustSource::new().ident(op)?;
                entries.push(quote! {
                    GeneratedRoute::new(GeneratedMethod::#method, #path, #table_name, GeneratedOp::#op)
                });
            }
        }

        RustSource::new().artifact(
            header,
            true,
            quote! {
                //! Generated REST route table. Backend-agnostic data only.
                //! Mount this in front of any HTTP framework; no axum/hyper types appear here.

                /// HTTP method of a generated route.
                #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
                pub enum GeneratedMethod {
                    Get,
                    Post,
                    Patch,
                    Delete,
                }

                /// Operation a generated route performs.
                #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
                pub enum GeneratedOp {
                    List,
                    Get,
                    Create,
                    Patch,
                    Delete,
                    Claim,
                    Result,
                }

                /// One REST route derived from the schema.
                #[derive(Debug, Clone, PartialEq, Eq)]
                pub struct GeneratedRoute {
                    method: GeneratedMethod,
                    path: String,
                    table: String,
                    op: GeneratedOp,
                }

                impl GeneratedRoute {
                    /// Builds a route.
                    #[must_use]
                    pub fn new(
                        method: GeneratedMethod,
                        path: impl Into<String>,
                        table: impl Into<String>,
                        op: GeneratedOp,
                    ) -> Self {
                        Self { method, path: path.into(), table: table.into(), op }
                    }

                    /// HTTP method.
                    #[must_use]
                    pub fn method(&self) -> GeneratedMethod { self.method }

                    /// Full path, including the versioned base path.
                    #[must_use]
                    pub fn path(&self) -> &str { &self.path }

                    /// Schema table this route serves.
                    #[must_use]
                    pub fn table(&self) -> &str { &self.table }

                    /// Operation kind.
                    #[must_use]
                    pub fn op(&self) -> GeneratedOp { self.op }
                }

                /// Route table for every schema table.
                #[derive(Debug, Clone, Copy, Default)]
                pub struct GeneratedRoutes;

                impl GeneratedRoutes {
                    /// Builds the route table.
                    #[must_use]
                    pub fn new() -> Self { Self }

                    /// Every generated route, in schema order.
                    #[must_use]
                    pub fn routes(&self) -> Vec<GeneratedRoute> {
                        vec![#(#entries,)*]
                    }
                }
            },
        )
    }
}
