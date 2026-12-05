module;

#include <sodium.h>

export module core_mailbox:worker;

import std;
import interfaces;
import :envelope;

export namespace core::mailbox {

/** @brief Pulls one model queue, opens sealed messages and dispatches them. */
class ModelWorkerRunner
{
public:
    using Handler = std::function<void(std::string_view plaintext, const interfaces::mailbox::Envelope&)>;

    class KeyPair
    {
    public:
        std::array<unsigned char, crypto_box_SECRETKEYBYTES> secret{};
        std::array<unsigned char, crypto_box_PUBLICKEYBYTES> public_key{};
    };

    ModelWorkerRunner(
        interfaces::mailbox::IModelQueue& queue,
        std::map<std::string, KeyPair, std::less<>> keys,
        Handler handler
    ) :
        m_queue{queue},
        m_keys{std::move(keys)},
        m_handler{std::move(handler)}
    {
    }

    std::size_t run_once(
        std::string_view model,
        std::string_view worker_id,
        std::size_t limit = 10,
        std::int64_t lease_seconds = 30
    )
    {
        const auto keys = m_keys.find(model);
        if (keys == m_keys.end()) {
            return 0;
        }
        std::size_t handled = 0;
        for (const auto& message: m_queue.claim(model, worker_id, limit, lease_seconds)) {
            const auto plaintext = SealedEnvelope::open(
                keys->second.public_key,
                keys->second.secret,
                std::span<const std::byte>{
                    reinterpret_cast<const std::byte*>(message.envelope.ciphertext.data()),
                    message.envelope.ciphertext.size(),
                }
            );
            if (!plaintext) {
                (void)m_queue.nack(message.id, message.lease_token, "decrypt failed");
                continue;
            }
            try {
                m_handler(*plaintext, message.envelope);
                (void)m_queue.ack(message.id, message.lease_token);
                ++handled;
            } catch (const std::exception& error) {
                (void)m_queue.nack(message.id, message.lease_token, error.what());
            } catch (...) {
                (void)m_queue.nack(message.id, message.lease_token, "handler failed");
            }
        }
        return handled;
    }

private:
    interfaces::mailbox::IModelQueue& m_queue;
    std::map<std::string, KeyPair, std::less<>> m_keys;
    Handler m_handler;
};

} // namespace core::mailbox
