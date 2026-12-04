export module core_behavior:bulk_patch_handler;

import std;
import interfaces;
import core_database;
import core_model;
import :rest_types;
import :path;
import :error;
import :model;
import :serializer;
import :query_parser;
import :predicates;
import :collection;

export namespace core::behavior {

/** @brief PATCH /table: bulk partial update. */
template<class T, class Rules>
class BulkPatchHandler
{
public:
    BulkPatchHandler(
        core::db::Database& db,
        bool allow_bulk,
        Rules rules,
        RestOptions options
    ) :
        m_db{db},
        m_allow_bulk{allow_bulk},
        m_rules{std::move(rules)},
        m_options{std::move(options)}
    {
    }

    void handle(
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    ) const
    {
        if (!m_allow_bulk) {
            fail(
                response,
                interfaces::io::types::Status::METHOD_NOT_ALLOWED,
                "PGRST000",
                "bulk updates are disabled for this resource",
                std::move(send)
            );
            return;
        }
        const RestPath path{request.get_path()};
        const auto ctx = m_options.resolve_context
                             ? m_options.resolve_context(request)
                             : core::model::RuleContext{};
        core::model::RuleGuard<T> guard{m_rules};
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
        auto rows = collection.collect(*query, *predicates, true);
        if (!rows) {
            fail(
                response,
                interfaces::io::types::Status::BAD_REQUEST,
                "PGRST100",
                rows.error(),
                std::move(send)
            );
            return;
        }
        RestSerializer<T> serializer;
        const std::string body = request.body_as_string();
        std::vector<T> pending;
        pending.reserve(rows->size());
        for (const auto& row: *rows) {
            T next = row;
            auto patched = serializer.patch(next, body);
            if (!patched) {
                fail(
                    response,
                    interfaces::io::types::Status::BAD_REQUEST,
                    "PGRST102",
                    patched.error(),
                    std::move(send)
                );
                return;
            }
            if (!guard.can_update(ctx, row, next)) {
                fail(
                    response,
                    interfaces::io::types::Status::FORBIDDEN,
                    "PERMISSION_DENIED",
                    "permission denied",
                    std::move(send)
                );
                return;
            }
            pending.push_back(std::move(next));
        }
        std::vector<T> updated;
        for (auto& row: pending) {
            row.update(m_db);
            if (path.prefers_representation(request.find_header("prefer"))) {
                updated.push_back(row);
            }
        }
        if (path.prefers_representation(request.find_header("prefer"))) {
            serializer.send_many(response, updated, {}, std::move(send));
            return;
        }
        response.set_status(interfaces::io::types::Status::NO_CONTENT);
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
    bool m_allow_bulk{true};
    Rules m_rules;
    RestOptions m_options;
    RestModel<T> m_model{};
};

} // namespace core::behavior
