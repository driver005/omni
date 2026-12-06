export module mailbox:tokens;

import std;
import core_database;
import core_model;
import core_serde;

export namespace mailbox {

/** @brief A one-time anonymous token that has already been spent. */
class SpentToken : public core::model::Serializer<SpentToken>
{
public:
    SpentToken() = default;

    SpentToken(std::string token_hash, std::string model) :
        m_token_hash{std::move(token_hash)},
        m_model{std::move(model)}
    {
        m_spent_at = std::to_string(
            std::chrono::duration_cast<std::chrono::seconds>(
                std::chrono::system_clock::now().time_since_epoch()
            )
                .count()
        );
    }

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"id", &SpentToken::m_id, serde::FieldOptions::init().pk()>{},
            serde::FieldMeta<"token_hash", &SpentToken::m_token_hash, serde::FieldOptions::init()>{},
            serde::FieldMeta<"model", &SpentToken::m_model, serde::FieldOptions::init()>{},
            serde::FieldMeta<"spent_at", &SpentToken::m_spent_at, serde::FieldOptions::init()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "spent_tokens";
    }

    [[nodiscard]] std::string_view token_hash() const noexcept
    {
        return m_token_hash;
    }

    [[nodiscard]] std::string_view model() const noexcept
    {
        return m_model;
    }

    [[nodiscard]] std::string_view spent_at() const noexcept
    {
        return m_spent_at;
    }

private:
    std::int64_t m_id{};
    std::string m_token_hash{};
    std::string m_model{};
    std::string m_spent_at{};

public:
    static constexpr auto token_hash_member = &SpentToken::m_token_hash;
};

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
        auto existing = m_db.find_first_by<SpentToken, SpentToken::token_hash_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(token_hash)
        );
        if (existing) {
            return false;
        }
        (void)SpentToken{std::string{token_hash}, std::string{model}}.insert(m_db);
        return true;
    }

private:
    core::db::Database& m_db;
};

} // namespace mailbox
