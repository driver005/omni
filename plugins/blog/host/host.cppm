export module blog_host:host;

import std;
import plugin_loader;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace blog::host {

/** @brief Ghost host service: owns the loaded plugins. */
class HostService
{
public:
    HostService() = default;

    [[nodiscard]] bool load(const std::string& path)
    {
        auto loader = std::make_unique<plugin::PluginLoader>(path);
        if (!loader->loaded()) {
            return false;
        }
        m_plugins.push_back(std::move(loader));
        return true;
    }

    [[nodiscard]] std::size_t plugin_count() const noexcept
    {
        return m_plugins.size();
    }

private:
    std::vector<std::unique_ptr<plugin::PluginLoader>> m_plugins{};
};

} // namespace blog::host
#ifdef CONGELADO_TEST
namespace blog::host::tests {
using namespace boost::ut;
suite<"blog_host_host"> blog_host_host_suite = []
{
    "loads plugins through the C vtable loader"_test = []
    {
        HostService host;
        expect(!host.load("/nonexistent/p.so"));
        expect(host.plugin_count() == 0);
    };
};
} // namespace blog::host::tests
#endif
