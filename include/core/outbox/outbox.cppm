export module core_outbox;

import std;
import core_database;
import core_cron;
import core_serde;
import interfaces;

/**
 * @file outbox.cppm
 * @brief Transactional outbox for events / jobs / side effects (CONTRACTS.md §4).
 *
 * Design notes
 * ------------
 * - "Context-local" means all state (the pending queue AND the transaction stack)
 *   lives on the `Outbox` instance itself. There is no external DB and no shared
 *   global outbox state for transactions: two `Outbox` objects are two independent
 *   contexts and never observe each other's emits or transactions.
 * - `emit()` inside a transaction is staged, not queued. It becomes visible to
 *   `drain()`/`pending()` only on `commit()`; `rollback()` discards it. This is the
 *   observable transaction contract.
 * - Nested transactions are supported: an inner `commit()` merges its staged events
 *   into the parent transaction's buffer (or into the pending queue when no parent
 *   exists); an inner `rollback()` discards only its own buffer.
 * - `drain()` is the flush point: it hands every committed event to each registered
 *   `Adapter::dispatch()` and, where practical, reuses `core_events` by publishing
 *   the drained event onto the ambient event bus when one is configured.
 */

export namespace core::outbox {

/** One record in the outbox: an event type, an opaque JSON-ish payload and the id of the
 * aggregate that produced it. Mirrors the Ghost "events / jobs / side effects" tuple. */
class Event
{
    public:
    std::string type;
    std::string payload;
    std::string aggregate_id;
};

/** A sink for drained outbox events (e.g. a real external adapter — see `core_adapters`). */
class Adapter
{
    public:
    virtual ~Adapter() = default;
    virtual void dispatch(const Event&) = 0;
};

namespace detail {

    /** @brief Optional host event sink, wired by the host instead of importing core_events here. */
    using EventSink = void (*)(const Event&);

    [[nodiscard]] inline EventSink& event_sink() noexcept
    {
        static EventSink sink{nullptr};
        return sink;
    }

    /** Process-wide adapter registry. Function-local static avoids static-initialisation order
     * issues; the registry is intentionally global because `register_adapter()` is a free
     * function with no `Outbox` context argument. */
    [[nodiscard]] inline std::vector<std::shared_ptr<Adapter>>& adapters()
    {
        static std::vector<std::shared_ptr<Adapter>> registry;
        return registry;
    }

} // namespace detail

/** Context-local transactional outbox. */
class Outbox
{
public:
    /** Adds an event. Inside a transaction it is staged; otherwise it is queued now. */
    void emit(Event event)
    {
        if (m_transactions.empty()) {
            m_pending.push_back(std::move(event));
        } else {
            m_transactions.back().push_back(std::move(event));
        }
    }

    /** Removes and returns every committed event in emit order, then clears the queue.
     * Staged (uncommitted) events are never returned. Each drained event is dispatched to
     * every registered adapter and, when an event bus is active, published on it. */
    [[nodiscard]] std::vector<Event> drain()
    {
        std::vector<Event> drained;
        drained.swap(m_pending);

        for (const Event& event: drained) {
            for (const auto& adapter: detail::adapters()) {
                if (adapter != nullptr) {
                    adapter->dispatch(event);
                }
            }
            if (detail::event_sink() != nullptr) {
                detail::event_sink()(event);
            }
        }
        return drained;
    }

    /** Opens a (possibly nested) transaction. Emits after this are staged. */
    void begin_transaction()
    {
        m_transactions.emplace_back();
    }

    /** Commits the innermost transaction: its staged events merge into the parent
     * transaction (if any) or into the pending queue, preserving emit order. No-op if
     * no transaction is open. */
    void commit()
    {
        if (m_transactions.empty()) {
            return;
        }
        auto staged = std::move(m_transactions.back());
        m_transactions.pop_back();
        auto& target = m_transactions.empty() ? m_pending : m_transactions.back();
        target.insert(
            target.end(),
            std::make_move_iterator(staged.begin()),
            std::make_move_iterator(staged.end())
        );
    }

