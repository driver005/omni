module;
#include <z3++.h>

export module core_model:rule_solver;

import std;
import core_serde;
import :rule_expr_types;
import :rule_types;
import :rule_solver_types;

export namespace core::model {

/** @brief Proves rule implication with Z3. Unknown or timeout means deny. */
template<class T>
class RuleSolver
{
public:
    explicit RuleSolver(RuleSolverOptions options = {}) :
        m_options{options},
        m_solver{m_ctx}
    {
        build_variables();
    }

    [[nodiscard]] RuleDecision decide(
        const RuleExpr& query,
        const RuleExpr& rule,
        const RuleContext& ctx,
        const std::vector<RuleFact>& facts
    )
    {
        if (node_count(query) + node_count(rule) > m_options.max_nodes) {
            return {RuleResult::unknown, "rule expression exceeds size limit"};
        }
        if (facts.size() > m_options.max_facts) {
            return {RuleResult::unknown, "too many rule facts"};
        }
        try {
            m_solver.reset();
            z3::params params{m_ctx};
            const bool nonlinear = contains_nonlinear(query) || contains_nonlinear(rule);
            params.set(
                "timeout",
                nonlinear ? m_options.nonlinear_timeout_ms : m_options.timeout_ms
            );
            m_solver.set(params);

            auto query_expr = encode(query, ctx);
            auto rule_expr = encode(rule, ctx);
            if (!query_expr || !rule_expr) {
                return {RuleResult::unknown, "unsupported rule expression"};
            }

            for (const auto& fact: facts) {
                if (fact.field.empty()) {
                    z3::expr exists = m_ctx.bool_const(("exists:" + fact.path).c_str());
                    m_solver.add(fact.exists ? exists : !exists);
                } else {
                    z3::expr value = m_ctx.string_const(
                        ("get:" + fact.path + ":" + fact.field).c_str()
                    );
                    m_solver.add(value == m_ctx.string_val(fact.value));
                }
            }

            m_solver.add(*query_expr);
            m_solver.add(!*rule_expr);
            const auto result = m_solver.check();
            if (result == z3::unsat) {
                return {RuleResult::proved, {}};
            }
            if (result == z3::sat) {
                return {RuleResult::disproved, "query does not imply rule"};
            }
            return {RuleResult::unknown, "solver returned unknown"};
        } catch (const z3::exception& error) {
            return {RuleResult::unknown, error.msg()};
        }
    }

    [[nodiscard]] bool implies(
        const RuleExpr& query,
        const RuleExpr& rule,
        const RuleContext& ctx,
        const std::vector<RuleFact>& facts
    )
    {
        return decide(query, rule, ctx, facts).result == RuleResult::proved;
    }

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

    [[nodiscard]] std::size_t node_count(const RuleExpr& expr) const
    {
        std::size_t count = 1;
        for (const auto& child: expr.args) {
            count += node_count(child);
        }
        return count;
    }

    [[nodiscard]] bool contains_nonlinear(const RuleExpr& expr) const
    {
        if ((expr.kind == RuleExpr::Kind::mul || expr.kind == RuleExpr::Kind::div) &&
            expr.args.size() == 2) {
            const bool left_literal = expr.args[0].args.empty() &&
                                      expr.args[0].kind != RuleExpr::Kind::column;
            const bool right_literal = expr.args[1].args.empty() &&
                                       expr.args[1].kind != RuleExpr::Kind::column;
            if (!left_literal || !right_literal) {
                return true;
            }
        }
        for (const auto& child: expr.args) {
            if (contains_nonlinear(child)) {
                return true;
            }
        }
        return false;
    }

    void build_variables()
    {
        std::apply(
            [&](auto... field)
            {
                (
                    [&]
                    {
                        using Fd = decltype(field);
                        const std::string name{Fd::name.string_view()};
                        using V = std::remove_cvref_t<typename Fd::ValueType>;
                        using U = typename Inner<V>::type;
                        const bool optional = !std::same_as<V, U>;
                        if constexpr (std::same_as<U, bool>) {
                            m_vars.emplace(name, m_ctx.bool_const(name.c_str()));
                        } else if constexpr (std::is_integral_v<U>) {
                            m_vars.emplace(name, m_ctx.int_const(name.c_str()));
                        } else if constexpr (std::is_floating_point_v<U>) {
                            m_vars.emplace(name, m_ctx.real_const(name.c_str()));
                        } else {
                            m_vars.emplace(name, m_ctx.string_const(name.c_str()));
                        }
                        if (optional) {
                            m_optional.emplace(name);
                            m_present.emplace(
                                name,
                                m_ctx.bool_const((name + "__present").c_str())
                            );
                        }
                    }(),
                    ...);
            },
            serde::Serializable<T>::fields()
        );
    }

