export module plugin_client_callbacks;

import std;
import shared;
import interfaces;

export namespace plugin {

class ClientCallback
{
    public:
    std::string client_id{};
    std::string url{};
    std::string secret{};
    std::int64_t expires_at{0};
};

/**
 * @brief Cache-backed per-client webhook registration.
 *
 * The cache is the shared source of truth so any server instance can deliver a
 * completed job. Values are stored as separate keys to avoid a JSON dependency:
 *   client:<id>:callback:url
 *   client:<id>:callback:secret
 *   client:<id>:callback:expires
 */
class ClientCallbackStore
{
public:
    explicit ClientCallbackStore(interfaces::ICache& cache) :
        m_cache{&cache}
    {
    }

    bool register_callback(
        std::string client_id,
        std::string url,
        std::string secret,
        std::int64_t ttl_seconds = 86'400
    )
    {
        if (client_id.empty() || url.empty()) {
            return false;
        }
        const std::string prefix = key_prefix(client_id);
        const std::string expires = std::to_string(now_seconds() + ttl_seconds);
        const bool ok_url = set(prefix + ":url", url);
        const bool ok_secret = set(prefix + ":secret", std::move(secret));
        const bool ok_expires = set(prefix + ":expires", expires);
        return ok_url && ok_secret && ok_expires;
    }

    [[nodiscard]] std::optional<ClientCallback> find(std::string_view client_id) const
    {
        const std::string prefix = key_prefix(client_id);
        const std::string URL = get(prefix + ":url");
        if (URL.empty()) {
            return std::nullopt;
        }
        const std::string EXPIRES = get(prefix + ":expires");
        const auto expires = parse_i64(EXPIRES);
        if (expires <= now_seconds()) {
            return std::nullopt;
        }
        return ClientCallback{
            .client_id = std::string{client_id},
            .url = URL,
            .secret = get(prefix + ":secret"),
            .expires_at = expires,
        };
    }

    void revoke(std::string_view client_id)
    {
        const std::string prefix = key_prefix(client_id);
        (void)remove(prefix + ":url");
        (void)remove(prefix + ":secret");
        (void)remove(prefix + ":expires");
    }

private:
    [[nodiscard]] static std::string key_prefix(std::string_view client_id)
    {
        return std::format("client:{}:callback", client_id);
    }

    [[nodiscard]] static std::int64_t now_seconds()
    {
        return std::chrono::duration_cast<std::chrono::seconds>(
                   std::chrono::system_clock::now().time_since_epoch()
        )
            .count();
    }

    [[nodiscard]] static std::int64_t parse_i64(std::string_view text)
    {
        std::int64_t value = 0;
        std::from_chars(text.data(), text.data() + text.size(), value);
        return value;
    }

    [[nodiscard]] std::string get(std::string_view key) const
    {
        std::promise<std::string> promise;
        auto future = promise.get_future();
        m_cache->get(
            key,
            [&promise](std::string_view value)
            {
                promise.set_value(std::string{value});
            }
        );
        return future.get();
    }

    [[nodiscard]] bool set(std::string_view key, std::string_view value)
    {
        std::promise<bool> promise;
        auto future = promise.get_future();
        m_cache->set(
            key,
            value,
            [&promise](std::string_view result)
            {
                promise.set_value(!result.empty());
            }
        );
        return future.get();
    }

    [[nodiscard]] bool remove(std::string_view key)
    {
        std::promise<bool> promise;
        auto future = promise.get_future();
        m_cache->remove(
            key,
            [&promise](std::string_view result)
            {
                promise.set_value(!result.empty());
            }
        );
        return future.get();
    }

    interfaces::ICache* m_cache{nullptr};
};

} // namespace plugin
