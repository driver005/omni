export module interfaces:mailbox;

import std;

export namespace interfaces::mailbox {

/** @brief Opaque sealed message as stored by the server. */
class Envelope
{
    public:
    std::string message_id{};
    std::string model{};
    std::string recipient_key_id{};
    std::string ciphertext{};
    std::string created_at{};
};

/** @brief One claimed message plus its lease token. */
class LeasedMessage
{
    public:
    std::int64_t id{0};
    Envelope envelope{};
    std::string lease_token{};
};

/** @brief One queue per model, unordered, at-least-once. */
class IModelQueue
{
public:
    virtual ~IModelQueue() = default;
    virtual void append(Envelope envelope) = 0;
    [[nodiscard]] virtual std::vector<LeasedMessage>
    claim(std::string_view model, std::string_view worker_id, std::size_t limit, std::int64_t lease_seconds) = 0;
    virtual bool ack(std::int64_t id, std::string_view lease_token) = 0;
    virtual bool nack(std::int64_t id, std::string_view lease_token, std::string_view error) = 0;
    virtual bool renew(std::int64_t id, std::string_view lease_token, std::int64_t lease_seconds) = 0;
};

/** @brief Opaque worker responses waiting for a client. */
class ResponseEnvelope
{
    public:
    std::string response_id{};
    std::string model{};
    std::string client_key_id{};
    std::string ciphertext{};
    std::string created_at{};
};

class IResponseInbox
{
public:
    virtual ~IResponseInbox() = default;
    virtual void append(ResponseEnvelope envelope) = 0;
    [[nodiscard]] virtual std::vector<ResponseEnvelope>
    take(std::string_view client_key_id, std::size_t limit) = 0;
    virtual bool ack(std::string_view response_id) = 0;
};

/** @brief One-time anonymous credential verification. */
class IAnonymousTokenVerifier
{
public:
    virtual ~IAnonymousTokenVerifier() = default;
    [[nodiscard]] virtual bool verify(
        std::string_view token,
        std::string_view signature,
        std::string_view model
    ) = 0;
};

} // namespace interfaces::mailbox
