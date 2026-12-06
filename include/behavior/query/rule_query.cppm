module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>

export module behavior:rule_query;

import std;
import core_serde;
import core_model;
import :rest_types;
import :model;

export namespace behavior {

/** @brief Proves that a list query satisfies the rules list expression. */
template<class T, class Rules>
class RuleQuery
{
private:
    template<class V>
    class Inner
    {
        public:
        using type = V;
    };

    template<class V>
    class Inner<std::optional<V>>
    {
        public:
        using type = V;
    };

public:
    RuleQuery(
        const RestModel<T>& model,
        const Rules& rules,
        std::vector<core::model::RuleFact> facts,
        std::function<std::optional<core::model::RuleFact>(std::string_view, std::string_view)>
            lookup = {},
        core::model::RuleSolverOptions options = {},
        std::shared_ptr<core::model::RuleProofCache> cache = {},
        std::function<std::vector<core::model::RuleFact>(
            const std::vector<std::pair<std::string, std::string>>&
        )> batch_lookup = {}
    ) :
        m_model{model},
        m_rules{rules},
        m_facts{std::move(facts)},
        m_lookup{std::move(lookup)},
        m_options{options},
        m_cache{std::move(cache)},
        m_batch_lookup{std::move(batch_lookup)}
    {
    }

    [[nodiscard]] core::model::RuleDecision decide_list(
        const RestQuery& query,
        const core::model::RuleContext& ctx
    ) const
    {
        if (!m_rules.has_list_expr()) {
            return {core::model::RuleResult::unknown, "no list expression configured"};
        }
        core::model::RuleExprBuilder builder;
        auto query_expr = expression(query, builder);
        if (!query_expr) {
            return {core::model::RuleResult::unknown, "query contains unsupported filters"};
        }
        auto rules = m_rules.list_exprs(ctx);
        if (rules.empty()) {
            return {core::model::RuleResult::unknown, "empty list rule"};
        }
        std::vector<core::model::RuleFact> facts = m_facts;
        if (m_batch_lookup) {
            core::model::RuleLookup lookup{m_batch_lookup, m_options.max_facts};
            auto fetched = lookup.collect(rules);
            facts.insert(
                facts.end(),
                std::make_move_iterator(fetched.begin()),
                std::make_move_iterator(fetched.end())
            );
        } else if (m_lookup) {
            core::model::RuleLookup lookup{m_lookup, m_options.max_facts};
            auto fetched = lookup.collect(rules);
            facts.insert(
                facts.end(),
                std::make_move_iterator(fetched.begin()),
                std::make_move_iterator(fetched.end())
            );
        }
        core::model::RuleExpr rule = rules.size() == 1
                                         ? std::move(rules.front())
                                         : builder.or_(std::move(rules));
        const std::string key = proof_key(*query_expr, rule, ctx, facts);
        if (m_cache && m_cache->contains(key)) {
            return {core::model::RuleResult::proved, "cached"};
        }
        core::model::RuleSolver<T> solver{m_options};
        const auto decision = solver.decide(*query_expr, rule, ctx, facts);
        if (m_cache && decision.result == core::model::RuleResult::proved) {
            m_cache->put(key);
        }
        return decision;
    }

    [[nodiscard]] bool allows_list(
        const RestQuery& query,
        const core::model::RuleContext& ctx
    ) const
    {
        return decide_list(query, ctx).result == core::model::RuleResult::proved;
    }

private:
    [[nodiscard]] std::optional<core::model::RuleExpr> expression(
        const RestQuery& query,
        core::model::RuleExprBuilder& builder
    ) const
    {
        std::vector<core::model::RuleExpr> top;
        for (const auto& filter: query.filters) {
            auto atom = filter_expr(filter, builder);
            if (!atom) {
                return std::nullopt;
            }
            top.push_back(std::move(*atom));
        }
        for (const auto& group: query.or_groups) {
            std::vector<core::model::RuleExpr> options;
            for (const auto& filter: group) {
                auto atom = filter_expr(filter, builder);
                if (!atom) {
                    return std::nullopt;
                }
                options.push_back(std::move(*atom));
            }
            top.push_back(builder.or_(std::move(options)));
        }
        if (top.empty()) {
            return builder.boolean(true);
        }
        return builder.and_(std::move(top));
    }

