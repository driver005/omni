export module core_behavior:services;

import std;
import interfaces;
import core_storage;
import core_cache;
import core_cron;

export namespace core::behavior {

/** @brief Non-owning server services available to behavior hooks and custom routes. */
class ResourceServices
{
public:
    ResourceServices() = default;

    ResourceServices(
        core::storage::Storage* storage,
        core::cache::Cache* cache,
        core::cron::Cron* cron,
        interfaces::notify::IUserNotifier* notifier,
        interfaces::ISearchProvider* search = nullptr,
        interfaces::IWorkerOrchestrator* workers = nullptr,
        interfaces::auth::IPermissionService* permissions = nullptr,
        interfaces::ILogger* logger = nullptr,
        interfaces::IOtelProvider* otel = nullptr,
        interfaces::IExternalPayloadStorage* payloads = nullptr,
        interfaces::IAppDefs* app_defs = nullptr
    ) :
        m_storage{storage},
        m_cache{cache},
        m_cron{cron},
        m_notifier{notifier},
        m_search{search},
        m_workers{workers},
        m_permissions{permissions},
        m_logger{logger},
        m_otel{otel},
        m_payloads{payloads},
        m_app_defs{app_defs}
    {
    }

    [[nodiscard]] core::storage::Storage* storage() const noexcept
    {
        return m_storage;
    }

    [[nodiscard]] core::cache::Cache* cache() const noexcept
    {
        return m_cache;
    }

    [[nodiscard]] core::cron::Cron* cron() const noexcept
    {
        return m_cron;
    }

    [[nodiscard]] interfaces::notify::IUserNotifier* notifier() const noexcept
    {
        return m_notifier;
    }

    [[nodiscard]] interfaces::ISearchProvider* search() const noexcept
    {
        return m_search;
    }

    [[nodiscard]] interfaces::IWorkerOrchestrator* workers() const noexcept
    {
        return m_workers;
    }

    [[nodiscard]] interfaces::auth::IPermissionService* permissions() const noexcept
    {
        return m_permissions;
    }

    [[nodiscard]] interfaces::ILogger* logger() const noexcept
    {
        return m_logger;
    }

    [[nodiscard]] interfaces::IOtelProvider* otel() const noexcept
    {
        return m_otel;
    }

    [[nodiscard]] interfaces::IExternalPayloadStorage* payloads() const noexcept
    {
        return m_payloads;
    }

    [[nodiscard]] interfaces::IAppDefs* app_defs() const noexcept
    {
        return m_app_defs;
    }

    [[nodiscard]] std::optional<core::storage::StorageRef>
    store(std::string_view bytes) const
    {
        if (m_storage == nullptr) {
            return std::nullopt;
        }
        const auto result = m_storage->write(bytes);
        return result.ok() ? std::optional{result.ref()} : std::nullopt;
    }

    [[nodiscard]] std::string load(std::string_view uri) const
    {
        if (m_storage == nullptr) {
            return {};
        }
        return m_storage->read(uri).data();
    }

    bool remove(std::string_view uri) const
    {
        return m_storage != nullptr && m_storage->remove(uri);
    }

    [[nodiscard]] std::optional<std::string> cache_get(std::string_view key) const
    {
        if (m_cache == nullptr) {
            return std::nullopt;
        }
        const auto result = m_cache->get(key);
        return result.hit ? std::optional{result.value_or<std::string>({})} : std::nullopt;
    }

    void cache_put(
        std::string_view key,
        std::string_view value,
        core::cache::Ttl ttl = core::cache::Ttl{}.never()
    ) const
    {
        if (m_cache != nullptr) {
            m_cache->put(key, core::cache::to_cache_value(std::string{value}), ttl);
        }
    }

    bool cache_erase(std::string_view key) const
    {
        return m_cache != nullptr && m_cache->erase(key);
    }

    [[nodiscard]] std::optional<core::cron::CronJob>
    schedule(std::string_view name, std::string_view expression) const
    {
        if (m_cron == nullptr) {
            return std::nullopt;
        }
        return m_cron->schedule(name, expression);
    }

    bool unschedule(std::string_view name) const
    {
        return m_cron != nullptr && m_cron->remove(name);
    }

    [[nodiscard]] interfaces::notify::Receipt
    notify(const interfaces::notify::Message& message) const
    {
        if (m_notifier == nullptr) {
            return interfaces::notify::Receipt{false, {}, "no notifier configured"};
        }
        return m_notifier->send(message);
    }

    /** @brief Upserts a search document; no-op when no search backend is configured. */
    void index(
        std::string_view collection,
        std::string_view id,
        std::string_view document_json
    ) const
    {
        if (m_search != nullptr) {
            m_search->index(
                collection,
                id,
                document_json,
                [](std::string_view) {}
            );
        }
    }

    /** @brief Removes a search document; no-op when no search backend is configured. */
    void remove_index(std::string_view collection, std::string_view id) const
    {
        if (m_search != nullptr) {
            m_search->remove(
                collection,
                id,
                [](std::string_view) {}
            );
        }
    }

    /** @brief Enqueues a worker task; no-op when no orchestrator is configured. */
    void enqueue(std::string_view task_type, const interfaces::Value& input) const
    {
        if (m_workers != nullptr) {
            m_workers->enqueue(
                task_type,
                input,
                [](std::optional<std::string>) {}
            );
        }
    }

private:
    core::storage::Storage* m_storage{nullptr};
    core::cache::Cache* m_cache{nullptr};
    core::cron::Cron* m_cron{nullptr};
    interfaces::notify::IUserNotifier* m_notifier{nullptr};
    interfaces::ISearchProvider* m_search{nullptr};
    interfaces::IWorkerOrchestrator* m_workers{nullptr};
    interfaces::auth::IPermissionService* m_permissions{nullptr};
    interfaces::ILogger* m_logger{nullptr};
    interfaces::IOtelProvider* m_otel{nullptr};
    interfaces::IExternalPayloadStorage* m_payloads{nullptr};
    interfaces::IAppDefs* m_app_defs{nullptr};
};

} // namespace core::behavior
