export module core_behavior:list_handler;

import std;
import interfaces;
import core_database;
import core_model;
import :rest_types;
import :model;
import :path;
import :error;
import :query_parser;
import :predicates;
import :rule_query;
import :collection;
import :serializer;
import :hooks;
import :encryption;
import :concurrency;
import :scope;

export namespace core::behavior {

/** @brief GET /table: PostgREST list with filters, paging and content range. */
template<class T, class Rules, class Hooks>
class ListHandler
{
public:
    ListHandler(core::db::Database& db, Rules rules, Hooks hooks, RestOptions options) :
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

        if (!query->cursor.empty()) {
            std::string cursor_column{
                m_options.cursor_field.empty()
                    ? std::string{m_model.pk_name()}
                    : std::string{m_options.cursor_field}
            };
            bool descending = false;
            for (const auto& ordering: query->order) {
                if (ordering.column == cursor_column) {
                    descending = ordering.direction == core::db::SortOrder::DESC;
                    break;
                }
            }
            query->filters.push_back(
                RestFilter{cursor_column, descending ? "lt" : "gt", query->cursor}
            );
            query->offset.reset();
        }

        const bool proofed = m_rules.has_list_expr();
        if (proofed) {
            std::vector<core::model::RuleFact> facts;
            if (m_options.resolve_facts) {
                facts = m_options.resolve_facts(request, ctx);
            }
            RuleQuery<T, Rules> proof{
                m_model,
                m_rules,
                std::move(facts),
                m_options.lookup_fact,
                m_options.solver_options,
                m_options.proof_cache,
                m_options.lookup_facts,
            };
            const auto decision = proof.decide_list(*query, ctx);
            if (decision.result != core::model::RuleResult::proved) {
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
        std::vector<T> rows = std::move(*rows_result);
        for (T& row: rows) {
            FieldCipher<T>{m_model, m_options.field_cipher}.decrypt(row);
        }
        if (!query->cursor.empty()) {
            response.set_header(
                "X-Next-Cursor",
                rows.empty() ? std::string{} : m_model.pk_string(rows.back())
            );
        }
        if (!proofed) {
            rows.erase(
                std::remove_if(
                    rows.begin(),
                    rows.end(),
                    [&](const T& row)
                    {
                        return !guard.can_list(ctx, row);
                    }
                ),
                rows.end()
            );
        }

        HookContext hook_context{request, ctx, m_options.services, principal};
        if (m_hooks.after_list) {
            m_hooks.after_list(hook_context, rows);
        }

        std::size_t total = rows.size();
        if (path.prefers_count(request.find_header("prefer"))) {
            auto counted = collection.collect(*query, *predicates, false);
            if (counted) {
                total = proofed
                            ? counted->size()
                            : static_cast<std::size_t>(
                                  std::ranges::count_if(
                                      *counted,
                                      [&](const T& row)
                                      {
                                          return guard.can_list(ctx, row);
                                      }
                                  )
                              );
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
    Rules m_rules;
    Hooks m_hooks{};
    RestOptions m_options;
    RestModel<T> m_model{};
};

} // namespace core::behavior