    [[nodiscard]] bool is_optional(std::string_view name) const
    {
        return m_optional.contains(std::string{name});
    }

    [[nodiscard]] z3::expr presence(std::string_view name)
    {
        const auto it = m_present.find(std::string{name});
        return it == m_present.end() ? m_ctx.bool_val(true) : it->second;
    }

    [[nodiscard]] std::optional<z3::expr> variable(std::string_view name)
    {
        const auto it = m_vars.find(std::string{name});
        if (it == m_vars.end()) {
            return std::nullopt;
        }
        return it->second;
    }

    [[nodiscard]] std::optional<z3::expr>
    encode(const RuleExpr& expr, const RuleContext& ctx)
    {
        switch (expr.kind) {
            case RuleExpr::Kind::boolean:
                return m_ctx.bool_val(expr.boolean);
            case RuleExpr::Kind::integer:
                return m_ctx.int_val(expr.integer);
            case RuleExpr::Kind::real:
                return m_ctx.real_val(std::to_string(expr.real).c_str());
            case RuleExpr::Kind::string:
                return m_ctx.string_val(expr.text);
            case RuleExpr::Kind::null_value:
                return std::nullopt;
            case RuleExpr::Kind::column: {
                auto value = variable(expr.text);
                if (value && is_optional(expr.text)) {
                    return presence(expr.text) && *value;
                }
                return value;
            }
            case RuleExpr::Kind::auth_uid:
                return m_ctx.string_val(ctx.auth.uid);
            case RuleExpr::Kind::auth_claim: {
                const auto it = ctx.auth.claims.find(expr.text);
                if (it == ctx.auth.claims.end()) {
                    return std::nullopt;
                }
                return m_ctx.string_val(it->second);
            }
            case RuleExpr::Kind::neg:
            case RuleExpr::Kind::add:
            case RuleExpr::Kind::sub:
            case RuleExpr::Kind::mul:
            case RuleExpr::Kind::div:
                return arithmetic(expr, ctx);
            case RuleExpr::Kind::eq:
            case RuleExpr::Kind::ne:
            case RuleExpr::Kind::lt:
            case RuleExpr::Kind::le:
            case RuleExpr::Kind::gt:
            case RuleExpr::Kind::ge:
                return comparison(expr, ctx);
            case RuleExpr::Kind::in:
                return membership(expr, ctx);
            case RuleExpr::Kind::is_null:
            case RuleExpr::Kind::is_not_null: {
                if (expr.args.size() != 1 ||
                    expr.args[0].kind != RuleExpr::Kind::column ||
                    !is_optional(expr.args[0].text)) {
                    return m_ctx.bool_val(false);
                }
                const auto present = presence(expr.args[0].text);
                return expr.kind == RuleExpr::Kind::is_null ? !present : present;
            }
            case RuleExpr::Kind::like:
            case RuleExpr::Kind::ilike:
                return like(expr, ctx);
            case RuleExpr::Kind::and_node:
            case RuleExpr::Kind::or_node:
                return boolean_op(expr, ctx);
            case RuleExpr::Kind::not_node: {
                if (expr.args.size() != 1) {
                    return std::nullopt;
                }
                auto value = encode(expr.args[0], ctx);
                if (!value) {
                    return std::nullopt;
                }
                return !*value;
            }
            case RuleExpr::Kind::exists:
                return m_ctx.bool_const(("exists:" + expr.text).c_str());
            case RuleExpr::Kind::get:
                return m_ctx.string_const(
                    ("get:" + expr.text + ":" + expr.field).c_str()
                );
            case RuleExpr::Kind::unknown:
                return std::nullopt;
        }
        return std::nullopt;
    }

    [[nodiscard]] std::optional<z3::expr>
    arithmetic(const RuleExpr& expr, const RuleContext& ctx)
    {
        if (expr.kind == RuleExpr::Kind::neg) {
            if (expr.args.size() != 1) {
                return std::nullopt;
            }
            auto value = encode(expr.args[0], ctx);
            return value ? std::optional<z3::expr>{-*value} : std::nullopt;
        }
        if (expr.args.size() != 2) {
            return std::nullopt;
        }
        auto left = encode(expr.args[0], ctx);
        auto right = encode(expr.args[1], ctx);
        if (!left || !right) {
            return std::nullopt;
        }
        switch (expr.kind) {
            case RuleExpr::Kind::add:
                return *left + *right;
            case RuleExpr::Kind::sub:
                return *left - *right;
            case RuleExpr::Kind::mul:
                return *left * *right;
            case RuleExpr::Kind::div:
                return *left / *right;
            default:
                return std::nullopt;
        }
    }

