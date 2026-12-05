export module plugin_mailbox_postgres;

import std;
import core_database;
import core_serde;
import interfaces;

export namespace plugin::mailbox {

/** @brief Runs behavior-generated SQL through a plugin IDatabase backend. */
class IDatabaseBackend final : public core::db::StorageBackend
{
public:
    explicit IDatabaseBackend(interfaces::IDatabase& database) :
        m_database{database}
    {
    }

    [[nodiscard]] std::string_view name() const noexcept override
    {
        return m_database.backend_name();
    }

    [[nodiscard]] bool is_open() const noexcept override
    {
        return m_database.is_connected();
    }

    void open() override {}
    void close() override {}

    void create_table(std::string_view) override
    {
        // Schema is owned by migrations.
    }

    [[nodiscard]] core::db::QueryResult run(const core::db::QuerySpec& spec) override
    {
        const std::string json = execute(spec.to_sql());
        core::db::QueryResult result;
        auto document = core_serde::JsonCodec{}.decode<serde::Value>(json);
        if (!document) {
            return result;
        }
        const auto* array = std::get_if<serde::Value::Array>(&document->get());
        if (array == nullptr) {
            return result;
        }
        for (const auto& entry: *array) {
            const auto* object = std::get_if<serde::Value::Object>(&entry.get());
            if (object == nullptr) {
                continue;
            }
            core::db::Row row;
            for (const auto& [key, value]: *object) {
                row.cells[key] = to_db_value(value);
            }
            result.rows.push_back(std::move(row));
        }
        result.rows_affected = result.rows.size();
        return result;
    }

    std::uint64_t insert(
        std::string_view table,
        const std::map<std::string, core::db::DbValue>& values
    ) override
    {
        std::string columns;
        std::string literals;
        for (const auto& [column, value]: values) {
            columns += (columns.empty() ? "" : ",") + column;
            literals += (literals.empty() ? "" : ",") + core::db::DbValueLiteral{}(value);
        }
        return execute(std::format("INSERT INTO {} ({}) VALUES ({})", table, columns, literals))
                       .empty()
                   ? 0
                   : 1;
    }

    std::uint64_t update(
        std::string_view table,
        const std::map<std::string, core::db::DbValue>& values,
        std::string_view key,
        const core::db::DbValue& key_value
    ) override
    {
        std::string assignments;
        for (const auto& [column, value]: values) {
            assignments += (assignments.empty() ? "" : ",") + column + "=" +
                           core::db::DbValueLiteral{}(value);
        }
        return execute(
                   std::format(
                       "UPDATE {} SET {} WHERE {}={}",
                       table,
                       assignments,
                       key,
                       core::db::DbValueLiteral{}(key_value)
                   )
               )
                       .empty()
                   ? 0
                   : 1;
    }

    std::uint64_t remove(
        std::string_view table,
        std::string_view key,
        const core::db::DbValue& key_value
    ) override
    {
        return execute(
                   std::format(
                       "DELETE FROM {} WHERE {}={}",
                       table,
                       key,
                       core::db::DbValueLiteral{}(key_value)
                   )
               )
                       .empty()
                   ? 0
                   : 1;
    }

private:
    [[nodiscard]] std::string execute(std::string_view sql)
    {
        std::promise<std::string> promise;
        auto future = promise.get_future();
        m_database.query(
            sql,
            [&promise](std::string_view result)
            {
                promise.set_value(std::string{result});
            }
        );
        return future.get();
    }

    [[nodiscard]] static core::db::DbValue to_db_value(const serde::Value& value)
    {
        return std::visit(
            [&value](const auto& item) -> core::db::DbValue
            {
                using T = std::decay_t<decltype(item)>;
                if constexpr (std::same_as<T, std::nullptr_t>) {
                    return core::db::Null{};
                } else if constexpr (std::same_as<T, bool>) {
                    return item;
                } else if constexpr (std::same_as<T, std::int64_t>) {
                    return item;
                } else if constexpr (std::is_arithmetic_v<T>) {
                    return static_cast<double>(item);
                } else if constexpr (std::same_as<T, std::string>) {
                    return item;
                } else {
                    return serde::Ser::encode_json(value);
                }
            },
            value.get()
        );
    }

    interfaces::IDatabase& m_database;
};

} // namespace plugin::mailbox
