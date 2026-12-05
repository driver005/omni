module;

#include <sodium.h>

export module core_mailbox:keys;

import std;
import core_database;

export namespace core::mailbox {

struct WorkerKey
{
    std::int64_t id{};
    std::string model{};
    std::string key_id{};
    std::string public_key{};
    std::string signed_at{};
    std::string revoked_at{};
};

struct ClientKey
{
    std::int64_t id{};
    std::string client_key_id{};
    std::string public_key{};
    std::string signed_at{};
    std::string revoked_at{};
};

consteval auto core_db_reflect_meta(WorkerKey*)
{
    return std::make_tuple(
        std::string_view{"worker_keys"},
        std::tuple{
            core::db::reflect::Field<"id", &WorkerKey::id, core::db::ColumnType::BIGINT, core::db::FieldFlags::PRIMARY_KEY>{},
            core::db::reflect::Field<"model", &WorkerKey::model, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"key_id", &WorkerKey::key_id, core::db::ColumnType::TEXT, core::db::FieldFlags::UNIQUE>{},
            core::db::reflect::Field<"public_key", &WorkerKey::public_key, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"signed_at", &WorkerKey::signed_at, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"revoked_at", &WorkerKey::revoked_at, core::db::ColumnType::TEXT>{},
        }
    );
}

consteval auto core_db_reflect_meta(ClientKey*)
{
    return std::make_tuple(
        std::string_view{"client_keys"},
        std::tuple{
            core::db::reflect::Field<"id", &ClientKey::id, core::db::ColumnType::BIGINT, core::db::FieldFlags::PRIMARY_KEY>{},
            core::db::reflect::Field<"client_key_id", &ClientKey::client_key_id, core::db::ColumnType::TEXT, core::db::FieldFlags::UNIQUE>{},
            core::db::reflect::Field<"public_key", &ClientKey::public_key, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"signed_at", &ClientKey::signed_at, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"revoked_at", &ClientKey::revoked_at, core::db::ColumnType::TEXT>{},
        }
    );
}

/** @brief Server-signed key directory for model workers and clients. */
class KeyDirectory
{
public:
    class SignedKey
    {
    public:
        std::string key_id{};
        std::string public_key{};
        std::string signature{};
    };

    KeyDirectory(
        core::db::Database& db,
        std::array<unsigned char, crypto_sign_SECRETKEYBYTES> signing_key
    ) :
        m_db{db},
        m_signing_key{signing_key}
    {
        if (m_db.is_open()) {
            m_db.register_table(core::db::reflect::EntityMeta<WorkerKey>::table);
            m_db.register_table(core::db::reflect::EntityMeta<ClientKey>::table);
        }
        (void)sodium_init();
    }

    void add_worker(std::string model, std::string key_id, std::string public_key)
    {
        WorkerKey row;
        row.model = std::move(model);
        row.key_id = std::move(key_id);
        row.public_key = std::move(public_key);
        row.signed_at = now_text();
        (void)m_db.insert(row);
    }

    void add_client(std::string client_key_id, std::string public_key)
    {
        ClientKey row;
        row.client_key_id = std::move(client_key_id);
        row.public_key = std::move(public_key);
        row.signed_at = now_text();
        (void)m_db.insert(row);
    }

    void revoke_worker(std::string_view key_id)
    {
        for (WorkerKey row: m_db.all<WorkerKey>()) {
            if (row.key_id != key_id) {
                continue;
            }
            row.revoked_at = now_text();
            m_db.update_where<WorkerKey, &WorkerKey::id>(
                row,
                core::db::Compare::EQ,
                core::db::to_db_value(row.id)
            );
            return;
        }
    }

    void revoke_client(std::string_view client_key_id)
    {
        for (ClientKey row: m_db.all<ClientKey>()) {
            if (row.client_key_id != client_key_id) {
                continue;
            }
            row.revoked_at = now_text();
            m_db.update_where<ClientKey, &ClientKey::id>(
                row,
                core::db::Compare::EQ,
                core::db::to_db_value(row.id)
            );
            return;
        }
    }

    [[nodiscard]] std::optional<SignedKey> worker_key(
        std::string_view model,
        std::string_view key_id
    ) const
    {
        for (const WorkerKey& row: m_db.all<WorkerKey>()) {
            if (row.model == model && row.key_id == key_id && row.revoked_at.empty()) {
                return signed_key(row.key_id, row.public_key);
            }
        }
        return std::nullopt;
    }

    [[nodiscard]] std::optional<SignedKey> client_key(std::string_view client_key_id) const
    {
        for (const ClientKey& row: m_db.all<ClientKey>()) {
            if (row.client_key_id == client_key_id && row.revoked_at.empty()) {
                return signed_key(row.client_key_id, row.public_key);
            }
        }
        return std::nullopt;
    }

private:
    [[nodiscard]] SignedKey signed_key(std::string_view key_id, std::string_view public_key) const
    {
        const std::string message = std::string{key_id} + "\n" + std::string{public_key};
        std::array<unsigned char, crypto_sign_BYTES> signature{};
        unsigned long long length = 0;
        crypto_sign_detached(
            signature.data(),
            &length,
            reinterpret_cast<const unsigned char*>(message.data()),
            message.size(),
            m_signing_key.data()
        );
        return SignedKey{
            .key_id = std::string{key_id},
            .public_key = std::string{public_key},
            .signature = std::string{
                reinterpret_cast<const char*>(signature.data()),
                static_cast<std::size_t>(length),
            },
        };
    }

    static std::string now_text()
    {
        return std::to_string(
            std::chrono::duration_cast<std::chrono::seconds>(
                std::chrono::system_clock::now().time_since_epoch()
            )
                .count()
        );
    }

    core::db::Database& m_db;
    std::array<unsigned char, crypto_sign_SECRETKEYBYTES> m_signing_key{};
};

} // namespace core::mailbox