    [[nodiscard]] std::optional<z3::expr>
    comparison(const RuleExpr& expr, const RuleContext& ctx)
    {
        if (expr.args.size() != 2) {
            return std::nullopt;
        }
        if (expr.args[0].kind == RuleExpr::Kind::null_value ||
            expr.args[1].kind == RuleExpr::Kind::null_value) {
            const auto& other =
                expr.args[0].kind == RuleExpr::Kind::null_value ? expr.args[1] : expr.args[0];
            const bool optional = other.kind == RuleExpr::Kind::column &&
                                  is_optional(other.text);
            if (expr.kind == RuleExpr::Kind::eq) {
                return optional ? std::optional<z3::expr>{!presence(other.text)}
                                : std::optional<z3::expr>{m_ctx.bool_val(false)};
            }
            if (expr.kind == RuleExpr::Kind::ne) {
                return optional ? std::optional<z3::expr>{presence(other.text)}
                                : std::optional<z3::expr>{m_ctx.bool_val(true)};
            }
            return std::nullopt;
        }
        auto left = encode(expr.args[0], ctx);
        auto right = encode(expr.args[1], ctx);
        if (!left || !right) {
            return std::nullopt;
        }
        z3::expr result = [&]
        {
            switch (expr.kind) {
                case RuleExpr::Kind::eq:
                    return *left == *right;
                case RuleExpr::Kind::ne:
                    return *left != *right;
                case RuleExpr::Kind::lt:
                    return *left < *right;
                case RuleExpr::Kind::le:
                    return *left <= *right;
                case RuleExpr::Kind::gt:
                    return *left > *right;
                case RuleExpr::Kind::ge:
                    return *left >= *right;
                default:
                    return m_ctx.bool_val(false);
            }
        }();
        if (expr.args[0].kind == RuleExpr::Kind::column &&
            is_optional(expr.args[0].text)) {
            result = presence(expr.args[0].text) && result;
        }
        if (expr.args[1].kind == RuleExpr::Kind::column &&
            is_optional(expr.args[1].text)) {
            result = presence(expr.args[1].text) && result;
        }
        return result;
    }

    [[nodiscard]] std::optional<z3::expr>
    membership(const RuleExpr& expr, const RuleContext& ctx)
    {
        if (expr.args.size() < 2) {
            return std::nullopt;
        }
        auto value = encode(expr.args[0], ctx);
        if (!value) {
            return std::nullopt;
        }
        z3::expr result = m_ctx.bool_val(false);
        if (expr.args[0].kind == RuleExpr::Kind::column &&
            is_optional(expr.args[0].text)) {
            result = presence(expr.args[0].text) && result;
        }
        for (std::size_t i = 1; i < expr.args.size(); ++i) {
            auto candidate = encode(expr.args[i], ctx);
            if (!candidate) {
                return std::nullopt;
            }
            result = result || (*value == *candidate);
        }
        return result;
    }

    [[nodiscard]] std::optional<z3::expr>
    boolean_op(const RuleExpr& expr, const RuleContext& ctx)
    {
        if (expr.args.empty()) {
            return m_ctx.bool_val(expr.kind == RuleExpr::Kind::and_node);
        }
        auto first = encode(expr.args[0], ctx);
        if (!first) {
            return std::nullopt;
        }
        z3::expr result = *first;
        for (std::size_t i = 1; i < expr.args.size(); ++i) {
            auto next = encode(expr.args[i], ctx);
            if (!next) {
                return std::nullopt;
            }
            result = expr.kind == RuleExpr::Kind::and_node ? (result && *next)
                                                           : (result || *next);
        }
        return result;
    }

    [[nodiscard]] std::optional<z3::expr>
    like(const RuleExpr& expr, const RuleContext& ctx)
    {
        if (expr.args.size() != 1) {
            return std::nullopt;
        }
        auto value = encode(expr.args[0], ctx);
        if (!value) {
            return std::nullopt;
        }
        auto pattern = like_regex(expr.text, expr.kind == RuleExpr::Kind::ilike);
        if (!pattern) {
            return std::nullopt;
        }
        z3::expr result = z3::in_re(*value, *pattern);
        if (expr.args[0].kind == RuleExpr::Kind::column &&
            is_optional(expr.args[0].text)) {
            result = presence(expr.args[0].text) && result;
        }
        return result;
    }

