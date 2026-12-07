//! `generator-rest` dynamic plugin.
//!
//! # ABI choice
//!
//! The plugin exports an `abi_stable` root module: a versioned prefix vtable whose only call
//! entry is JSON in, JSON out. `generate(graph_json, options_json)` deserialises the shared
//! JSON form of the schema graph and the generation options, runs
//! [`generators::rest::RestGenerator`], and returns the serialised
//! [`generators::ArtifactSet`]. No Rust types cross the boundary except `RString`, so the ABI
//! stays stable when the schema graph grows.
//!
//! The host still separates optional fields from the required prefix via
//! `#[sabi(last_prefix_field)]`, which lets a future plugin add fields without breaking older
//! loaders.
//!
//! The crate is both `cdylib` (loaded at runtime) and `rlib` (linked directly by tests and
//! in-process hosts).

use abi_stable::library::RootModule;
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::sabi_types::VersionStrings;
use abi_stable::std_types::{RResult, RStr, RString};
use abi_stable::{StableAbi, export_root_module};

/// ABI version the host must match before calling the vtable.
pub const ABI_VERSION: u32 = 1;

/// Human-readable plugin metadata, readable without invoking generation.
///
/// Strings are `'static` so the whole metadata block is `Copy`; prefix fields are read by
/// value through the root-module ref.
#[repr(C)]
#[derive(Debug, Clone, Copy, StableAbi)]
pub struct PluginInfo {
    /// Stable plugin name.
    pub name: RStr<'static>,
    /// Crate version.
    pub version: RStr<'static>,
    /// vtable ABI version.
    pub abi_version: u32,
    /// One-line description.
    pub description: RStr<'static>,
}

/// The versioned call surface exported to the host.
#[repr(C)]
#[derive(Debug, Clone, Copy, StableAbi)]
pub struct GeneratorRestVTable {
    /// vtable ABI version; must equal [`ABI_VERSION`].
    pub abi_version: u32,
    /// Runs the generator over JSON inputs and returns a JSON artifact set.
    pub generate:
        extern "C" fn(graph_json: RString, options_json: RString) -> RResult<RString, RString>,
}

/// Root module: metadata plus the versioned vtable.
#[repr(C)]
#[derive(Debug, Clone, Copy, StableAbi)]
#[sabi(kind(Prefix(prefix_ref = GeneratorRestModRef)))]
pub struct GeneratorRestMod {
    /// Plugin metadata.
    pub info: PluginInfo,
    /// Call surface.
    #[sabi(last_prefix_field)]
    pub vtable: GeneratorRestVTable,
}

impl RootModule for GeneratorRestModRef {
    abi_stable::declare_root_module_statics! {GeneratorRestModRef}

