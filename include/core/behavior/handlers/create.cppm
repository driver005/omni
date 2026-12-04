export module core_behavior:create_handler;

import std;
import interfaces;
import core_database;
import :rest_types;
import :path;
import :error;
import :model;
import :serializer;

export namespace core::behavior {

/** @brief POST /table: insert one row. */
template<class T>
class CreateHandler
{
public:
    CreateHandler(core::db::Database& db, std::string base) :
        m_db{db},
        m_base{std::move(base)}
    {
    }

    void handle(
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    ) const
    {
        RestSerializer<T> serializer;
        auto parsed = serializer.from_request(request);
        if (!parsed) {
            fail(
                response,
                interfaces::io::types::Status::BAD_REQUEST,
                "PGRST102",
                parsed.error(),
                std::move(send)
            );
            return;
        }

        const T saved = parsed->insert(m_db);
        response.set_header(
            interfaces::io::types::Token::LOCATION,
            m_base + "/" + m_model.pk_string(saved)
        );

        if (RestPath{request.get_path()}.prefers_representation(
                request.find_header("prefer")
            )) {
            serializer.send_one(
                response,
                saved,
                interfaces::io::types::Status::CREATED,
                serde::WireOp::create,
                {},
                std::move(send)
            );
            return;
        }

        response.set_status(interfaces::io::types::Status::CREATED);
        response.set_body(std::vector<std::byte>{});
        send();
    }

private:
    void fail(
        interfaces::io::IResponse& response,
        interfaces::io::types::Status status,
        std::string_view code,
        std::string message,
        std::function<void()> send
    ) const
    {
        RestError{std::string{code}, std::move(message)}.write(
            response,
            status,
            std::move(send)
        );
    }

    core::db::Database& m_db;
    std::string m_base{};
    RestModel<T> m_model{};
};

} // namespace core::behavior