    [[nodiscard]] z3::expr char_regex(char c, bool insensitive)
    {
        if (!insensitive || !std::isalpha(static_cast<unsigned char>(c))) {
            return z3::to_re(m_ctx.string_val(std::string{c}));
        }
        const char lower = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
        const char upper = static_cast<char>(std::toupper(static_cast<unsigned char>(c)));
        return z3::to_re(m_ctx.string_val(std::string{lower})) +
               z3::to_re(m_ctx.string_val(std::string{upper}));
    }

    [[nodiscard]] z3::expr range_regex(char low, char high, bool insensitive)
    {
        z3::expr result = z3::range(
            m_ctx.string_val(std::string{low}),
            m_ctx.string_val(std::string{high})
        );
        if (insensitive && std::isalpha(static_cast<unsigned char>(low)) &&
            std::isalpha(static_cast<unsigned char>(high))) {
            result = result + z3::range(
                                  m_ctx.string_val(std::string{static_cast<char>(
                                      std::toupper(static_cast<unsigned char>(low))
                                  )}),
                                  m_ctx.string_val(std::string{static_cast<char>(
                                      std::toupper(static_cast<unsigned char>(high))
                                  )})
                              );
        }
        return result;
    }

    [[nodiscard]] std::optional<z3::expr> bracket_regex(
        std::string_view pattern,
        std::size_t& index,
        bool insensitive
    )
    {
        const std::size_t close = pattern.find(']', index + 1);
        if (close == std::string_view::npos) {
            return std::nullopt;
        }
        std::string_view body = pattern.substr(index + 1, close - index - 1);
        bool negated = false;
        if (!body.empty() && body.front() == '^') {
            negated = true;
            body.remove_prefix(1);
        }
        if (body.empty()) {
            return std::nullopt;
        }
        std::optional<z3::expr> member;
        std::size_t i = 0;
        while (i < body.size()) {
            if (i + 2 < body.size() && body[i + 1] == '-') {
                z3::expr range = range_regex(body[i], body[i + 2], insensitive);
                member = member ? (*member + range) : range;
                i += 3;
            } else {
                z3::expr single = char_regex(body[i], insensitive);
                member = member ? (*member + single) : single;
                i += 1;
            }
        }
        if (!member) {
            return std::nullopt;
        }
        z3::sort string_sort = m_ctx.string_sort();
        z3::sort regex_sort = m_ctx.re_sort(string_sort);
        z3::expr any = z3::expr(m_ctx, Z3_mk_re_allchar(m_ctx, regex_sort));
        index = close;
        return negated ? z3::re_diff(any, *member) : *member;
    }

    [[nodiscard]] std::optional<z3::expr>
    like_regex(std::string_view pattern, bool insensitive)
    {
        z3::expr_vector parts{m_ctx};
        z3::sort string_sort = m_ctx.string_sort();
        z3::sort regex_sort = m_ctx.re_sort(string_sort);
        std::string literal;
        const auto flush = [&]() -> bool
        {
            if (literal.empty()) {
                return true;
            }
            parts.push_back(z3::to_re(m_ctx.string_val(literal)));
            literal.clear();
            return true;
        };
        bool escaped = false;
        for (std::size_t index = 0; index < pattern.size(); ++index) {
            const char c = pattern[index];
            if (escaped) {
                literal.push_back(c);
                escaped = false;
                continue;
            }
            if (m_options.like_escape != '\0' && c == m_options.like_escape) {
                escaped = true;
                continue;
            }
            if (c == '%') {
                if (!flush()) {
                    return std::nullopt;
                }
                parts.push_back(z3::re_full(regex_sort));
            } else if (c == '_') {
                if (!flush()) {
                    return std::nullopt;
                }
                parts.push_back(z3::expr(m_ctx, Z3_mk_re_allchar(m_ctx, regex_sort)));
            } else if (c == '[' && m_options.like_dialect == LikeDialect::sql_server) {
                if (!flush()) {
                    return std::nullopt;
                }
                auto bracket = bracket_regex(pattern, index, insensitive);
                if (!bracket) {
                    return std::nullopt;
                }
                parts.push_back(*bracket);
            } else if (insensitive && std::isalpha(static_cast<unsigned char>(c))) {
                if (!flush()) {
                    return std::nullopt;
                }
                parts.push_back(char_regex(c, true));
            } else {
                literal.push_back(c);
            }
        }
        if (!flush()) {
            return std::nullopt;
        }
        if (parts.empty()) {
            return z3::to_re(m_ctx.string_val(""));
        }
        return z3::concat(parts);
    }

    RuleSolverOptions m_options{};
    z3::context m_ctx{};
    z3::solver m_solver;
    std::map<std::string, z3::expr> m_vars{};
    std::set<std::string> m_optional{};
    std::map<std::string, z3::expr> m_present{};
};

} // namespace core::model
