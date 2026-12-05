export module core_behavior:idempotency;

import std;
import core_cache;

export namespace core::behavior {

/** @brief Cache-backed idempotency record: request hash plus response body. */
class IdempotencyCache
{
public:
    IdempotencyCache(core::cache::Cache* cache, core::cache::Ttl ttl) :
        m_cache{cache},
        m_ttl{ttl}
    {
    }

    [[nodiscard]] static std::string hash(std::string_view body)
    {
        return std::format("{:016x}", std::hash<std::string_view>{}(body));
    }

    [[nodiscard]] static std::string key(std::string_view value)
    {
        return std::format("idempotency:{}", value);
    }

    [[nodiscard]] std::optional<std::string>
    lookup(std::string_view cache_key, std::string_view request_hash) const
    {
        if (m_cache == nullptr) {
            return std::nullopt;
        }
        const auto result = m_cache->get(cache_key);
        if (!result.hit) {
            return std::nullopt;
        }
        const std::string stored = result.value_or<std::string>({});
        const auto newline = stored.find('\n');
        if (newline == std::string::npos) {
            return std::nullopt;
        }
        if (stored.substr(0, newline) != request_hash) {
            return std::string{};
        }
        return stored.substr(newline + 1);
    }

    void store(
        std::string_view cache_key,
        std::string_view request_hash,
        std::string_view response_body
    ) const
    {
        if (m_cache != nullptr) {
            m_cache->put(
                cache_key,
                core::cache::to_cache_value(
                    std::string{request_hash} + "\n" + std::string{response_body}
                ),
                m_ttl
            );
        }
    }

private:
    core::cache::Cache* m_cache{nullptr};
    core::cache::Ttl m_ttl{};
};

} // namespace core::behavior
