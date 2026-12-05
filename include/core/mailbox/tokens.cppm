export module core_mailbox:tokens;

import std;
import core_database;

export namespace core::mailbox {

struct SpentToken
{
    std::int64_t id{};
    std::string token_hash{};
    std::string model{};
    std::string spent_at{};
};

consteval auto core_db_reflect_meta(SpentToken*)
{
    return std::make_tuple(
        std::string_view{"spent_tokens"},
        std::tuple{
            core::db::reflect::Field<"id", &SpentToken::id, core::db::ColumnType::BIGINT, core::db::FieldFlags::PRIMARY_KEY>{},
            core::db::reflect::Field<"token_hash", &SpentToken::token_hash, core::db::ColumnType::TEXT, core::db::FieldFlags::UNIQUE>{},
            core::db::reflect::Field<"model", &SpentToken::model, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"spent_at", &SpentToken::spent_at, core::db::ColumnType::TEXT>{},
        }
    );
}

/** @brief Prevents double-spend of anonymous tokens. */
class TokenStore
{
public:
    explicit TokenStore(core::db::Database& db) :
        m_db{db}
    {
        if (m_db.is_open()) {
            m_db.register_table(core::db::reflect::EntityMeta<SpentToken>::table);
        }
    }

    bool consume(std::string_view token_hash, std::string_view model)
    {
        for (const SpentToken& row: m_db.all<SpentToken>()) {
            if (row.token_hash == token_hash) {
                return false;
            }
        }
        SpentToken row;
        row.token_hash = token_hash;
        row.model = model;
        row.spent_at = std::to_string(
            std::chrono::duration_cast<std::chrono::seconds>(
                std::chrono::system_clock::now().time_since_epoch()
            )
                .count()
        );
        (void)m_db.insert(row);
        return true;
    }

private:
    core::db::Database& m_db;
};

} // namespace core::mailbox
