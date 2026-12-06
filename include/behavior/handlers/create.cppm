export module behavior:create_handler;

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
import :outbox_emitter;
import :cache;
import :audit_log;
import :encryption;
import :idempotency;

export namespace behavior {

/** @brief POST /table: insert one row. */
template<class T, class Rules, class Hooks>
class CreateHandler
{
public:
    CreateHandler(
        core::db::Database& db,
        std::string base,
        Rules rules,
        Hooks hooks,
        RestOptions options
    ) :
        m_db{db},
        m_base{std::move(base)},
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
        const auto ctx = m_options.resolve_context
                             ? m_options.resolve_context(request)
                             : core::model::RuleContext{};
        const auto principal = m_options.resolve_principal
                                   ? m_options.resolve_principal(request)
                                   : interfaces::auth::Principal{};
        core::model::RuleGuard<T> guard{m_rules};
        RestSerializer<T> serializer;
        const std::string idempotency_key =
            m_options.idempotency_header.empty()
                ? std::string{}
                : std::string{request.find_header(m_options.idempotency_header)};
        const std::string request_hash =
            IdempotencyCache::hash(request.body_as_string());
        if (!idempotency_key.empty() && m_options.services.cache() != nullptr) {
            const IdempotencyCache idempotency{
                m_options.services.cache(),
                m_options.idempotency_ttl,
            };
            const auto cached = idempotency.lookup(
                IdempotencyCache::key(idempotency_key),
                request_hash
            );
            if (cached) {
                if (cached->empty()) {
                    fail(
                        response,
                        interfaces::io::types::Status::CONFLICT,
                        "IDEMPOTENCY_CONFLICT",
                        "idempotency key reused with a different body",
                        std::move(send)
                    );
                    return;
                }
                response.set_status(interfaces::io::types::Status::CREATED);
                response.set_body(std::vector<std::byte>{
                    reinterpret_cast<const std::byte*>(cached->data()),
                    reinterpret_cast<const std::byte*>(cached->data() + cached->size()),
                });
                send();
                return;
            }
        }
        auto parsed = serializer.from_request(request);
        if (parsed) {
            FieldCipher<T>{m_model, m_options.field_cipher}.encrypt(*parsed);
        }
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

        auto transaction = m_db.transaction();
        HookContext hook_context{request, ctx, m_options.services, principal, &transaction};

        if (m_hooks.before_create) {
            m_hooks.before_create(hook_context, *parsed);
        }

        if (!guard.can_create(ctx, *parsed)) {
            fail(
                response,
                interfaces::io::types::Status::FORBIDDEN,
                "PERMISSION_DENIED",
                "permission denied",
                std::move(send)
            );
            return;
        }

        const T saved = parsed->insert(m_db);
        T response_row = saved;
        FieldCipher<T>{m_model, m_options.field_cipher}.decrypt(response_row);
        OutboxEmitter<T>{m_options.outbox, m_model}.emit("created", response_row);
        if (m_options.audit != nullptr) {
            m_options.audit->record(
                "created",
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
                    m_model.pk_string(response_row)
                )
            );
        }
        if (m_hooks.after_create) {
            m_hooks.after_create(hook_context, response_row);
        }
        transaction.commit();
        if (!idempotency_key.empty() && m_options.services.cache() != nullptr) {
            IdempotencyCache{m_options.services.cache(), m_options.idempotency_ttl}.store(
                IdempotencyCache::key(idempotency_key),
                request_hash,
                serializer.to_json(response_row)
            );
        }
        response.set_header(
            interfaces::io::types::Token::LOCATION,
            m_base + "/" + m_model.pk_string(response_row)
        );

        if (m_options.default_representation ||
            RestPath{request.get_path()}.prefers_representation(
                request.find_header("prefer")
            )) {
            serializer.send_one(
                response,
                response_row,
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
    Rules m_rules;
    Hooks m_hooks{};
    RestOptions m_options;
    RestModel<T> m_model{};
};

} // namespace behavior
