export module core_mailbox:queue;

import std;
import core_database;
import interfaces;

export namespace core::mailbox {

struct ModelMessage
{
    std::int64_t id{};
    std::string message_id{};
    std::string model{};
    std::string recipient_key_id{};
    std::string ciphertext{};
    std::string status{};
    std::string lease_token{};
    std::string lease_until{};
    std::string available_at{};
    std::string last_error{};
    std::int64_t attempts{};
    std::string created_at{};
};

consteval auto core_db_reflect_meta(ModelMessage*)
{
    return std::make_tuple(
        std::string_view{"model_messages"},
        std::tuple{
            core::db::reflect::Field<"id", &ModelMessage::id, core::db::ColumnType::BIGINT, core::db::FieldFlags::PRIMARY_KEY>{},
            core::db::reflect::Field<"message_id", &ModelMessage::message_id, core::db::ColumnType::TEXT, core::db::FieldFlags::UNIQUE>{},
            core::db::reflect::Field<"model", &ModelMessage::model, core::db::ColumnType::TEXT, core::db::FieldFlags::NOT_NULL>{},
            core::db::reflect::Field<"recipient_key_id", &ModelMessage::recipient_key_id, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"ciphertext", &ModelMessage::ciphertext, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"status", &ModelMessage::status, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"lease_token", &ModelMessage::lease_token, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"lease_until", &ModelMessage::lease_until, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"available_at", &ModelMessage::available_at, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"last_error", &ModelMessage::last_error, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"attempts", &ModelMessage::attempts, core::db::ColumnType::BIGINT>{},
            core::db::reflect::Field<"created_at", &ModelMessage::created_at, core::db::ColumnType::TEXT>{},
        }
    );
}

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
        ModelMessage row;
        row.message_id = envelope.message_id;
        row.model = envelope.model;
        row.recipient_key_id = envelope.recipient_key_id;
        row.ciphertext = envelope.ciphertext;
        row.status = "pending";
        row.available_at = now_text();
        row.created_at = now_text();
        (void)m_db.insert(row);
    }

    [[nodiscard]] std::vector<interfaces::mailbox::LeasedMessage> claim(
        std::string_view model,
        std::string_view worker_id,
        std::size_t limit,
        std::int64_t lease_seconds
    ) override
    {
        const std::int64_t now = now_value();
        std::vector<interfaces::mailbox::LeasedMessage> result;
        for (ModelMessage row: m_db.all<ModelMessage>()) {
            if (row.model != model || row.status != "pending") {
                continue;
            }
            if (!row.lease_until.empty() && value_of(row.lease_until) > now) {
                continue;
            }
            const std::string token = std::format("{}:{}", worker_id, now + m_lease_seq++);
            row.status = "leased";
            row.lease_token = token;
            row.lease_until = std::to_string(now + lease_seconds);
            update(row);
            result.push_back(interfaces::mailbox::LeasedMessage{
                .id = row.id,
                .envelope = interfaces::mailbox::Envelope{
                    .message_id = row.message_id,
                    .model = row.model,
                    .recipient_key_id = row.recipient_key_id,
                    .ciphertext = row.ciphertext,
                    .created_at = row.created_at,
                },
                .lease_token = token,
            });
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
        for (ModelMessage row: m_db.all<ModelMessage>()) {
            if (row.id != id || row.lease_token != lease_token) {
                continue;
            }
            row.lease_until = std::to_string(now_value() + lease_seconds);
            update(row);
            return true;
        }
        return false;
    }

private:
    bool finish(std::int64_t id, std::string_view token, bool success, std::string_view error)
    {
        for (ModelMessage row: m_db.all<ModelMessage>()) {
            if (row.id != id || row.lease_token != token) {
                continue;
            }
            if (success) {
                row.status = "done";
            } else {
                ++row.attempts;
                row.status = "pending";
                row.available_at = std::to_string(now_value() + 5 * row.attempts);
                row.last_error = error;
            }
            row.lease_token.clear();
            row.lease_until.clear();
            update(row);
            return true;
        }
        return false;
    }

    static std::int64_t now_value()
    {
        return std::chrono::duration_cast<std::chrono::seconds>(
                   std::chrono::system_clock::now().time_since_epoch()
        )
            .count();
    }

    static std::string now_text()
    {
        return std::to_string(now_value());
    }

    static std::int64_t value_of(const std::string& text)
    {
        try {
            return text.empty() ? 0 : std::stoll(text);
        } catch (...) {
            return 0;
        }
    }

    void update(const ModelMessage& row)
    {
        m_db.update_where<ModelMessage, &ModelMessage::id>(
            row,
            core::db::Compare::EQ,
            core::db::to_db_value(row.id)
        );
    }

    core::db::Database& m_db;
    std::int64_t m_lease_seq{1};
};

} // namespace core::mailbox
