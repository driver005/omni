export module core_mailbox:api;

import std;
import interfaces;
import :queue;
import :responses;
import :tokens;
import :keys;
import :push;
import :token_signer;
import :webhooks;

export namespace core::mailbox {

/** @brief Server-side mailbox operations. Transport-agnostic; HTTP routes call these. */
class MailboxApi
{
public:
    MailboxApi(
        interfaces::mailbox::IModelQueue& queue,
        interfaces::mailbox::IResponseInbox& responses,
        TokenStore& tokens,
        BlindRsaIssuer& issuer,
        KeyDirectory& keys,
        PushRegistry& pushes,
        WebhookRegistry* webhooks = nullptr,
        WebhookRegistry::Sender webhook_sender = {}
    ) :
        m_queue{queue},
        m_responses{responses},
        m_tokens{tokens},
        m_issuer{issuer},
        m_keys{keys},
        m_pushes{pushes},
        m_webhooks{webhooks},
        m_webhook_sender{std::move(webhook_sender)}
    {
    }

    bool enqueue(
        interfaces::mailbox::Envelope envelope,
        std::string_view token,
        std::string_view signature
    )
    {
        if (!m_issuer.verify(token, signature)) {
            return false;
        }
        if (!m_tokens.consume(token_hash(token), envelope.model)) {
            return false;
        }
        m_queue.append(std::move(envelope));
        return true;
    }

    [[nodiscard]] std::vector<interfaces::mailbox::LeasedMessage> pull(
        std::string_view model,
        std::string_view worker_id,
        std::size_t limit,
        std::int64_t lease_seconds
    )
    {
        return m_queue.claim(model, worker_id, limit, lease_seconds);
    }

    bool ack(std::int64_t id, std::string_view lease_token)
    {
        return m_queue.ack(id, lease_token);
    }

    bool nack(std::int64_t id, std::string_view lease_token, std::string_view error)
    {
        return m_queue.nack(id, lease_token, error);
    }

    bool renew(std::int64_t id, std::string_view lease_token, std::int64_t lease_seconds)
    {
        return m_queue.renew(id, lease_token, lease_seconds);
    }

    void response(interfaces::mailbox::ResponseEnvelope envelope)
    {
        m_responses.append(envelope);
        const bool pushed = m_pushes.push(envelope.client_key_id, envelope.ciphertext);
        if (!pushed && m_webhooks != nullptr && m_webhook_sender) {
            (void)m_webhooks->deliver(envelope.client_key_id, envelope.ciphertext, m_webhook_sender);
        }
    }

    [[nodiscard]] std::vector<interfaces::mailbox::ResponseEnvelope>
    responses(std::string_view client_key_id, std::size_t limit)
    {
        return m_responses.take(client_key_id, limit);
    }

    bool ack_response(std::string_view response_id)
    {
        return m_responses.ack(response_id);
    }

    void register_webhook(std::string client_key_id, std::string url, std::string secret)
    {
        if (m_webhooks != nullptr) {
            m_webhooks->register_webhook(
                std::move(client_key_id),
                std::move(url),
                std::move(secret)
            );
        }
    }

    void revoke_webhook(std::string_view client_key_id)
    {
        if (m_webhooks != nullptr) {
            m_webhooks->revoke(client_key_id);
        }
    }

    void register_client(std::string client_id, PushRegistry::PushFn push)
    {
        m_pushes.register_client(std::move(client_id), std::move(push));
    }

    void unregister_client(std::string_view client_id)
    {
        m_pushes.unregister_client(client_id);
    }

    [[nodiscard]] std::optional<KeyDirectory::SignedKey>
    worker_key(std::string_view model, std::string_view key_id) const
    {
        return m_keys.worker_key(model, key_id);
    }

    [[nodiscard]] std::optional<KeyDirectory::SignedKey>
    client_key(std::string_view client_key_id) const
    {
        return m_keys.client_key(client_key_id);
    }

private:
    [[nodiscard]] static std::string token_hash(std::string_view token)
    {
        return std::format("{:016x}", std::hash<std::string_view>{}(token));
    }

    interfaces::mailbox::IModelQueue& m_queue;
    interfaces::mailbox::IResponseInbox& m_responses;
    TokenStore& m_tokens;
    BlindRsaIssuer& m_issuer;
    KeyDirectory& m_keys;
    PushRegistry& m_pushes;
    WebhookRegistry* m_webhooks{nullptr};
    WebhookRegistry::Sender m_webhook_sender{};
};

} // namespace core::mailbox
