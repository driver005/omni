export module core_behavior:read_handler;

import std;
import interfaces;
import core_database;
import :rest_types;
import :path;
import :error;
import :model;
import :serializer;

export namespace core::behavior {

/** @brief GET /table/:id: read one row. */
template<class T>
class ReadHandler
{
public:
    explicit ReadHandler(core::db::Database& db) :
        m_db{db}
    {
    }

    void handle(
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    ) const
    {
        const RestPath path{request.get_path()};
        auto key = m_model.pk_value(path.id());
        if (!key) {
            fail(
                response,
                interfaces::io::types::Status::BAD_REQUEST,
                "PGRST102",
                key.error(),
                std::move(send)
            );
            return;
        }
        auto found = m_db.find<T>(*key);
        if (!found || m_model.is_deleted(*found)) {
            fail(
                response,
                interfaces::io::types::Status::NOT_FOUND,
                "PGRST116",
                "no rows returned",
                std::move(send)
            );
            return;
        }
        RestSerializer<T>{}.send_one(
            response,
            *found,
            interfaces::io::types::Status::OK,
            serde::WireOp::read,
            {},
            std::move(send)
        );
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
    RestModel<T> m_model{};
};

} // namespace core::behavior