    const BASE_NAME: &'static str = "generator_rest";
    const NAME: &'static str = "generator-rest";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}

/// Exports the root module. Required free function: `abi_stable` uses it as the dylib symbol.
#[export_root_module]
pub fn root_module() -> GeneratorRestModRef {
    GeneratorRestMod {
        info: PluginInfo {
            name: RStr::from_str("generator-rest"),
            version: RStr::from_str(env!("CARGO_PKG_VERSION")),
            abi_version: ABI_VERSION,
            description: RStr::from_str(
                "REST route table, OpenAPI 3.1 document, worker client, and models",
            ),
        },
        vtable: GeneratorRestVTable {
            abi_version: ABI_VERSION,
            generate: JsonEntry::generate,
        },
    }
    .leak_into_prefix()
}

/// JSON entry point shared by the exported vtable and direct (non-dlopen) tests.
#[derive(Debug, Clone, Copy)]
pub struct JsonEntry;

impl JsonEntry {
    /// Deserialises the graph and options, generates, and serialises the artifact set.
    ///
    /// # Errors
    ///
    /// Returns the deserialisation failure or generation error as a plain string; no panic
    /// crosses the FFI boundary.
    pub extern "C" fn generate(
        graph_json: RString,
        options_json: RString,
    ) -> RResult<RString, RString> {
        let graph: generators::SchemaGraph = match serde_json::from_str(graph_json.as_str()) {
            Ok(graph) => graph,
            Err(error) => {
                return RResult::RErr(RString::from(format!("invalid schema graph JSON: {error}")));
            }
        };
        let options: generators::GenerateOptions = match serde_json::from_str(options_json.as_str())
        {
            Ok(options) => options,
            Err(error) => {
                return RResult::RErr(RString::from(format!(
                    "invalid generation options JSON: {error}"
                )));
            }
        };
        match generators::rest::RestGenerator::new().artifacts(&graph, &options) {
            Ok(artifacts) => match serde_json::to_string(&artifacts) {
                Ok(json) => RResult::ROk(RString::from(json)),
                Err(error) => RResult::RErr(RString::from(format!(
                    "failed to serialise artifact set: {error}"
                ))),
            },
            Err(error) => RResult::RErr(RString::from(error.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use abi_stable::std_types::{RResult, RString};
    use serde_json::{Value, json};

    use crate::JsonEntry;

    /// The schema graph in its shared JSON form.
    fn graph_json() -> RString {
        let graph = json!({
            "tables": [{
                "name": "notes",
                "columns": [
                    { "name": "id", "column_type": "text", "primary_key": true },
                    { "name": "title", "column_type": "text", "nullable": true },
                    { "name": "payload_ciphertext", "column_type": "text", "encrypted": true }
                ]
            }]
        });
        RString::from(graph.to_string())
    }

    /// Generation options in JSON form.
    fn options_json() -> RString {
        let options = json!({
            "output_dir": "/tmp/opencode/generator-rest-plugin",
            "contract_hash": "feedface",
            "crate_name": "notes-api",
            "base_path": "/v1"
        });
        RString::from(options.to_string())
    }

    /// Runs the entry point and unwraps the artifact list.
    fn run() -> Vec<Value> {
        let result = JsonEntry::generate(graph_json(), options_json());
        let body = match result {
            RResult::ROk(body) => body.to_string(),
            RResult::RErr(error) => panic!("plugin entrypoint failed: {error}"),
        };
        let set: Value = serde_json::from_str(&body).expect("artifact set is JSON");
        set["artifacts"]
            .as_array()
            .expect("artifact set carries an artifacts array")
            .clone()
    }

    #[test]
    fn json_entrypoint_emits_openapi_with_encrypted_marker() {
        let artifacts = run();
        assert_eq!(artifacts.len(), 4);
        let openapi = artifacts
            .iter()
            .find(|artifact| artifact["path"] == "generated/openapi.json")
            .expect("openapi artifact is present");
        let document: Value =
            serde_json::from_str(openapi["contents"].as_str().expect("contents are a string"))
                .expect("openapi contents are JSON");
        assert_eq!(document["openapi"], "3.1.0");
        assert_eq!(
            document["components"]["schemas"]["Note"]["properties"]["payload_ciphertext"]["x-encrypted"],
            true
        );
        let parameters = document["paths"]["/v1/notes"]["get"]["parameters"]
            .as_array()
            .expect("list parameters are an array");
        assert!(
            parameters
                .iter()
                .all(|parameter| parameter["name"] != "payload_ciphertext"),
            "encrypted columns must not become query parameters"
        );
    }

    #[test]
    fn json_entrypoint_reports_invalid_graph() {
        let result = JsonEntry::generate(RString::from("not json"), options_json());
        match result {
            RResult::ROk(_) => panic!("invalid graph must fail"),
            RResult::RErr(error) => {
                assert!(error.as_str().contains("invalid schema graph JSON"));
            }
        }
    }

    #[test]
    fn abi_metadata_is_versioned() {
        let module = crate::root_module();
        assert_eq!(module.info().abi_version, crate::ABI_VERSION);
        assert_eq!(&*module.info().name, "generator-rest");
        assert_eq!(module.vtable().abi_version, crate::ABI_VERSION);
    }
}
