module;

#define CONGELADO_GUEST
#include <congelado/c_plugin.h>

export module openapi_generator_plugin;

import plugin_cpp;
import interfaces;
import std;
import core_router;
import utils_openapi;
import core_events;
import core_logger;

import :document;
import :schema_model;
import :dto_writer;
import :route_writer;
import :generator;
export import :doc_generator;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

// Runtime-loadable replacement for the two build-time-only codegen tools this used to be:
// utils::openapi::Generator (server-side OpenAPI document assembly/serialization/live-serve,
// moved in from include/utils/openapi/generator.cppm as :doc_generator) and
// congelado::client::Generator (the typed client SDK pipeline, moved in from
// sdk/client/{document,schema_model,dto_writer,route_writer,generator}.cppm) — both now sit
// behind interfaces::IOpenApiGenerator, discovered via the plugin ABI like json_plugin/http2/
// toml_plugin, instead of being directly `import`ed by build.cc/app.cppm/worker_main.cc.
class OpenApiGeneratorPlugin : public plugin::CppPlugin, public interfaces::IOpenApiGenerator
{
public:
    static std::string_view plugin_name() { return "openapi_generator"; }
    static std::string_view plugin_version() { return "0.1.0"; }
    static std::uint32_t plugin_capabilities() { return 128; }
    std::string_view name() const override { return plugin_name(); }
    std::string_view version() const override { return plugin_version(); }

    /**
     * @brief Self-registers the live `/openapi` route onto the host's router — this plugin owns
     * that one route entirely now; the host just dlopens it and lets on_load wire it up, same as
     * every other route-registering plugin (see `engine.cc`'s own on_load for the identical
     * pattern). Previously the host manually called `serve_document()` and `add_route()`d the
     * result itself; that's now internal to this plugin.
     * @note No router context, no motion — logs and bails instead of dereferencing a null
     * pointer, same defensive shape `engine.cc`'s on_load uses.
     * @param host the host callback table; used here to fetch the router context.
     * @param cfg optional per-process `title`/`version` override (a `[plugins.openapi_generator]`
     * table in that process's own config file) — defaults to `"Congelado API"`/`"1.0.0"` if unset.
     */
    void configure(const CongeladoConfig* cfg) override
    {
        if (cfg == nullptr) {
            return;
        }
        for (std::size_t i = 0; i + 1 < cfg->count; i += 2) {
            const std::string key{cfg->entries[i].data, cfg->entries[i].size};
            const std::string value{cfg->entries[i + 1].data, cfg->entries[i + 1].size};
            if (key == "title") {
                m_title = value;
            } else if (key == "version") {
                m_version = value;
            }
        }
    }

    std::int32_t on_ready() override
    {
        auto* router = static_cast<core::router::RouterContext<>*>(
            service(CONGELADO_SERVICE_ROUTER_CONTEXT)
        );
        if (router == nullptr) {
            core::logger::error("openapi_generator", "no router context");
            return -1;
        }
        router->add_route(serve_document(m_title, m_version));
        core::logger::important(
            "openapi_generator",
            "serving live '{}' v{} document at /openapi",
            m_title,
            m_version
        );
        return 0;
    }

    /**
     * @brief Capability hook the host calls to get at this plugin's `IOpenApiGenerator` surface.
     * @return this instance, upcast to `interfaces::IOpenApiGenerator*`.
     */
    std::int32_t call(
        std::uint32_t operation,
        const CongeladoValue*,
        std::size_t,
        CongeladoValue* out
    ) override
    {
        if (operation != 0 || out == nullptr) {
            return -1;
        }
        out->tag = CONGELADO_VALUE_HANDLE;
        out->ptr = static_cast<interfaces::IOpenApiGenerator*>(this);
        return 0;
    }

    /// @brief Generator backend name reported through the capability interface. @return
    /// `"openapi_generator"`.
    [[nodiscard]] std::string_view generator_name() const noexcept override
    {
        return "openapi_generator";
    }

