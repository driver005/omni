#include <congelado/c_plugin.h>

#include <cassert>
#include <cstdio>
#include <string_view>

import std;
import plugin_loader;

// End-to-end proof that a plugin .so can be dlopen()ed by a host that exports
// no plugin C++ symbols. The .so is passed as argv[1] by Bazel; the fallback is
// the runfiles-relative path of //plugins/mailbox:plugin_mailbox_server.
int main(int argc, char** argv)
{
    const std::string path = argc > 1 ? argv[1] : "plugins/mailbox/libplugin_mailbox_server.so";

    plugin::PluginLoader loader{path};
    assert(loader.loaded());
    const CongeladoPluginVTable* vtable = loader.vtable();
    assert(vtable != nullptr);
    assert(vtable->abi_version == CONGELADO_PLUGIN_ABI_VERSION);
    assert(vtable->struct_size >= sizeof(CongeladoPluginVTable));

    const CongeladoStr name = vtable->name();
    assert(std::string_view{name.data, name.size} == "mailbox_server");
    const CongeladoStr version = vtable->version();
    assert(!std::string_view{version.data, version.size}.empty());

    void* instance = vtable->create(nullptr, nullptr);
    assert(instance != nullptr);
    assert(vtable->on_ready(instance) == 0);
    vtable->on_shutdown(instance);
    vtable->destroy(instance);

    assert(!plugin::PluginLoader{"does/not/exist.so"}.loaded());

    std::puts("plugin loader dlopen test passed");
    return 0;
}