    /** Rolls back the innermost transaction, discarding its staged events. No-op if no
     * transaction is open. */
    void rollback() noexcept
    {
        if (!m_transactions.empty()) {
            m_transactions.pop_back();
        }
    }

    /** Number of committed events currently waiting to be drained. Staged events are
     * deliberately excluded — transactions are observable through this value and `drain()`. */
    [[nodiscard]] std::size_t pending() const noexcept
    {
        return m_pending.size();
    }

private:
    std::vector<Event> m_pending;
    std::vector<std::vector<Event>> m_transactions; // stack; back() is innermost
};

/** Registers a global adapter that receives every event passed to `Outbox::drain()`.
 * Null adapters are ignored. */
inline void register_adapter(std::shared_ptr<Adapter> adapter)
{
    if (adapter != nullptr) {
        detail::adapters().push_back(std::move(adapter));
    }
}

/** @brief Host wiring: install a sink that forwards outbox events to the host bus. */
inline void set_event_sink(detail::EventSink sink) noexcept
{
    detail::event_sink() = sink;
}

/** @brief Process-wide outbox instance for adapter hooks and host integration. */
[[nodiscard]] inline Outbox& global_outbox() noexcept
{
    static Outbox instance;
    return instance;
}

/** @brief Persistent event row stored in the database. */
class OutboxRecord
{
    public:
    std::int64_t id{};
    std::string type{};
    std::string payload{};
    std::string aggregate_id{};
    std::string created_at{};
    std::string available_at{};
    std::string locked_until{};
    std::string last_error{};
    std::int64_t attempts{};
    bool processed{};
    bool failed{};
};

consteval auto core_db_reflect_meta(OutboxRecord*)
{
    return std::make_tuple(
        std::string_view{"outbox_events"},
        std::tuple{
            core::db::reflect::Field<
                "id",
                &core::outbox::OutboxRecord::id,
                core::db::ColumnType::BIGINT,
                core::db::FieldFlags::PRIMARY_KEY>{},
            core::db::reflect::Field<
                "type",
                &core::outbox::OutboxRecord::type,
                core::db::ColumnType::TEXT,
                core::db::FieldFlags::NOT_NULL>{},
            core::db::reflect::Field<
                "payload",
                &core::outbox::OutboxRecord::payload,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "aggregate_id",
                &core::outbox::OutboxRecord::aggregate_id,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "created_at",
                &core::outbox::OutboxRecord::created_at,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "available_at",
                &core::outbox::OutboxRecord::available_at,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "locked_until",
                &core::outbox::OutboxRecord::locked_until,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "last_error",
                &core::outbox::OutboxRecord::last_error,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "attempts",
                &core::outbox::OutboxRecord::attempts,
                core::db::ColumnType::BIGINT>{},
            core::db::reflect::Field<
                "processed",
                &core::outbox::OutboxRecord::processed,
                core::db::ColumnType::BOOLEAN>{},
            core::db::reflect::Field<
                "failed",
                &core::outbox::OutboxRecord::failed,
                core::db::ColumnType::BOOLEAN>{},
        }
    );
}

} // namespace core::outbox

export namespace core::outbox {

/** @brief Database-backed outbox. Append inside the caller's transaction, drain later. */
class OutboxStore
{
public:
    explicit OutboxStore(
        core::db::Database& db,
        std::int64_t max_attempts = 3,
        std::int64_t lease_seconds = 30
    ) :
        m_db{db},
        m_max_attempts{max_attempts},
        m_lease_seconds{lease_seconds}
    {
        if (m_db.is_open()) {
            m_db.register_table(core::db::reflect::EntityMeta<OutboxRecord>::table);
        }
    }

