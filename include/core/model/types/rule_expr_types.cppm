export module core_model:rule_expr_types;

import std;

export namespace core::model {

/** @brief One typed literal value in a rule expression. */
class RuleValue
{
    public:
    enum class Kind { boolean, integer, real, string, null_value };

    Kind kind{Kind::string};
    bool boolean{false};
    std::int64_t integer{0};
    double real{0.0};
    std::string text{};
};

/**
 * @brief Firebase-style rule expression tree.
 *
 * `text` carries column names, string literals, claim names, patterns, lookup
 * paths and lookup fields depending on `kind`. `args` holds operands.
 */
class RuleExpr
{
    public:
    enum class Kind {
        boolean,
        integer,
        real,
        string,
        null_value,
        column,
        auth_uid,
        auth_claim,
        add,
        sub,
        mul,
        div,
        neg,
        eq,
        ne,
        lt,
        le,
        gt,
        ge,
        in,
        is_null,
        is_not_null,
        like,
        ilike,
        and_node,
        or_node,
        not_node,
        exists,
        get,
        unknown,
    };

    Kind kind{Kind::boolean};
    bool boolean{false};
    std::int64_t integer{0};
    double real{0.0};
    std::string text{};
    std::string field{};
    std::vector<RuleExpr> args{};
};

/** @brief A fact loaded for a request, used to prove get()/exists() rules. */
class RuleFact
{
    public:
    std::string path{};
    std::string field{};
    std::string value{};
    bool exists{false};
};

} // namespace core::model
