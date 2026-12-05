export module plugin_notify_email:runtime;

import std;
import :provider;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::notify::email {
class EmailRuntime;
}

namespace plugin::notify::email {

/** @brief Internal state owned by the facade. */
class EmailRuntime
{
public:
    explicit EmailRuntime(std::unique_ptr<EmailProvider> provider) :
        m_provider{std::move(provider)}
    {
    }

    EmailProvider& provider() noexcept
    {
        return *m_provider;
    }

    [[nodiscard]] const EmailProvider& provider() const noexcept
    {
        return *m_provider;
    }

private:
    std::unique_ptr<EmailProvider> m_provider{};
};

} // namespace plugin::notify::email

#ifdef CONGELADO_TEST
namespace plugin::notify::email::tests {
using namespace boost::ut;

suite<"plugin_notify_email_runtime"> plugin_notify_email_runtime_suite = []
{
    "owns a local provider"_test = []
    {
        EmailRuntime runtime;
        expect(runtime.provider().name() == "local");
    };
};

} // namespace plugin::notify::email::tests
#endif
