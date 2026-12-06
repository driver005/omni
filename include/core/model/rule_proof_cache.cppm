export module core_model:rule_proof_cache;

import std;

export namespace core::model {

/** @brief Bounded LRU cache for proved rule implications. */
class RuleProofCache
{
public:
    explicit RuleProofCache(std::size_t capacity = 256, std::chrono::seconds ttl = std::chrono::seconds{60}) :
        m_capacity{capacity},
        m_ttl{ttl}
    {
    }

    [[nodiscard]] bool contains(const std::string& key)
    {
        const auto now = std::chrono::steady_clock::now();
        const auto it = m_entries.find(key);
        if (it == m_entries.end()) {
            return false;
        }
        if (it->second.expires <= now) {
            m_order.erase(it->second.position);
            m_entries.erase(it);
            return false;
        }
        m_order.splice(m_order.begin(), m_order, it->second.position);
        return true;
    }

    void put(const std::string& key)
    {
        const auto now = std::chrono::steady_clock::now();
        const auto existing = m_entries.find(key);
        if (existing != m_entries.end()) {
            m_order.erase(existing->second.position);
            m_entries.erase(existing);
        }
        m_order.push_front(key);
        m_entries.emplace(
            key,
            Entry{
                .position = m_order.begin(),
                .expires = now + m_ttl,
            }
        );
        while (m_entries.size() > m_capacity && !m_order.empty()) {
            const std::string oldest = m_order.back();
            m_order.pop_back();
            m_entries.erase(oldest);
        }
    }

    [[nodiscard]] std::size_t size() const noexcept
    {
        return m_entries.size();
    }

private:
    class Entry
    {
        public:
        std::list<std::string>::iterator position;
        std::chrono::steady_clock::time_point expires;
    };

    std::size_t m_capacity{256};
    std::chrono::seconds m_ttl{60};
    std::list<std::string> m_order{};
    std::unordered_map<std::string, Entry> m_entries{};
};

} // namespace core::model
