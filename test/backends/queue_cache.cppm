export module test_backends:queue_cache;

import std;
import shared;
import interfaces;

export namespace test::backends {

/** @brief In-process cache + JobQueue used by single-instance/dev runtimes. */
class InMemoryQueueCache final : public interfaces::IQueueCache
{
public:
    [[nodiscard]] std::string_view backend_name() const noexcept override
    {
        return "memory_queue";
    }

    void get(std::string_view key, shared::QueryReadFn&& result) noexcept override
    {
        std::lock_guard lock{m_mutex};
        const auto it = m_cache.find(std::string{key});
        result(it == m_cache.end() ? std::string_view{} : std::string_view{it->second});
    }

    void set(
        std::string_view key,
        std::string_view value,
        shared::QueryReadFn&& result
    ) noexcept override
    {
        {
            std::lock_guard lock{m_mutex};
            m_cache.insert_or_assign(std::string{key}, std::string{value});
        }
        result("ok");
    }

    void remove(std::string_view key, shared::QueryReadFn&& result) noexcept override
    {
        bool removed = false;
        {
            std::lock_guard lock{m_mutex};
            removed = m_cache.erase(std::string{key}) != 0;
        }
        result(removed ? "ok" : "");
    }

    void enqueue(
        std::string_view queue,
        std::string_view payload,
        shared::QueryReadFn&& result
    ) noexcept override
    {
        std::string id;
        {
            std::lock_guard lock{m_mutex};
            id = std::format("job-{}", ++m_next_id);
            m_jobs.insert_or_assign(
                id,
                Job{
                    .id = id,
                    .queue = std::string{queue},
                    .payload = std::string{payload},
                    .state = State::PENDING,
                }
            );
        }
        result(id);
    }

    void claim(
        std::string_view queue,
        std::string_view worker_id,
        std::size_t limit,
        std::int64_t lease_ms,
        interfaces::QueueClaimFn&& result
    ) noexcept override
    {
        std::vector<interfaces::QueueLease> leases;
        {
            std::lock_guard lock{m_mutex};
            const auto now = now_ms();
            for (auto& [id, job]: m_jobs) {
                if (job.queue != queue) {
                    continue;
                }
                if (job.state == State::LEASED && job.lease_until > now) {
                    continue;
                }
                job.state = State::LEASED;
                job.token = std::format("{}:{}", worker_id, ++m_next_id);
                job.lease_until = now + lease_ms;
                ++job.attempts;
                leases.push_back(
                    interfaces::QueueLease{
                        .id = id,
                        .token = job.token,
                        .payload = job.payload,
                    }
                );
                if (leases.size() >= limit) {
                    break;
                }
            }
        }
        result(std::move(leases));
    }

    void ack(
        std::string_view /*queue*/,
        std::string_view id,
        std::string_view token,
        shared::QueryReadFn&& result
    ) noexcept override
    {
        bool ok = false;
        {
            std::lock_guard lock{m_mutex};
            const auto it = m_jobs.find(std::string{id});
            if (it != m_jobs.end() && it->second.token == token) {
                m_jobs.erase(it);
                ok = true;
            }
        }
        result(ok ? "ok" : "");
    }

    void nack(
        std::string_view /*queue*/,
        std::string_view id,
        std::string_view token,
        std::string_view error,
        shared::QueryReadFn&& result
    ) noexcept override
    {
        bool ok = false;
        {
            std::lock_guard lock{m_mutex};
            const auto it = m_jobs.find(std::string{id});
            if (it != m_jobs.end() && it->second.token == token) {
                it->second.state = State::PENDING;
                it->second.token.clear();
                it->second.lease_until = 0;
                it->second.last_error = std::string{error};
                ok = true;
            }
        }
        result(ok ? "ok" : "");
    }

    void renew(
        std::string_view /*queue*/,
        std::string_view id,
        std::string_view token,
        std::int64_t lease_ms,
        shared::QueryReadFn&& result
    ) noexcept override
    {
        bool ok = false;
        {
            std::lock_guard lock{m_mutex};
            const auto it = m_jobs.find(std::string{id});
            if (it != m_jobs.end() && it->second.token == token) {
                it->second.lease_until = now_ms() + lease_ms;
                ok = true;
            }
        }
        result(ok ? "ok" : "");
    }

private:
    enum class State : std::uint8_t
    {
        PENDING,
        LEASED,
    };

    class Job
    {
        public:
        std::string id{};
        std::string queue{};
        std::string payload{};
        std::string token{};
        std::string last_error{};
        std::int64_t lease_until{0};
        std::int64_t attempts{0};
        State state{State::PENDING};
    };

    [[nodiscard]] static std::int64_t now_ms() noexcept
    {
        return std::chrono::duration_cast<std::chrono::milliseconds>(
                   std::chrono::system_clock::now().time_since_epoch()
        )
            .count();
    }

    std::mutex m_mutex{};
    std::map<std::string, std::string> m_cache{};
    std::map<std::string, Job> m_jobs{};
    std::uint64_t m_next_id{0};
};

} // namespace test::backends
