module;

#include <openssl/hmac.h>

export module plugin_adapters:webhook_outbox;

import std;
import core_outbox;
import :http;

export namespace plugin::adapters {

/** @brief Outbox adapter that POSTs signed JSON to registered webhook URLs. */
class WebhookOutboxAdapter final : public core::outbox::Adapter
{
public:
    WebhookOutboxAdapter(HttpTransport& transport, std::string secret) :
        m_transport{transport},
        m_secret{std::move(secret)}
    {
    }

    void bind(std::string event_type, std::string url)
    {
        m_routes.insert_or_assign(std::move(event_type), std::move(url));
    }

    void dispatch(const core::outbox::Event& event) override
    {
        const auto route = m_routes.find(event.type);
        if (route == m_routes.end()) {
            return;
        }

        HttpRequest request;
        request.method = "POST";
        request.url = route->second;
        request.headers = {
            {"Content-Type", "application/json"},
            {"X-Outbox-Event", event.type},
            {"X-Outbox-Signature", "sha256=" + signature(event.payload)},
        };
        request.body = event.payload;

        const HttpResponse response = m_transport.send(request);
        if (!response.ok()) {
            throw std::runtime_error(
                std::format(
                    "webhook {} returned status {}: {}",
                    request.url,
                    response.status,
                    response.error
                )
            );
        }
    }

private:
    [[nodiscard]] std::string signature(std::string_view payload) const
    {
        unsigned char digest[EVP_MAX_MD_SIZE];
        unsigned int length = 0;
        (void)HMAC(
            EVP_sha256(),
            reinterpret_cast<const unsigned char*>(m_secret.data()),
            static_cast<int>(m_secret.size()),
            reinterpret_cast<const unsigned char*>(payload.data()),
            payload.size(),
            digest,
            &length
        );
        std::string hex;
        hex.reserve(length * 2);
        for (unsigned int i = 0; i < length; ++i) {
            hex += std::format("{:02x}", digest[i]);
        }
        return hex;
    }

    HttpTransport& m_transport;
    std::string m_secret;
    std::map<std::string, std::string> m_routes{};
};

} // namespace plugin::adapters
