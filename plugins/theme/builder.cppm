export module plugin_theme:builder;

import std;
import :theme;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::theme {

/** @brief Fluent entry point — sole public way to construct a Theme handle. */
class ThemeBuilder
{
public:
    ThemeBuilder& option(std::string key, std::string value)
    {
        m_options.insert_or_assign(std::move(key), std::move(value));
        return *this;
    }

    [[nodiscard]] Theme build() const
    {
        return Theme{};
    }

private:
    std::map<std::string, std::string> m_options{};
};

} // namespace plugin::theme

#ifdef CONGELADO_TEST
namespace plugin::theme::tests {
using namespace boost::ut;

suite<"plugin_theme_theme_builder"> plugin_theme_theme_builder_suite = []
{
    "builds a Theme handle"_test = []
    {
        const Theme theme = ThemeBuilder{}.option("dir", "content/themes").build();
        expect(!theme.has_active());
    };
};

} // namespace plugin::theme::tests
#endif
