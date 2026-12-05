export module core_behavior:audit_log;

import std;
import core_database;
import interfaces;
import :serializer;

export namespace core::behavior {

/** @brief Append-only audit row for one CRUD mutation. */
struct AuditRecord
{
    std::int64_t id{};
    std::string table_name{};
    std::string operation{};
    std::string aggregate_id{};
    std::string actor_id{};
    std::string payload{};
    std::string created_at{};
};

consteval auto core_db_reflect_meta(AuditRecord*)
{
    return std::make_tuple(
        std::string_view{"behavior_audit"},
        std::tuple{
            core::db::reflect::Field<
                "id",
                &AuditRecord::id,
                core::db::ColumnType::BIGINT,
                core::db::FieldFlags::PRIMARY_KEY>{},
            core::db::reflect::Field<
                "table_name",
                &AuditRecord::table_name,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "operation",
                &AuditRecord::operation,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "aggregate_id",
                &AuditRecord::aggregate_id,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "actor_id",
                &AuditRecord::actor_id,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "payload",
                &AuditRecord::payload,
                core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<
                "created_at",
                &AuditRecord::created_at,
                core::db::ColumnType::TEXT>{},
        }
    );
}

/** @brief Writes audit rows inside the caller's transaction. */
class AuditLog
{
public:
    explicit AuditLog(core::db::Database& db) :
        m_db{db}
    {
        if (m_db.is_open()) {
            m_db.register_table(core::db::reflect::EntityMeta<AuditRecord>::table);
        }
    }

    void record(
        std::string_view operation,
        std::string_view table,
        std::string_view aggregate_id,
        std::string_view actor_id,
        std::string_view payload
    )
    {
        AuditRecord row;
        row.table_name = table;
        row.operation = operation;
        row.aggregate_id = aggregate_id;
        row.actor_id = actor_id;
        row.payload = payload;
        row.created_at = std::to_string(
            std::chrono::duration_cast<std::chrono::seconds>(
                std::chrono::system_clock::now().time_since_epoch()
            )
                .count()
        );
        (void)m_db.insert(row);
    }

    [[nodiscard]] std::vector<AuditRecord> entries(std::string_view table) const
    {
        std::vector<AuditRecord> result;
        for (const AuditRecord& row: m_db.all<AuditRecord>()) {
            if (row.table_name == table) {
                result.push_back(row);
            }
        }
        return result;
    }

private:
    core::db::Database& m_db;
};

} // namespace core::behavior
