export module core_behavior:delete_handler;

import std;
import interfaces;
import core_database;
import core_model;
import :rest_types;
import :path;
import :error;
import :model;
import :serializer;
import :hooks;
import :concurrency;
import :scope;
import :outbox_emitter;
import :cache;
import :audit_log;
import :encryption;

export namespace core::behavior {

/** @brief DELETE /table/:id: soft-delete one row. */
template<class T, class Rules, class Hooks>
class DeleteHandler
{
public:
    DeleteHandler(core::db::Database& db, Rules rules, Hooks hooks, RestOptions options) :
        m_db{db},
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
        const RestPath path{request.get_path()};
        const auto ctx = m_options.resolve_context
                             ? m_options.resolve_context(request)
                             : core::model::RuleContext{};
        const auto principal = m_options.resolve_principal
                                   ? m_options.resolve_principal(request)
                                   : interfaces::auth::Principal{};
        core::model::RuleGuard<T> guard{m_rules};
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
        std::optional<T> existing;
        if (m_options.row_scope) {
            const auto scope = m_options.row_scope(request, principal);
            if (scope) {
                existing = ScopedFetcher<T>{m_db, m_model}.find(*key, *scope);
            }
        } else {
            existing = m_db.find<T>(*key);
        }
        if (!existing || m_model.is_deleted(*existing)) {
            fail(
                response,
                interfaces::io::types::Status::NOT_FOUND,
                "PGRST116",
                "no rows returned",
                std::move(send)
            );
            return;
        }
        if (m_options.optimistic_concurrency && !m_options.version_field.empty()) {
            const auto if_match = request.find_header("if-match");
            if (!if_match.empty() &&
                !EntityVersion<T>{m_model, m_options.version_field}.matches(*existing, if_match)) {
                fail(
                    response,
                    interfaces::io::types::Status::PRECONDITION_FAILED,
                    "STALE_VERSION",
                    "precondition failed",
                    std::move(send)
                );
                return;
            }
        }

        T response_row = *existing;
        FieldCipher<T>{m_model, m_options.field_cipher}.decrypt(response_row);

        auto transaction = m_db.transaction();
        HookContext hook_context{request, ctx, m_options.services, principal, &transaction};

        if (m_hooks.before_delete) {
            m_hooks.before_delete(hook_context, *existing);
        }

        if (!guard.can_remove(ctx, *existing)) {
            fail(
                response,
                interfaces::io::types::Status::FORBIDDEN,
                "PERMISSION_DENIED",
                "permission denied",
                std::move(send)
            );
            return;
        }

        existing->remove(m_db);
        OutboxEmitter<T>{m_options.outbox, m_model}.emit("deleted", response_row);
        if (m_options.audit != nullptr) {
            m_options.audit->record(
                "deleted",
                core::db::reflect::EntityMeta<T>::table,
                m_model.pk_string(response_row),
                principal.id,
                RestSerializer<T>{}.to_json(response_row)
            );
        }
        if (m_options.cache_reads) {
            BehaviorCache<T>{m_options.services.cache(), m_options.cache_ttl}.erase(
                BehaviorCache<T>::key(
                    core::db::reflect::EntityMeta<T>::table,
                    m_model.pk_string(*existing)
                )
            );
        }
        if (m_hooks.after_delete) {
            m_hooks.after_delete(hook_context, response_row);
        }
        transaction.commit();
        if (path.prefers_representation(request.find_header("prefer"))) {
            RestSerializer<T>{}.send_one(
                response,
                response_row,
                interfaces::io::types::Status::OK,
                serde::WireOp::del,
                {},
                std::move(send)
            );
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
    Rules m_rules;
    Hooks m_hooks{};
    RestOptions m_options;
    RestModel<T> m_model{};
};

} // namespace core::behavior