    [[nodiscard]] std::optional<core::model::RuleExpr> filter_expr(
        const RestFilter& filter,
        core::model::RuleExprBuilder& builder
    ) const
    {
        auto column = builder.column(filter.column);
        if (filter.op == "eq") {
            auto value = literal(filter.column, filter.value, builder);
            return value ? std::optional<core::model::RuleExpr>{builder.eq(column, *value)}
                         : std::nullopt;
        }
        if (filter.op == "neq") {
            auto value = literal(filter.column, filter.value, builder);
            return value ? std::optional<core::model::RuleExpr>{builder.ne(column, *value)}
                         : std::nullopt;
        }
        if (filter.op == "gt" || filter.op == "gte" || filter.op == "lt" ||
            filter.op == "lte") {
            auto value = literal(filter.column, filter.value, builder);
            if (!value) {
                return std::nullopt;
            }
            if (filter.op == "gt") {
                return builder.gt(column, *value);
            }
            if (filter.op == "gte") {
                return builder.ge(column, *value);
            }
            if (filter.op == "lt") {
                return builder.lt(column, *value);
            }
            return builder.le(column, *value);
        }
        if (filter.op == "like" || filter.op == "ilike") {
            return filter.op == "like" ? builder.like(column, filter.value)
                                       : builder.ilike(column, filter.value);
        }
        if (filter.op == "in") {
            auto values = list_literals(filter.column, filter.value, builder);
            if (!values) {
                return std::nullopt;
            }
            return builder.in(column, std::move(*values));
        }
        if (filter.op == "is") {
            if (filter.value == "null") {
                return builder.is_null(column);
            }
            if (filter.value == "true" || filter.value == "false") {
                return builder.eq(column, builder.boolean(filter.value == "true"));
            }
            if (filter.value == "not_null" || filter.value == "not-null") {
                return builder.is_not_null(column);
            }
            return std::nullopt;
        }
        return builder.unknown();
    }

    [[nodiscard]] std::string proof_key(
        const core::model::RuleExpr& query,
        const core::model::RuleExpr& rule,
        const core::model::RuleContext& ctx,
        const std::vector<core::model::RuleFact>& facts
    ) const
    {
        std::string key;
        key += std::to_string(m_options.timeout_ms) + ":" +
               std::to_string(m_options.nonlinear_timeout_ms) + ":" +
               std::to_string(m_options.max_nodes) + ":" +
               std::to_string(m_options.max_facts) + ":";
        append(key, query);
        key += "|";
        append(key, rule);
        key += "|" + ctx.auth.uid;
        for (const auto& [name, value]: ctx.auth.claims) {
            key += "|" + name + "=" + value;
        }
        key += "|";
        for (const auto& fact: facts) {
            key += fact.path + ":" + fact.field + ":" + fact.value + ":" +
                   (fact.exists ? "1" : "0") + ";";
        }
        return key;
    }

    void append(std::string& key, const core::model::RuleExpr& expr) const
    {
        key += std::to_string(static_cast<int>(expr.kind));
        key += "{";
        key += expr.text;
        key += ",";
        key += expr.field;
        key += ",";
        key += expr.boolean ? "1" : "0";
        key += ",";
        key += std::to_string(expr.integer);
        key += ",";
        key += std::to_string(expr.real);
        key += "(";
        for (const auto& child: expr.args) {
            append(key, child);
            key += ";";
        }
        key += ")}";
    }

    [[nodiscard]] std::optional<core::model::RuleExpr> literal(
        std::string_view column,
        std::string_view value,
        core::model::RuleExprBuilder& builder
    ) const
    {
        std::optional<core::model::RuleExpr> result;
        (void)m_model.with_field(
            column,
            [&](auto field)
            {
                using Fd = decltype(field);
                using V = typename Inner<typename Fd::ValueType>::type;
                if constexpr (std::same_as<V, std::string>) {
                    result = builder.string(std::string{value});
                } else if constexpr (std::same_as<V, bool>) {
                    result = builder.boolean(value == "true" || value == "1");
                } else if constexpr (std::is_integral_v<V>) {
                    V parsed{};
                    const auto status =
                        std::from_chars(value.data(), value.data() + value.size(), parsed);
                    if (status.ec == std::errc{}) {
                        result = builder.integer(static_cast<std::int64_t>(parsed));
                    }
                } else if constexpr (std::is_floating_point_v<V>) {
                    try {
                        result = builder.real(std::stod(std::string{value}));
                    } catch (...) {
                    }
                } else if constexpr (std::same_as<V, uuids::uuid>) {
                    result = builder.string(std::string{value});
                }
            }
        );
        return result;
    }

    [[nodiscard]] std::optional<std::vector<core::model::RuleExpr>> list_literals(
        std::string_view column,
        std::string_view raw,
        core::model::RuleExprBuilder& builder
    ) const
    {
        if (raw.size() >= 2 && raw.front() == '(' && raw.back() == ')') {
            raw = raw.substr(1, raw.size() - 2);
        }
        std::vector<core::model::RuleExpr> values;
        std::size_t start = 0;
        for (std::size_t i = 0; i <= raw.size(); ++i) {
            if (i != raw.size() && raw[i] != ',') {
                continue;
            }
            std::string item{raw.substr(start, i - start)};
            if (item.size() >= 2 && (item.front() == '"' || item.front() == '\'') &&
                item.back() == item.front()) {
                item = item.substr(1, item.size() - 2);
            }
            auto literal_value = literal(column, item, builder);
            if (!literal_value) {
                return std::nullopt;
            }
            values.push_back(std::move(*literal_value));
            start = i + 1;
        }
        return values;
    }

    const RestModel<T>& m_model;
    const Rules& m_rules;
    std::vector<core::model::RuleFact> m_facts;
    std::function<std::optional<core::model::RuleFact>(std::string_view, std::string_view)>
        m_lookup;
    core::model::RuleSolverOptions m_options{};
    std::shared_ptr<core::model::RuleProofCache> m_cache{};
    std::function<std::vector<core::model::RuleFact>(
        const std::vector<std::pair<std::string, std::string>>&
    )> m_batch_lookup{};
};

} // namespace behavior
