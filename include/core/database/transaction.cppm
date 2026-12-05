export module core_database:transaction;

import std;
import :database;
import :runtime;
import :driver;

export namespace core::db {

/**
 * @brief RAII transaction over the database facade.
 *
 * The destructor rolls back unless commit() was called. `after_commit` callbacks run only
 * after the backend commit succeeds; `after_rollback` callbacks run after a rollback.
 */
class Transaction
{
public:
    explicit Transaction(Database& db) :
        m_db{&db}
    {
        if (!db.m_runtime || !db.m_runtime->driver().is_open()) {
            throw std::logic_error("core_database: transaction requires an open database");
        }
        db.m_runtime->driver().begin();
    }

    Transaction(const Transaction&) = delete;
    Transaction& operator=(const Transaction&) = delete;

    Transaction(Transaction&& other) noexcept :
        m_db{other.m_db},
        m_done{other.m_done},
        m_after_commit{std::move(other.m_after_commit)},
        m_after_rollback{std::move(other.m_after_rollback)}
    {
        other.m_db = nullptr;
        other.m_done = true;
    }

    Transaction& operator=(Transaction&&) = delete;

    ~Transaction()
    {
        if (!m_done) {
            rollback();
        }
    }

    void commit()
    {
        if (m_done) {
            return;
        }
        m_db->m_runtime->driver().commit();
        m_done = true;
        for (auto& callback: m_after_commit) {
            callback();
        }
        m_after_commit.clear();
        m_after_rollback.clear();
    }

    void rollback() noexcept
    {
        if (m_done) {
            return;
        }
        m_done = true;
        try {
            m_db->m_runtime->driver().rollback();
        } catch (...) {
        }
        for (auto& callback: m_after_rollback) {
            try {
                callback();
            } catch (...) {
            }
        }
        m_after_commit.clear();
        m_after_rollback.clear();
    }

    [[nodiscard]] bool active() const noexcept
    {
        return !m_done;
    }

    void after_commit(std::function<void()> callback)
    {
        if (m_done) {
            throw std::logic_error("core_database: transaction is already finished");
        }
        m_after_commit.push_back(std::move(callback));
    }

    void after_rollback(std::function<void()> callback)
    {
        if (m_done) {
            throw std::logic_error("core_database: transaction is already finished");
        }
        m_after_rollback.push_back(std::move(callback));
    }

private:
    Database* m_db{nullptr};
    bool m_done{false};
    std::vector<std::function<void()>> m_after_commit{};
    std::vector<std::function<void()>> m_after_rollback{};
};

Transaction Database::transaction()
{
    return Transaction{*this};
}

} // namespace core::db
