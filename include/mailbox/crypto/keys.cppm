export module mailbox:keys;

import std;
import core_crypto;
import core_database;
import core_model;
import core_serde;

export namespace mailbox {

/** @brief One signed model-worker public key. */
class WorkerKey : public core::model::Serializer<WorkerKey>
{
public:
    WorkerKey() = default;

    WorkerKey(std::string model, std::string key_id, std::string public_key, std::string signed_at) :
        m_model{std::move(model)},
        m_key_id{std::move(key_id)},
        m_public_key{std::move(public_key)},
        m_signed_at{std::move(signed_at)}
    {
    }

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"id", &WorkerKey::m_id, serde::FieldOptions::init().pk()>{},
            serde::FieldMeta<"model", &WorkerKey::m_model, serde::FieldOptions::init()>{},
            serde::FieldMeta<"key_id", &WorkerKey::m_key_id, serde::FieldOptions::init()>{},
            serde::FieldMeta<"public_key", &WorkerKey::m_public_key, serde::FieldOptions::init()>{},
            serde::FieldMeta<"signed_at", &WorkerKey::m_signed_at, serde::FieldOptions::init()>{},
            serde::FieldMeta<"revoked_at", &WorkerKey::m_revoked_at, serde::FieldOptions::init()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "worker_keys";
    }

    [[nodiscard]] std::string_view model() const noexcept
    {
        return m_model;
    }

    [[nodiscard]] std::string_view key_id() const noexcept
    {
        return m_key_id;
    }

    [[nodiscard]] std::string_view public_key() const noexcept
    {
        return m_public_key;
    }

    [[nodiscard]] bool revoked() const noexcept
    {
        return !m_revoked_at.empty();
    }

    WorkerKey& revoke(std::string now)
    {
        m_revoked_at = std::move(now);
        return *this;
    }

private:
    std::int64_t m_id{};
    std::string m_model{};
    std::string m_key_id{};
    std::string m_public_key{};
    std::string m_signed_at{};
    std::string m_revoked_at{};

public:
    static constexpr auto key_id_member = &WorkerKey::m_key_id;
};

/** @brief One signed client public key. */
class ClientKey : public core::model::Serializer<ClientKey>
{
public:
    ClientKey() = default;

    ClientKey(std::string client_key_id, std::string public_key, std::string signed_at) :
        m_client_key_id{std::move(client_key_id)},
        m_public_key{std::move(public_key)},
        m_signed_at{std::move(signed_at)}
    {
    }

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"id", &ClientKey::m_id, serde::FieldOptions::init().pk()>{},
            serde::FieldMeta<
                "client_key_id",
                &ClientKey::m_client_key_id,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<"public_key", &ClientKey::m_public_key, serde::FieldOptions::init()>{},
            serde::FieldMeta<"signed_at", &ClientKey::m_signed_at, serde::FieldOptions::init()>{},
            serde::FieldMeta<"revoked_at", &ClientKey::m_revoked_at, serde::FieldOptions::init()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "client_keys";
    }

    [[nodiscard]] std::string_view client_key_id() const noexcept
    {
        return m_client_key_id;
    }

    [[nodiscard]] std::string_view public_key() const noexcept
    {
        return m_public_key;
    }

    [[nodiscard]] bool revoked() const noexcept
    {
        return !m_revoked_at.empty();
    }

    ClientKey& revoke(std::string now)
    {
        m_revoked_at = std::move(now);
        return *this;
    }

private:
    std::int64_t m_id{};
    std::string m_client_key_id{};
    std::string m_public_key{};
    std::string m_signed_at{};
    std::string m_revoked_at{};

public:
    static constexpr auto client_key_id_member = &ClientKey::m_client_key_id;
};

/** @brief Server-signed key directory for model workers and clients. */
class KeyDirectory
{
public:
    class SignedKey
    {
    public:
        SignedKey() = default;
        SignedKey(std::string key_id, std::string public_key, std::string signature) :
            m_key_id{std::move(key_id)},
            m_public_key{std::move(public_key)},
            m_signature{std::move(signature)}
        {
        }

        [[nodiscard]] std::string_view key_id() const noexcept
        {
            return m_key_id;
        }

        [[nodiscard]] std::string_view public_key() const noexcept
        {
            return m_public_key;
        }

        [[nodiscard]] std::string_view signature() const noexcept
        {
            return m_signature;
        }

    private:
        std::string m_key_id{};
        std::string m_public_key{};
        std::string m_signature{};
    };

    KeyDirectory(core::db::Database& db, core::crypto::Ed25519::SecretKey signing_key) :
        m_db{db},
        m_signing_key{signing_key}
    {
        if (m_db.is_open()) {
            m_db.register_table(core::db::reflect::EntityMeta<WorkerKey>::table);
            m_db.register_table(core::db::reflect::EntityMeta<ClientKey>::table);
        }
        core::crypto::Ed25519::init();
    }

    void add_worker(std::string model, std::string key_id, std::string public_key)
    {
        (void)WorkerKey{std::move(model), std::move(key_id), std::move(public_key), now_text()}
            .insert(m_db);
    }

    void add_client(std::string client_key_id, std::string public_key)
    {
        (void)ClientKey{std::move(client_key_id), std::move(public_key), now_text()}.insert(m_db);
    }

    void revoke_worker(std::string_view key_id)
    {
        auto row = m_db.find_first_by<WorkerKey, WorkerKey::key_id_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(key_id)
        );
        if (row) {
            (void)row->revoke(now_text()).update(m_db);
        }
    }

    void revoke_client(std::string_view client_key_id)
    {
        auto row = m_db.find_first_by<ClientKey, ClientKey::client_key_id_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(client_key_id)
        );
        if (row) {
            (void)row->revoke(now_text()).update(m_db);
        }
    }

    [[nodiscard]] std::optional<SignedKey> worker_key(
        std::string_view model,
        std::string_view key_id
    ) const
    {
        auto row = m_db.find_first_by<WorkerKey, WorkerKey::key_id_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(key_id)
        );
        if (!row || row->model() != model || row->revoked()) {
            return std::nullopt;
        }
        return signed_key(row->key_id(), row->public_key());
    }

    [[nodiscard]] std::optional<SignedKey> client_key(std::string_view client_key_id) const
    {
        auto row = m_db.find_first_by<ClientKey, ClientKey::client_key_id_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(client_key_id)
        );
        if (!row || row->revoked()) {
            return std::nullopt;
        }
        return signed_key(row->client_key_id(), row->public_key());
    }

private:
    [[nodiscard]] SignedKey signed_key(std::string_view key_id, std::string_view public_key) const
    {
        const std::string message = std::string{key_id} + "\n" + std::string{public_key};
        const auto signature = core::crypto::Ed25519::sign(m_signing_key, message);
        if (!signature) {
            return SignedKey{std::string{key_id}, std::string{public_key}, {}};
        }
        return SignedKey{
            std::string{key_id},
            std::string{public_key},
            std::string{
                reinterpret_cast<const char*>(signature->data()),
                signature->size(),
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
    core::crypto::Ed25519::SecretKey m_signing_key{};
};

} // namespace mailbox