    void append(const Event& event)
    {
        OutboxRecord record;
        record.type = event.type;
        record.payload = event.payload;
        record.aggregate_id = event.aggregate_id;
        record.created_at = now_text();
        record.available_at = record.created_at;
        record.attempts = 0;
        record.processed = false;
        record.failed = false;
        (void)m_db.insert(record);
    }

    [[nodiscard]] std::vector<Event> pending(std::size_t limit = 100) const
    {
        std::vector<Event> result;
        for (const OutboxRecord& record: m_db.all<OutboxRecord>()) {
            if (record.processed || record.failed) {
                continue;
            }
            result.push_back(Event{record.type, record.payload, record.aggregate_id});
            if (result.size() >= limit) {
                break;
            }
        }
        return result;
    }

    /** @brief Locks due rows for one drainer lease. */
    [[nodiscard]] std::vector<OutboxRecord> claim(std::size_t limit = 100)
    {
        const std::int64_t now = now_value();
        std::vector<OutboxRecord> claimed;
        for (OutboxRecord record: m_db.all<OutboxRecord>()) {
            if (record.processed || record.failed || record.attempts >= m_max_attempts) {
                continue;
            }
            if (value_of(record.available_at) > now) {
                continue;
            }
            if (value_of(record.locked_until) > now) {
                continue;
            }
            record.locked_until = std::to_string(now + m_lease_seconds);
            update(record);
            claimed.push_back(std::move(record));
            if (claimed.size() >= limit) {
                break;
            }
        }
        return claimed;
    }

    bool complete(std::int64_t id)
    {
        for (OutboxRecord record: m_db.all<OutboxRecord>()) {
            if (record.id != id) {
                continue;
            }
            record.processed = true;
            record.locked_until.clear();
            record.failed = false;
            update(record);
            return true;
        }
        return false;
    }

    bool mark_processed(std::int64_t id)
    {
        return complete(id);
    }

    bool fail(std::int64_t id, std::string_view error)
    {
        for (OutboxRecord record: m_db.all<OutboxRecord>()) {
            if (record.id != id) {
                continue;
            }
            ++record.attempts;
            record.last_error = error;
            record.locked_until.clear();
            if (record.attempts >= m_max_attempts) {
                record.failed = true;
            } else {
                record.available_at = std::to_string(
                    now_value() + m_lease_seconds * record.attempts
                );
            }
            update(record);
            return true;
        }
        return false;
    }

    std::size_t drain(Adapter& adapter, std::size_t limit = 100)
    {
        std::size_t drained = 0;
        for (const OutboxRecord& record: claim(limit)) {
            try {
                adapter.dispatch(Event{record.type, record.payload, record.aggregate_id});
                (void)complete(record.id);
                ++drained;
            } catch (const std::exception& error) {
                (void)fail(record.id, error.what());
            } catch (...) {
                (void)fail(record.id, "unknown dispatch error");
            }
        }
        return drained;
    }

    /** @brief Removes processed and dead-lettered rows. */
    std::size_t purge_finished()
    {
        std::size_t purged = 0;
        for (const OutboxRecord& record: m_db.all<OutboxRecord>()) {
            if (record.processed || record.failed) {
                (void)m_db.remove<OutboxRecord>(core::db::to_db_value(record.id));
                ++purged;
            }
        }
        return purged;
    }

private:
    static std::int64_t now_value()
    {
        return std::chrono::duration_cast<std::chrono::seconds>(
                   std::chrono::system_clock::now().time_since_epoch()
        )
            .count();
    }

    static std::string now_text()
    {
        return std::to_string(now_value());
    }

    static std::int64_t value_of(const std::string& text)
    {
        if (text.empty()) {
            return 0;
        }
        try {
            return std::stoll(text);
        } catch (...) {
            return 0;
        }
    }

    void update(const OutboxRecord& record)
    {
        m_db.update_where<OutboxRecord, &OutboxRecord::id>(
            record,
            core::db::Compare::EQ,
            core::db::to_db_value(record.id)
        );
    }

