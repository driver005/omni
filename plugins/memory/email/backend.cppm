export module memory_backends:email;

import std;
import plugin_notify_email;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::notify::email {

/** @brief Reference provider: records sent messages in memory (for tests/dev). */
class LocalEmailProvider final : public EmailProvider
{
public:
    [[nodiscard]] std::string_view name() const noexcept override
    {
        return "local";
    }

    bool send(const EmailMessage& message) override
    {
        if (!message.valid()) {
            return false;
        }
        m_sent.push_back(message);
        return true;
    }

    [[nodiscard]] std::size_t sent_count() const noexcept override
    {
        return m_sent.size();
    }

    [[nodiscard]] const std::vector<EmailMessage>& sent() const noexcept
    {
        return m_sent;
    }

private:
    std::vector<EmailMessage> m_sent{};
};

} // namespace plugin::notify::email

#ifdef CONGELADO_TEST
namespace plugin::notify::email::tests {
using namespace boost::ut;

suite<"plugin_notify_email_local_email_provider"> plugin_notify_email_local_email_provider_suite = []
{
    "records valid messages only"_test = []
    {
        LocalEmailProvider provider;
        const EmailMessage message{
            EmailAddress{"from@example.com"}, EmailAddress{"to@example.com"}, "Subject"
        };
        expect(provider.send(message));
        expect(provider.sent_count() == 1);
        expect(!provider.send(EmailMessage{}));
        expect(provider.sent_count() == 1);
    };
};

} // namespace plugin::notify::email::tests
#endif
