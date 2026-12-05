export module core_mailbox:responses;

import std;
import core_database;
import interfaces;

export namespace core::mailbox {

struct ResponseMessage
{
    std::int64_t id{};
    std::string response_id{};
    std::string model{};
    std::string client_key_id{};
    std::string ciphertext{};
    std::string status{};
    std::string created_at{};
};

consteval auto core_db_reflect_meta(ResponseMessage*)
{
    return std::make_tuple(
        std::string_view{"response_messages"},
        std::tuple{
            core::db::reflect::Field<"id", &ResponseMessage::id, core::db::ColumnType::BIGINT, core::db::FieldFlags::PRIMARY_KEY>{},
            core::db::reflect::Field<"response_id", &ResponseMessage::response_id, core::db::ColumnType::TEXT, core::db::FieldFlags::UNIQUE>{},
            core::db::reflect::Field<"model", &ResponseMessage::model, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"client_key_id", &ResponseMessage::client_key_id, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"ciphertext", &ResponseMessage::ciphertext, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"status", &ResponseMessage::status, core::db::ColumnType::TEXT>{},
            core::db::reflect::Field<"created_at", &ResponseMessage::created_at, core::db::ColumnType::TEXT>{},
        }
    );
}

class ResponseInbox final : public interfaces::mailbox::IResponseInbox
{
public:
    explicit ResponseInbox(core::db::Database& db) :
        m_db{db}
    {
        if (m_db.is_open()) {
            m_db.register_table(core::db::reflect::EntityMeta<ResponseMessage>::table);
        }
    }

    void append(interfaces::mailbox::ResponseEnvelope envelope) override
    {
        ResponseMessage row;
        row.response_id = envelope.response_id;
        row.model = envelope.model;
        row.client_key_id = envelope.client_key_id;
        row.ciphertext = envelope.ciphertext;
        row.status = "pending";
        row.created_at = envelope.created_at;
        (void)m_db.insert(row);
    }

    [[nodiscard]] std::vector<interfaces::mailbox::ResponseEnvelope>
    take(std::string_view client_key_id, std::size_t limit) override
    {
        std::vector<interfaces::mailbox::ResponseEnvelope> result;
        for (const ResponseMessage& row: m_db.all<ResponseMessage>()) {
            if (row.client_key_id != client_key_id || row.status != "pending") {
                continue;
            }
            result.push_back(interfaces::mailbox::ResponseEnvelope{
                .response_id = row.response_id,
                .model = row.model,
                .client_key_id = row.client_key_id,
                .ciphertext = row.ciphertext,
                .created_at = row.created_at,
            });
            if (result.size() >= limit) {
                break;
            }
        }
        return result;
    }

    bool ack(std::string_view response_id) override
    {
        for (ResponseMessage row: m_db.all<ResponseMessage>()) {
            if (row.response_id != response_id) {
                continue;
            }
            row.status = "done";
            m_db.update_where<ResponseMessage, &ResponseMessage::id>(
                row,
                core::db::Compare::EQ,
                core::db::to_db_value(row.id)
            );
            return true;
        }
        return false;
    }

private:
    core::db::Database& m_db;
};

} // namespace core::mailbox
