export module mailbox:responses;

import std;
import core_database;
import core_model;
import core_serde;
import interfaces;

export namespace mailbox {

/** @brief One sealed worker response waiting for its client. */
class ResponseMessage : public core::model::Serializer<ResponseMessage>
{
public:
    ResponseMessage() = default;

    explicit ResponseMessage(const interfaces::mailbox::ResponseEnvelope& envelope) :
        m_response_id{envelope.response_id},
        m_model{envelope.model},
        m_client_key_id{envelope.client_key_id},
        m_ciphertext{envelope.ciphertext},
        m_status{"pending"},
        m_created_at{envelope.created_at}
    {
    }

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"id", &ResponseMessage::m_id, serde::FieldOptions::init().pk()>{},
            serde::FieldMeta<
                "response_id",
                &ResponseMessage::m_response_id,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<"model", &ResponseMessage::m_model, serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "client_key_id",
                &ResponseMessage::m_client_key_id,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "ciphertext",
                &ResponseMessage::m_ciphertext,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<"status", &ResponseMessage::m_status, serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "created_at",
                &ResponseMessage::m_created_at,
                serde::FieldOptions::init()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "response_messages";
    }

    [[nodiscard]] interfaces::mailbox::ResponseEnvelope envelope() const
    {
        return interfaces::mailbox::ResponseEnvelope{
            .response_id = m_response_id,
            .model = m_model,
            .client_key_id = m_client_key_id,
            .ciphertext = m_ciphertext,
            .created_at = m_created_at,
        };
    }

    [[nodiscard]] std::string_view status() const noexcept
    {
        return m_status;
    }

    ResponseMessage& mark_done()
    {
        m_status = "done";
        return *this;
    }

private:
    std::int64_t m_id{};
    std::string m_response_id{};
    std::string m_model{};
    std::string m_client_key_id{};
    std::string m_ciphertext{};
    std::string m_status{};
    std::string m_created_at{};

public:
    static constexpr auto response_id_member = &ResponseMessage::m_response_id;
    static constexpr auto client_key_id_member = &ResponseMessage::m_client_key_id;
    static constexpr auto status_member = &ResponseMessage::m_status;
};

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
        (void)ResponseMessage{envelope}.insert(m_db);
    }

    [[nodiscard]] std::vector<interfaces::mailbox::ResponseEnvelope>
    take(std::string_view client_key_id, std::size_t limit) override
    {
        auto query = m_db.query<ResponseMessage>();
        query.where<ResponseMessage::client_key_id_member>(
                 core::db::Compare::EQ,
                 core::db::to_db_value(client_key_id)
             )
            .where<ResponseMessage::status_member>(
                core::db::Compare::EQ,
                core::db::to_db_value("pending")
            )
            .limit(limit);

        std::vector<interfaces::mailbox::ResponseEnvelope> result;
        for (const auto& row: m_db.collect<ResponseMessage>(query.spec())) {
            result.push_back(row.envelope());
        }
        return result;
    }

    bool ack(std::string_view response_id) override
    {
        auto existing = m_db.find_first_by<ResponseMessage, ResponseMessage::response_id_member>(
            core::db::Compare::EQ,
            core::db::to_db_value(response_id)
        );
        if (!existing) {
            return false;
        }
        (void)existing->mark_done().update(m_db);
        return true;
    }

private:
    core::db::Database& m_db;
};

} // namespace mailbox
