export module plugin_settings:runtime;

import std;
import :map;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::settings {
class SettingsRuntime;
}

namespace plugin::settings {

/** @brief Internal state owned by the facade. */
class SettingsRuntime
{
public:
    SettingsMap& map() noexcept
    {
        return m_map;
    }

    [[nodiscard]] const SettingsMap& map() const noexcept
    {
        return m_map;
    }

private:
    SettingsMap m_map{};
};

} // namespace plugin::settings

#ifdef CONGELADO_TEST
namespace plugin::settings::tests {
using namespace boost::ut;

suite<"plugin_settings_runtime"> plugin_settings_runtime_suite = []
{
    "owns an empty settings map"_test = []
    {
        SettingsRuntime runtime;
        expect(runtime.map().size() == 0);
    };
};

} // namespace plugin::settings::tests
#endif
