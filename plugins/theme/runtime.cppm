export module plugin_theme:runtime;

import std;
import :manifest;
import :package;
import :validator;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::theme {
class ThemeRuntime;
}

namespace plugin::theme {

/** @brief Internal state owned by the facade. */
class ThemeRuntime
{
public:
    void store(ThemePackage package)
    {
        m_package = std::move(package);
    }

    [[nodiscard]] const ThemePackage& package() const noexcept
    {
        return m_package;
    }

    [[nodiscard]] ThemeValidator& validator() noexcept
    {
        return m_validator;
    }

private:
    ThemePackage m_package{};
    ThemeValidator m_validator{};
};

} // namespace plugin::theme

#ifdef CONGELADO_TEST
namespace plugin::theme::tests {
using namespace boost::ut;

suite<"plugin_theme_runtime"> plugin_theme_runtime_suite = []
{
    "stores a theme package"_test = []
    {
        ThemeRuntime runtime;
        runtime.store(ThemePackage{ThemeManifest{"casper", "5.0.0"}});
        expect(runtime.package().manifest().name() == "casper");
    };
};

} // namespace plugin::theme::tests
#endif
