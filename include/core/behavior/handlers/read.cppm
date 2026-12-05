export module core_behavior:read_handler;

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
import :encryption;
import :concurrency;
import :scope;
import :cache;

export namespace core::behavior {

/** @brief GET /table/:id: read one row. */
template<class T, class Rules, class Hooks>
class ReadHandler
{
public:
    ReadHandler(core::db::Database& db, Rules rules, Hooks hooks, RestOptions options) :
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
        const std::string cache_key = BehaviorCache<T>::key(
            core::db::reflect::EntityMeta<T>::table,
            path.id()
        );
        if (m_options.cache_reads) {
            BehaviorCache<T> cache{m_options.services.cache(), m_options.cache_ttl};
            if (const auto cached = cache.get(cache_key)) {
                RestSerializer<T>{}.send_one(
                    response,
                    *cached,
                    interfaces::io::types::Status::OK,
                    serde::WireOp::read,
                    {},
                    std::move(send)
                );
                return;
            }
        }

        std::optional<T> found;
        if (m_options.row_scope) {
            const auto scope = m_options.row_scope(request, principal);
            if (scope) {
                found = ScopedFetcher<T>{m_db, m_model}.find(*key, *scope);
            }
        } else {
            found = m_db.find<T>(*key);
        }
        if (found && !guard.can_get(ctx, *found)) {
            fail(
                response,
                interfaces::io::types::Status::FORBIDDEN,
                "PERMISSION_DENIED",
                "permission denied",
                std::move(send)
            );
            return;
        }
        if (found) {
            FieldCipher<T>{m_model, m_options.field_cipher}.decrypt(*found);
        }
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
        if (m_options.optimistic_concurrency && !m_options.version_field.empty()) {
            response.set_header(
                "ETag",
                EntityVersion<T>{m_model, m_options.version_field}.etag(*found)
            );
        }

        HookContext hook_context{request, ctx, m_options.services, principal};
        if (m_hooks.after_read) {
            m_hooks.after_read(hook_context, *found);
        }
        if (m_options.cache_reads) {
            BehaviorCache<T>{m_options.services.cache(), m_options.cache_ttl}.put(
                cache_key,
                *found
            );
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
    Rules m_rules;
    Hooks m_hooks{};
    RestOptions m_options;
    RestModel<T> m_model{};
};

} // namespace core::behavior