    core::db::Database& m_db;
    std::int64_t m_max_attempts{3};
    std::int64_t m_lease_seconds{30};
};

/** @brief Drives OutboxStore from a cron tick or a server loop. */
class OutboxDrainer
{
public:
    static constexpr std::string_view job_name{"outbox.drain"};
    static constexpr std::string_view job_expression{"* * * * *"};

    OutboxDrainer(OutboxStore& store, Adapter& adapter) :
        m_store{store},
        m_adapter{adapter}
    {
    }

    std::size_t drain_once(std::size_t limit = 100)
    {
        return m_store.drain(m_adapter, limit);
    }

    /** @brief Registers the drain job on a cron backend. */
    bool schedule(core::cron::Cron& cron) const
    {
        return cron.schedule(job_name, job_expression).has_value();
    }

    /** @brief Call from the host fire callback; drains when the outbox job fires. */
    std::size_t on_fire(std::string_view fired_job)
    {
        return fired_job == job_name ? drain_once() : 0;
    }

private:
    OutboxStore& m_store;
    Adapter& m_adapter;
};

/** @brief Where a drained event should be sent. */
enum class OutboxTarget
{
    search,
    worker,
    notify,
};

/** @brief One event-type to service-destination mapping. */
class OutboxBinding
{
    public:
    std::string event_type{};
    OutboxTarget target{OutboxTarget::search};
    std::string destination{};
    interfaces::notify::Channel channel{interfaces::notify::Channel::email};
    std::vector<interfaces::notify::Recipient> recipients{};
    std::string subject{};
};

/**
 * @brief Routes drained events to the server services.
 *
 * Search events upsert `(destination, aggregate_id, payload)`. Worker events enqueue a task of
 * type `destination`. Notify events send a Message built from the binding and the event payload.
 */
class ServiceAdapter : public Adapter
{
public:
    ServiceAdapter(
        interfaces::notify::IUserNotifier* notifier,
        interfaces::ISearchProvider* search,
        interfaces::IWorkerOrchestrator* workers
    ) :
        m_notifier{notifier},
        m_search{search},
        m_workers{workers}
    {
    }

    void bind(OutboxBinding binding)
    {
        m_bindings.push_back(std::move(binding));
    }

    void dispatch(const Event& event) override
    {
        for (const OutboxBinding& binding: m_bindings) {
            if (binding.event_type != event.type) {
                continue;
            }
            switch (binding.target) {
                case OutboxTarget::search:
                    if (m_search != nullptr) {
                        m_search->index(
                            binding.destination,
                            event.aggregate_id,
                            event.payload,
                            [](std::string_view) {}
                        );
                    }
                    return;
                case OutboxTarget::worker:
                    if (m_workers != nullptr) {
                        interfaces::Value input{};
                        if (const auto parsed =
                                core_serde::JsonCodec{}.decode<interfaces::Value>(event.payload)) {
                            input = *parsed;
                        }
                        m_workers->enqueue(
                            binding.destination,
                            input,
                            [](std::optional<std::string>) {}
                        );
                    }
                    return;
                case OutboxTarget::notify:
                    if (m_notifier != nullptr) {
                        interfaces::notify::Message message;
                        message.channel = binding.channel;
                        message.recipients = binding.recipients;
                        message.subject = binding.subject;
                        message.text = event.payload;
                        message.payload_json = event.payload;
                        message.metadata["event_type"] = event.type;
                        message.metadata["aggregate_id"] = event.aggregate_id;
                        (void)m_notifier->send(message);
                    }
                    return;
            }
        }
    }

private:
    interfaces::notify::IUserNotifier* m_notifier{nullptr};
    interfaces::ISearchProvider* m_search{nullptr};
    interfaces::IWorkerOrchestrator* m_workers{nullptr};
    std::vector<OutboxBinding> m_bindings{};
};

} // namespace core::outbox

