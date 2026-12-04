export module core_behavior:list_handler;

import std;
import interfaces;
import core_database;
import :rest_types;
import :model;
import :path;
import :error;
import :query_parser;
import :predicates;
import :collection;
import :serializer;

export namespace core::behavior {

/** @brief GET /table: PostgREST list with filters, paging and content range. */
template<class T>
class ListHandler
{
public:
    explicit ListHandler(core::db::Database& db) :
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
        auto query = RestQueryParser{}.parse(path.target());
        if (!query) {
            fail(
                response,
                interfaces::io::types::Status::BAD_REQUEST,
                "PGRST100",
                query.error(),
                std::move(send)
            );
            return;
        }

        const auto range_header = request.find_header(interfaces::io::types::Token::RANGE);
        if (!range_header.empty()) {
            auto range = path.range(range_header);
            if (!range) {
                fail(
                    response,
                    interfaces::io::types::Status::BAD_REQUEST,
                    "PGRST103",
                    "invalid Range header",
                    std::move(send)
                );
                return;
            }
            query->offset = range->first;
            query->limit = range->second - range->first + 1;
        }

        auto predicates = RestPredicates<T>{m_model, *query}.build();
        if (!predicates) {
            fail(
                response,
                interfaces::io::types::Status::BAD_REQUEST,
                "PGRST100",
                predicates.error(),
                std::move(send)
            );
            return;
        }

        RestCollection<T> collection{m_db, m_model};
        auto rows_result = collection.collect(*query, *predicates, true);
        if (!rows_result) {
            fail(
                response,
                interfaces::io::types::Status::BAD_REQUEST,
                "PGRST204",
                rows_result.error(),
                std::move(send)
            );
            return;
        }
        const std::vector<T>& rows = *rows_result;

        std::size_t total = rows.size();
        if (path.prefers_count(request.find_header("prefer"))) {
            auto counted = collection.collect(*query, *predicates, false);
            if (counted) {
                total = counted->size();
            }
        }

        const std::size_t offset = query->offset.value_or(0);
        const std::size_t end = rows.empty() ? 0 : offset + rows.size() - 1;
        response.set_header(
            interfaces::io::types::Token::CONTENT_RANGE,
            rows.empty() ? std::format("*/{}", total)
                         : std::format("{}-{}/{}", offset, end, total)
        );

        std::vector<std::string_view> selected;
        selected.reserve(query->select.size());
        for (const auto& column: query->select) {
            selected.push_back(column);
        }

        RestSerializer<T> serializer;
        if (path.wants_single_object(request.get_accept())) {
            if (rows.size() != 1) {
                fail(
                    response,
                    interfaces::io::types::Status::NOT_ACCEPTABLE,
                    "PGRST116",
                    "JSON object requested, multiple (or no) rows returned",
                    std::move(send)
                );
                return;
            }
            serializer.send_one(
                response,
                rows.front(),
                interfaces::io::types::Status::OK,
                serde::WireOp::list,
                selected,
                std::move(send)
            );
            return;
        }

        serializer.send_many(response, rows, selected, std::move(send));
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
