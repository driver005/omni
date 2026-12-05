export module core_behavior:bulk_delete_handler;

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
import :hooks;
import :concurrency;
import :scope;
import :outbox_emitter;
import :cache;
import :audit_log;
import :encryption;

export namespace core::behavior {

/** @brief DELETE /table: bulk soft delete. */
template<class T, class Rules, class Hooks>
class BulkDeleteHandler
{
public:
    BulkDeleteHandler(
        core::db::Database& db,
        bool allow_bulk,
        Rules rules,
        Hooks hooks,
        RestOptions options
    ) :
        m_db{db},
        m_allow_bulk{allow_bulk},
        m_rules{std::move(rules)},
        m_hooks{std::move(hooks)},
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
                "bulk deletes are disabled for this resource",
                std::move(send)
            );
            return;
        }
        const RestPath path{request.get_path()};
        const auto ctx = m_options.resolve_context
                             ? m_options.resolve_context(request)
                             : core::model::RuleContext{};
        const auto principal = m_options.resolve_principal
                                   ? m_options.resolve_principal(request)
                                   : interfaces::auth::Principal{};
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
        if (m_options.row_scope) {
            const auto scope = m_options.row_scope(request, principal);
            if (!scope) {
                fail(
                    response,
                    interfaces::io::types::Status::FORBIDDEN,
                    "TENANT_SCOPE",
                    "request is outside the allowed tenant scope",
                    std::move(send)
                );
                return;
            }
            predicates->filters.push_back(*scope);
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
        auto transaction = m_db.transaction();
        HookContext hook_context{request, ctx, m_options.services, principal, &transaction};
        for (const auto& row: *rows) {
            if (m_hooks.before_delete) {
                m_hooks.before_delete(hook_context, row);
            }
            if (!guard.can_remove(ctx, row)) {
                fail(
                    response,
                    interfaces::io::types::Status::FORBIDDEN,
                    "PERMISSION_DENIED",
                    "permission denied",
                    std::move(send)
                );
                return;
            }
        }
        RestSerializer<T> serializer;
        std::vector<T> deleted;
        for (auto& row: *rows) {
            row.remove(m_db);
            T response_row = row;
            FieldCipher<T>{m_model, m_options.field_cipher}.decrypt(response_row);
            OutboxEmitter<T>{m_options.outbox, m_model}.emit("deleted", response_row);
            if (m_options.audit != nullptr) {
                m_options.audit->record(
                    "deleted",
                    core::db::reflect::EntityMeta<T>::table,
                    m_model.pk_string(response_row),
                    principal.id,
                    serializer.to_json(response_row)
                );
            }
            if (m_options.cache_reads) {
                BehaviorCache<T>{m_options.services.cache(), m_options.cache_ttl}.erase(
                    BehaviorCache<T>::key(
                        core::db::reflect::EntityMeta<T>::table,
                        m_model.pk_string(row)
                    )
                );
            }
            if (m_hooks.after_delete) {
                m_hooks.after_delete(hook_context, response_row);
            }
            if (path.prefers_representation(request.find_header("prefer"))) {
                deleted.push_back(response_row);
            }
        }
        transaction.commit();
        if (path.prefers_representation(request.find_header("prefer"))) {
            serializer.send_many(response, deleted, {}, std::move(send));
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
    Hooks m_hooks{};
    RestOptions m_options;
    RestModel<T> m_model{};
};

} // namespace core::behavior
