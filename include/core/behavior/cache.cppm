export module core_behavior:cache;

import std;
import core_cache;
import core_database;
import :serializer;

export namespace core::behavior {

/** @brief Read-through cache for one reflected behavior model. */
template<class T>
class BehaviorCache
{
public:
    BehaviorCache(core::cache::Cache* cache, core::cache::Ttl ttl) :
        m_cache{cache},
        m_ttl{ttl}
    {
    }

    [[nodiscard]] static std::string key(std::string_view table, std::string_view pk)
    {
        return std::format("behavior:{}:{}", table, pk);
    }

    [[nodiscard]] std::optional<T> get(std::string_view cache_key) const
    {
        if (m_cache == nullptr) {
            return std::nullopt;
        }
        const auto result = m_cache->get(cache_key);
        if (!result.hit) {
            return std::nullopt;
        }
        auto parsed = RestSerializer<T>{}.from_json(result.value_or<std::string>({}));
        return parsed ? std::optional<T>{std::move(*parsed)} : std::nullopt;
    }

    void put(std::string_view cache_key, const T& row) const
    {
        if (m_cache != nullptr) {
            m_cache->put(
                cache_key,
                core::cache::to_cache_value(RestSerializer<T>{}.to_json(row)),
                m_ttl
            );
        }
    }

    void erase(std::string_view cache_key) const
    {
        if (m_cache != nullptr) {
            (void)m_cache->erase(cache_key);
        }
    }

private:
    core::cache::Cache* m_cache{nullptr};
    core::cache::Ttl m_ttl{};
};

} // namespace core::behavior
