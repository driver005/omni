use std::path::PathBuf;
use std::sync::Arc;

use errors::AppError;
use generators::rest::RestGenerator;
use generators::{GenerateOptions, GeneratorPipeline, SchemaAdapter};
use schema::SchemaIntrospector;

/// Reads the SQL migrations, derives the schema graph, and regenerates REST artifacts.
#[derive(Debug, Clone)]
pub struct GenerateCommand {
    schema_dir: PathBuf,
    output_dir: PathBuf,
}

impl Default for GenerateCommand {
    fn default() -> Self {
        Self {
            schema_dir: PathBuf::from("crates/migrations/sql"),
            output_dir: PathBuf::from("crates/api/src"),
        }
    }
}

impl GenerateCommand {
    /// Parses `--schema-dir` and `--out` from the remaining arguments.
    #[must_use]
    pub fn parse(arguments: &[String]) -> Self {
        let mut command = Self::default();
        let mut index = 0;
        while index < arguments.len() {
            match arguments[index].as_str() {
                "--schema-dir" if index + 1 < arguments.len() => {
                    command.schema_dir = PathBuf::from(&arguments[index + 1]);
                    index += 2;
                }
                "--out" if index + 1 < arguments.len() => {
                    command.output_dir = PathBuf::from(&arguments[index + 1]);
                    index += 2;
                }
                _ => index += 1,
            }
        }
        command
    }

    /// Runs the generator and returns the process exit code.
    #[must_use]
    pub fn run(&self) -> i32 {
        let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            eprintln!("failed to start the async runtime");
            return 1;
        };
        match runtime.block_on(self.generate()) {
            Ok(written) => {
                for path in written {
                    println!("generated {path}");
                }
                0
            }
            Err(error) => {
                eprintln!("generate failed: {error}");
                1
            }
        }
    }

    async fn generate(&self) -> Result<Vec<String>, AppError> {
        let graph = schema::MigrationIntrospector::new(&self.schema_dir)
            .introspect()
            .await?;
        let hash = graph.contract_hash();
        let view = SchemaAdapter.adapt(&graph);
        let options = GenerateOptions::builder()
            .output_dir(&self.output_dir)
            .contract_hash(hash)
            .crate_name("api")
            .base_path("/v1")
            .build()?;
        let pipeline = GeneratorPipeline::builder(options)
            .with_generator(Arc::new(RestGenerator::new()))?
            .build();
        let outcome = pipeline.run(&view).await?;
        Ok(outcome
            .written()
            .iter()
            .map(|path| path.display().to_string())
            .collect())
    }
}
