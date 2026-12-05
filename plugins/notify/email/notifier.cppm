export module plugin_notify_email:notifier;

import std;
import interfaces;
import :address;
import :message;
import :provider;
import :template_engine;

export namespace plugin::notify::email {

/** @brief Email implementation of the shared IUserNotifier interface. */
class EmailNotifier : public interfaces::notify::IEmailNotifier
{
public:
    explicit EmailNotifier(std::unique_ptr<EmailProvider> provider = nullptr) :
        m_provider{std::move(provider)}
    {
    }

    [[nodiscard]] std::string_view channel() const noexcept override
    {
        return "email";
    }

    interfaces::notify::Receipt send(const interfaces::notify::Message& message) override
    {
        if (!m_provider) {
            return {.accepted = false, .error = "no email provider configured"};
        }
        if (message.recipients.empty()) {
            return {.accepted = false, .error = "no recipients"};
        }

        const EmailAddress from{"noreply@localhost", "System"};
        const EmailAddress to{
            message.recipients.front().address,
            message.recipients.front().name,
        };
        EmailMessage email{from, to, message.subject};
        email.set_text(message.text).set_html(message.html);

        const bool accepted = m_provider->send(email);
        return accepted
                   ? interfaces::notify::Receipt{.accepted = true}
                   : interfaces::notify::Receipt{.accepted = false, .error = "provider rejected"};
    }

    [[nodiscard]] std::size_t sent_count() const noexcept override
    {
        return m_provider ? m_provider->sent_count() : 0;
    }

    [[nodiscard]] std::string render(
        std::string_view source,
        const std::map<std::string, std::string>& values
    ) const override
    {
        return m_template.render(source, values);
    }

private:
    std::unique_ptr<EmailProvider> m_provider;
    TemplateEngine m_template{};
};

} // namespace plugin::notify::email
