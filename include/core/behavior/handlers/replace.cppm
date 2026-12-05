export module core_behavior:replace_handler;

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

/** @brief PUT /table/:id: replace one row. */
template<class T, class Rules, class Hooks>
class ReplaceHandler
{
public:
    ReplaceHandler(core::db::Database& db, Rules rules, Hooks hooks, RestOptions options) :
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
        auto assigned = m_model.assign_pk(*parsed, path.id());
        if (!assigned) {
            fail(
                response,
                interfaces::io::types::Status::BAD_REQUEST,
                "PGRST102",
                assigned.error(),
                std::move(send)
            );
            return;
        }
        auto key = m_model.pk_value(path.id());
        std::optional<T> existing;
        if (key) {
            if (m_options.row_scope) {
                const auto scope = m_options.row_scope(request, principal);
                if (scope) {
                    existing = ScopedFetcher<T>{m_db, m_model}.find(*key, *scope);
                }
            } else {
                existing = m_db.find<T>(*key);
            }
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

        auto transaction = m_db.transaction();
        HookContext hook_context{request, ctx, m_options.services, principal, &transaction};

        FieldCipher<T>{m_model, m_options.field_cipher}.encrypt(*parsed);
        if (m_hooks.before_update) {
            m_hooks.before_update(hook_context, *existing, *parsed);
        }

        if (!guard.can_update(ctx, *existing, *parsed)) {
            fail(
                response,
                interfaces::io::types::Status::FORBIDDEN,
                "PERMISSION_DENIED",
                "permission denied",
                std::move(send)
            );
            return;
        }

        parsed->update(m_db);
        T response_row = *parsed;
        FieldCipher<T>{m_model, m_options.field_cipher}.decrypt(response_row);
        OutboxEmitter<T>{m_options.outbox, m_model}.emit("updated", response_row);
        if (m_options.audit != nullptr) {
            m_options.audit->record(
                "updated",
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
                    m_model.pk_string(*parsed)
                )
            );
        }
        if (m_hooks.after_update) {
            m_hooks.after_update(hook_context, *existing, response_row);
        }
        transaction.commit();
        if (path.prefers_representation(request.find_header("prefer"))) {
            serializer.send_one(
                response,
                response_row,
                interfaces::io::types::Status::OK,
                serde::WireOp::update,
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