    /**
     * @brief Builds the OpenAPI document fresh from the process-wide route/schema registries and
     * writes it out as JSON — thin wrapper around the moved-in `utils::openapi::Generator`.
     * @param title the document's `info.title`.
     * @param version the document's `info.version`.
     * @param output_path the filesystem path to write the serialized document to.
     * @return nothing on success, or an error string if serialization/write failed.
     */
    [[nodiscard]] std::expected<void, std::string> write_document(
        std::string_view title,
        std::string_view version,
        const std::filesystem::path& output_path
    ) const override
    {
        core::logger::debug(
            "openapi_generator",
            "writing '{}' v{} to {}",
            title,
            version,
            output_path.string()
        );
        auto generator =
            utils::openapi::Generator{}.title(title).version(version).output_path(output_path);
        auto result = generator.write(generator.generate());
        if (!result) {
            core::logger::warning("openapi_generator", "write_document failed: {}", result.error());
            core::events::publish(
                "openapi_generator.write_document_failed",
                {{"error", result.error()}}
            );
        }
        return result;
    }

    /**
     * @brief Builds a live GET route serving the freshly-regenerated OpenAPI document on every
     * hit — thin wrapper around `utils::openapi::Generator::serve()`.
     * @param title the document's `info.title`.
     * @param version the document's `info.version`.
     * @return a route wired up to serve the live-generated OpenAPI JSON.
     */
    [[nodiscard]] core::router::Route<>
    serve_document(std::string_view title, std::string_view version) const override
    {
        // Logged once here, at route-build time — not inside the route's own handler, which
        // regenerates the document on every hit; a per-request debug line there would just spam
        // the log on every /openapi fetch for no diagnostic gain.
        core::logger::debug("openapi_generator", "serving live '{}' v{} document", title, version);
        return utils::openapi::Generator{}.title(title).version(version).serve();
    }

    /**
     * @brief Loads an OpenAPI document and generates a typed client SDK — thin wrapper around
     * the moved-in `congelado::client::Generator`.
     * @param openapi_path path to the OpenAPI document to load.
     * @param output_dir directory the generated `dto.cppm`/`routes.cppm` files get written into.
     * @param namespace_name base namespace the generated routes nest under.
     * @param shared_models name of an existing DTO module to import instead of generating a
     * fresh one, or empty to generate `"{namespace_name}_dto"` as usual.
     * @return nothing on success, or an error string describing whatever step failed.
     */
    [[nodiscard]] std::expected<void, std::string> generate_client_sdk(
        const std::filesystem::path& openapi_path,
        const std::filesystem::path& output_dir,
        std::string_view namespace_name,
        std::optional<std::string_view> shared_models
    ) const override
    {
        core::logger::debug(
            "openapi_generator",
            "generating client SDK '{}' from {} into {}",
            namespace_name,
            openapi_path.string(),
            output_dir.string()
        );
        auto generator = congelado::client::Generator{}.namespace_name(namespace_name);
        if (shared_models) {
            generator = std::move(generator).shared_models(*shared_models);
        }
        auto result = std::move(generator).generate(openapi_path, output_dir);
        if (!result) {
            core::logger::warning(
                "openapi_generator",
                "generate_client_sdk failed: {}",
                result.error()
            );
            core::events::publish(
                "openapi_generator.generate_client_sdk_failed",
                {{"error", result.error()}}
            );
        }
        return result;
    }
private:
    [[nodiscard]] void* service(std::uint32_t id) const
    {
        const auto* host_table = this->host();
        if (host_table == nullptr) {
            return nullptr;
        }
        CongeladoValue out{};
        if (host_table->service_call(host_table->ctx, id, 0, nullptr, 0, &out) != 0 ||
            out.tag != CONGELADO_VALUE_HANDLE) {
            return nullptr;
        }
        return out.ptr;
    }

    std::string m_title{"Congelado API"};
    std::string m_version{"1.0.0"};
};

CONGELADO_CPP_PLUGIN(OpenApiGeneratorPlugin)
