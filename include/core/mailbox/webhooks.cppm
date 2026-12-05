module;

#include <openssl/hmac.h>

export module core_mailbox:webhooks;

import std;
import core_database;
import interfaces;

export namespace core::mailbox {

struct ClientWebhook
{
    std::int64_t id{};
    std::string client_key_id{};
    std::string url{};
    std::string secret{};
    std::string active{};
};

consteval auto core_db_reflect_meta(ClientWebhook*)
{
    return std::make_tuple(
        std::string_view{"client_webhooks"},
        std::tuple{
            core::db::reflect::Field<"id", &ClientWebhook::id, core::db::ColumnType::BIGINT, core::db::FieldFlags::PRIMARY_KEY>{},
            core::db::reflect::Field<"client_key_id", &ClientWebhook::client_key_id, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"url", &ClientWebhook::url, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"secret", &ClientWebhook::secret, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"active", &ClientWebhook::active, core::db::ColumnType::TEXT>{},
        }
    );
}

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
        for (ClientWebhook row: m_db.all<ClientWebhook>()) {
            if (row.client_key_id == client_key_id) {
                row.url = std::move(url);
                row.secret = std::move(secret);
                row.active = "true";
                m_db.update_where<ClientWebhook, &ClientWebhook::id>(
                    row,
                    core::db::Compare::EQ,
                    core::db::to_db_value(row.id)
                );
                return;
            }
        }
        ClientWebhook row;
        row.client_key_id = std::move(client_key_id);
        row.url = std::move(url);
        row.secret = std::move(secret);
        row.active = "true";
        (void)m_db.insert(row);
    }

    void revoke(std::string_view client_key_id)
    {
        for (ClientWebhook row: m_db.all<ClientWebhook>()) {
            if (row.client_key_id != client_key_id) {
                continue;
            }
            row.active = "false";
            m_db.update_where<ClientWebhook, &ClientWebhook::id>(
                row,
                core::db::Compare::EQ,
                core::db::to_db_value(row.id)
            );
            return;
        }
    }

    bool deliver(
        std::string_view client_key_id,
        std::string_view envelope,
        const Sender& sender
    ) const
    {
        for (const ClientWebhook& row: m_db.all<ClientWebhook>()) {
            if (row.client_key_id != client_key_id || row.active != "true") {
                continue;
            }
            const std::string signature = sign(row.secret, envelope);
            return sender(row.url, envelope, signature);
        }
        return false;
    }

    [[nodiscard]] static std::string sign(std::string_view secret, std::string_view payload)
    {
        unsigned char digest[EVP_MAX_MD_SIZE];
        unsigned int length = 0;
        (void)HMAC(
            EVP_sha256(),
            reinterpret_cast<const unsigned char*>(secret.data()),
            static_cast<int>(secret.size()),
            reinterpret_cast<const unsigned char*>(payload.data()),
            payload.size(),
            digest,
            &length
        );
        std::string hex;
        for (unsigned int i = 0; i < length; ++i) {
            hex += std::format("{:02x}", digest[i]);
        }
        return hex;
    }

private:
    core::db::Database& m_db;
};

} // namespace core::mailbox
