export module core_model:rule_lookup;

import std;
import :rule_expr_types;

export namespace core::model {

/** @brief Loads get()/exists() facts for a rule expression. */
class RuleLookup
{
public:
    using Fetch = std::function<std::optional<RuleFact>(
        std::string_view path,
        std::string_view field
    )>;

    explicit RuleLookup(Fetch fetch, std::size_t budget = 20) :
        m_fetch{std::move(fetch)},
        m_budget{budget}
    {
    }

    [[nodiscard]] std::vector<RuleFact> collect(const std::vector<RuleExpr>& expressions)
    {
        for (const auto& expression: expressions) {
            walk(expression);
        }
        return std::move(m_facts);
    }

private:
    void walk(const RuleExpr& expression)
    {
        if (m_calls >= m_budget) {
            return;
        }
        if (expression.kind == RuleExpr::Kind::exists) {
            load(expression.text, "");
            return;
        }
        if (expression.kind == RuleExpr::Kind::get) {
            load(expression.text, expression.field);
            return;
        }
        for (const auto& child: expression.args) {
            walk(child);
        }
    }

    void load(std::string_view path, std::string_view field)
    {
        const std::string key = std::string{path} + "|" + std::string{field};
        if (m_seen.contains(key)) {
            return;
        }
        m_seen.emplace(key);
        if (m_calls >= m_budget) {
            return;
        }
        ++m_calls;
        auto fact = m_fetch(path, field);
        if (fact) {
            m_facts.push_back(std::move(*fact));
        }
    }

    Fetch m_fetch;
    std::size_t m_budget{20};
    std::size_t m_calls{0};
    std::set<std::string> m_seen{};
    std::vector<RuleFact> m_facts{};
};

} // namespace core::model
