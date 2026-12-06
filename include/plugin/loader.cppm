module;

#include <dlfcn.h>
#include <congelado/c_plugin.h>

export module plugin_loader;

import std;

export namespace plugin {

/** @brief Loads a plugin .so through the single C vtable entrypoint. */
class PluginLoader
{
public:
    explicit PluginLoader(std::string path) :
        m_path{std::move(path)}
    {
        m_handle = dlopen(m_path.c_str(), RTLD_NOW | RTLD_LOCAL);
        if (m_handle == nullptr) {
            return;
        }
        using Entry = const CongeladoPluginVTable* (*)(uint32_t);
        auto* symbol = dlsym(m_handle, "congelado_plugin_entry");
        if (symbol == nullptr) {
            return;
        }
        auto entry = reinterpret_cast<Entry>(symbol);
        const CongeladoPluginVTable* vtable = entry(CONGELADO_PLUGIN_ABI_VERSION);
        if (vtable == nullptr || vtable->abi_version != CONGELADO_PLUGIN_ABI_VERSION ||
            vtable->struct_size < sizeof(CongeladoPluginVTable)) {
            return;
        }
        m_vtable = vtable;
    }

    PluginLoader(const PluginLoader&) = delete;
    PluginLoader& operator=(const PluginLoader&) = delete;

    ~PluginLoader()
    {
        if (m_handle != nullptr) {
            dlclose(m_handle);
        }
    }

    [[nodiscard]] const CongeladoPluginVTable* vtable() const noexcept
    {
        return m_vtable;
    }

    [[nodiscard]] bool loaded() const noexcept
    {
        return m_vtable != nullptr;
    }

    [[nodiscard]] const std::string& path() const noexcept
    {
        return m_path;
    }

private:
    std::string m_path;
    void* m_handle{nullptr};
    const CongeladoPluginVTable* m_vtable{nullptr};
};

} // namespace plugin
