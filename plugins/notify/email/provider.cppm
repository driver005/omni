export module plugin_notify_email:provider;

import std;
import :message;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::notify::email {

/** @brief Internal provider contract; concrete SMTP transport is a plugin. */
class EmailProvider
{
public:
    virtual ~EmailProvider() = default;

    [[nodiscard]] virtual std::string_view name() const noexcept = 0;
    virtual bool send(const EmailMessage& message) = 0;
    [[nodiscard]] virtual std::size_t sent_count() const noexcept = 0;
};

} // namespace plugin::notify::email

#ifdef CONGELADO_TEST
namespace plugin::notify::email::tests {
using namespace boost::ut;

suite<"plugin_notify_email_email_provider"> plugin_notify_email_email_provider_suite = []
{
    "provider contract is abstract"_test = []
    {
        expect(std::is_abstract_v<EmailProvider>);
    };
};

} // namespace plugin::notify::email::tests
#endif
