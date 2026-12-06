export module mailbox:queue;

import std;
import core_database;
import core_model;
import core_serde;
import interfaces;

export namespace mailbox {

/** @brief One stored encrypted model message and its lease state. */
class ModelMessage : public core::model::Serializer<ModelMessage>
{
public:
    ModelMessage() = default;

    explicit ModelMessage(const interfaces::mailbox::Envelope& envelope) :
        m_message_id{envelope.message_id},
        m_model{envelope.model},
        m_recipient_key_id{envelope.recipient_key_id},
        m_ciphertext{envelope.ciphertext},
        m_status{"pending"},
        m_created_at{envelope.created_at}
    {
    }

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"id", &ModelMessage::m_id, serde::FieldOptions::init().pk()>{},
            serde::FieldMeta<
                "message_id",
                &ModelMessage::m_message_id,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<"model", &ModelMessage::m_model, serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "recipient_key_id",
                &ModelMessage::m_recipient_key_id,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "ciphertext",
                &ModelMessage::m_ciphertext,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<"status", &ModelMessage::m_status, serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "lease_token",
                &ModelMessage::m_lease_token,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "lease_until",
                &ModelMessage::m_lease_until,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "available_at",
                &ModelMessage::m_available_at,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "last_error",
                &ModelMessage::m_last_error,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "attempts",
                &ModelMessage::m_attempts,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "created_at",
                &ModelMessage::m_created_at,
                serde::FieldOptions::init()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "model_messages";
    }

    [[nodiscard]] std::int64_t id() const noexcept
    {
        return m_id;
    }

    [[nodiscard]] std::string_view model() const noexcept
    {
        return m_model;
    }

    [[nodiscard]] std::string_view status() const noexcept
    {
        return m_status;
    }

    [[nodiscard]] std::string_view lease_token() const noexcept
    {
        return m_lease_token;
    }

    [[nodiscard]] std::int64_t attempts() const noexcept
    {
        return m_attempts;
    }

    [[nodiscard]] interfaces::mailbox::Envelope envelope() const
    {
        return interfaces::mailbox::Envelope{
            .message_id = m_message_id,
            .model = m_model,
            .recipient_key_id = m_recipient_key_id,
            .ciphertext = m_ciphertext,
            .created_at = m_created_at,
        };
    }

    ModelMessage& lease(std::string token, std::int64_t now, std::int64_t lease_seconds)
    {
        m_status = "leased";
        m_lease_token = std::move(token);
        m_lease_until = std::to_string(now + lease_seconds);
        return *this;
    }

    ModelMessage& renew_lease(std::int64_t now, std::int64_t lease_seconds)
    {
        m_lease_until = std::to_string(now + lease_seconds);
        return *this;
    }

    ModelMessage& complete()
    {
        m_status = "done";
        m_lease_token.clear();
        m_lease_until.clear();
        return *this;
    }

    ModelMessage& retry(std::int64_t now, std::string_view error)
    {
        ++m_attempts;
        m_status = "pending";
        m_available_at = std::to_string(now + 5 * m_attempts);
        m_last_error = std::string{error};
        m_lease_token.clear();
        m_lease_until.clear();
        return *this;
    }

private:
    std::int64_t m_id{};
    std::string m_message_id{};
    std::string m_model{};
    std::string m_recipient_key_id{};
    std::string m_ciphertext{};
    std::string m_status{};
    std::string m_lease_token{};
    std::string m_lease_until{};
    std::string m_available_at{};
    std::string m_last_error{};
    std::int64_t m_attempts{};
    std::string m_created_at{};

public:
    static constexpr auto model_member = &ModelMessage::m_model;
};

class ModelQueue final : public interfaces::mailbox::IModelQueue
{
public:
    explicit ModelQueue(core::db::Database& db) :
        m_db{db}
    {
        if (m_db.is_open()) {
            m_db.register_table(core::db::reflect::EntityMeta<ModelMessage>::table);
        }
    }

    void append(interfaces::mailbox::Envelope envelope) override
    {
        (void)ModelMessage{envelope}.insert(m_db);
    }

    [[nodiscard]] std::vector<interfaces::mailbox::LeasedMessage> claim(
        std::string_view model,
        std::string_view worker_id,
        std::size_t limit,
        std::int64_t lease_seconds
    ) override
    {
        auto query = m_db.query<ModelMessage>();
        query.where<ModelMessage::model_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(model)
        );

        const std::int64_t now = now_value();
        std::vector<interfaces::mailbox::LeasedMessage> result;
        for (auto row: m_db.collect<ModelMessage>(query.spec())) {
            if (row.status() != "pending") {
                continue;
            }
            const std::string token = std::format("{}:{}", worker_id, now + m_lease_seq++);
            row.lease(token, now, lease_seconds);
            (void)row.update(m_db);
            result.push_back(
                interfaces::mailbox::LeasedMessage{
                    .id = row.id(),
                    .envelope = row.envelope(),
                    .lease_token = token,
                }
            );
            if (result.size() >= limit) {
                break;
            }
        }
        return result;
    }

    bool ack(std::int64_t id, std::string_view lease_token) override
    {
        return finish(id, lease_token, true, {});
    }

    bool nack(std::int64_t id, std::string_view lease_token, std::string_view error) override
    {
        return finish(id, lease_token, false, error);
    }

    bool renew(std::int64_t id, std::string_view lease_token, std::int64_t lease_seconds) override
    {
        auto row = m_db.find<ModelMessage>(core::db::to_db_value(id));
        if (!row || row->lease_token() != lease_token) {
            return false;
        }
        (void)row->renew_lease(now_value(), lease_seconds).update(m_db);
        return true;
    }

private:
    bool finish(std::int64_t id, std::string_view token, bool success, std::string_view error)
    {
        auto row = m_db.find<ModelMessage>(core::db::to_db_value(id));
        if (!row || row->lease_token() != token) {
            return false;
        }
        if (success) {
            (void)row->complete().update(m_db);
        } else {
            (void)row->retry(now_value(), error).update(m_db);
        }
        return true;
    }

    static std::int64_t now_value()
    {
        return std::chrono::duration_cast<std::chrono::seconds>(
                   std::chrono::system_clock::now().time_since_epoch()
        )
            .count();
    }

    core::db::Database& m_db;
    std::int64_t m_lease_seq{1};
};

} // namespace mailbox
