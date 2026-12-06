export module mailbox:webhooks;

import std;
import core_crypto;
import core_database;
import core_model;
import core_serde;
import interfaces;

export namespace mailbox {

/** @brief Per-client webhook registration and signed delivery. */
class ClientWebhook : public core::model::Serializer<ClientWebhook>
{
public:
    ClientWebhook() = default;

    ClientWebhook(std::string client_key_id, std::string url, std::string secret) :
        m_client_key_id{std::move(client_key_id)},
        m_url{std::move(url)},
        m_secret{std::move(secret)},
        m_active{true}
    {
    }

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"id", &ClientWebhook::m_id, serde::FieldOptions::init().pk()>{},
            serde::FieldMeta<
                "client_key_id",
                &ClientWebhook::m_client_key_id,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<"url", &ClientWebhook::m_url, serde::FieldOptions::init()>{},
            serde::FieldMeta<"secret", &ClientWebhook::m_secret, serde::FieldOptions::init()>{},
            serde::FieldMeta<"active", &ClientWebhook::m_active, serde::FieldOptions::init()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "client_webhooks";
    }

    [[nodiscard]] std::int64_t id() const noexcept
    {
        return m_id;
    }

    [[nodiscard]] std::string_view client_key_id() const noexcept
    {
        return m_client_key_id;
    }

    [[nodiscard]] std::string_view url() const noexcept
    {
        return m_url;
    }

    [[nodiscard]] std::string_view secret() const noexcept
    {
        return m_secret;
    }

    [[nodiscard]] bool active() const noexcept
    {
        return m_active;
    }

    ClientWebhook& activate(std::string url, std::string secret)
    {
        m_url = std::move(url);
        m_secret = std::move(secret);
        m_active = true;
        return *this;
    }

    ClientWebhook& revoke()
    {
        m_active = false;
        return *this;
    }

private:
    std::int64_t m_id{};
    std::string m_client_key_id{};
    std::string m_url{};
    std::string m_secret{};
    bool m_active{true};

public:
    static constexpr auto client_key_id_member = &ClientWebhook::m_client_key_id;
};

/** @brief Registers and sends per-client signed response webhooks. */
class WebhookRegistry
{
public:
    using Sender = std::function<bool(std::string_view, std::string_view, std::string_view)>;

    explicit WebhookRegistry(core::db::Database& db) :
        m_db{db}
    {
        if (m_db.is_open()) {
            m_db.register_table(core::db::reflect::EntityMeta<ClientWebhook>::table);
        }
    }

    void register_webhook(std::string client_key_id, std::string url, std::string secret)
    {
        auto existing = m_db.find_first_by<ClientWebhook, ClientWebhook::client_key_id_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(client_key_id)
        );
        if (existing) {
            existing->activate(std::move(url), std::move(secret));
            (void)existing->update(m_db);
            return;
        }
        (void)ClientWebhook{std::move(client_key_id), std::move(url), std::move(secret)}.insert(m_db);
    }

    void revoke(std::string_view client_key_id)
    {
        auto existing = m_db.find_first_by<ClientWebhook, ClientWebhook::client_key_id_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(client_key_id)
        );
        if (existing) {
            existing->revoke();
            (void)existing->update(m_db);
        }
    }

    bool deliver(
        std::string_view client_key_id,
        std::string_view envelope,
        const Sender& sender
    ) const
    {
        auto existing = m_db.find_first_by<ClientWebhook, ClientWebhook::client_key_id_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(client_key_id)
        );
        if (!existing || !existing->active()) {
            return false;
        }
        return sender(
            existing->url(),
            envelope,
            sign(existing->secret(), envelope)
        );
    }

    [[nodiscard]] static std::string sign(std::string_view secret, std::string_view payload)
    {
        return core::crypto::hmac_sha256_hex(secret, payload);
    }

private:
    core::db::Database& m_db;
};

} // namespace mailbox
