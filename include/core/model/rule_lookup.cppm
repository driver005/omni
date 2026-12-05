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

    using BatchFetch = std::function<std::vector<RuleFact>(
        const std::vector<std::pair<std::string, std::string>>& keys
    )>;

    explicit RuleLookup(Fetch fetch, std::size_t budget = 20) :
        m_fetch{std::move(fetch)},
        m_budget{budget}
    {
    }

    explicit RuleLookup(BatchFetch batch, std::size_t budget = 20) :
        m_batch{std::move(batch)},
        m_budget{budget}
    {
    }

    [[nodiscard]] std::vector<RuleFact> collect(const std::vector<RuleExpr>& expressions)
    {
        for (const auto& expression: expressions) {
            walk(expression);
        }
        if (m_batch) {
            auto facts = m_batch(m_keys);
            m_facts.insert(
                m_facts.end(),
                std::make_move_iterator(facts.begin()),
                std::make_move_iterator(facts.end())
            );
            return std::move(m_facts);
        }
        for (const auto& [path, field]: m_keys) {
            auto fact = m_fetch(path, field);
            if (fact) {
                m_facts.push_back(std::move(*fact));
            }
        }
        return std::move(m_facts);
    }

private:
    void walk(const RuleExpr& expression)
    {
        if (m_keys.size() >= m_budget) {
            return;
        }
        if (expression.kind == RuleExpr::Kind::exists) {
            add_key(expression.text, "");
            return;
        }
        if (expression.kind == RuleExpr::Kind::get) {
            add_key(expression.text, expression.field);
            return;
        }
        for (const auto& child: expression.args) {
            walk(child);
        }
    }

    void add_key(std::string_view path, std::string_view field)
    {
        const std::string key = std::string{path} + "|" + std::string{field};
        if (m_seen.contains(key)) {
            return;
        }
        if (m_keys.size() >= m_budget) {
            return;
        }
        m_seen.emplace(key);
        m_keys.emplace_back(std::string{path}, std::string{field});
    }

    Fetch m_fetch;
    BatchFetch m_batch;
    std::size_t m_budget{20};
    std::set<std::string> m_seen{};
    std::vector<std::pair<std::string, std::string>> m_keys{};
    std::vector<RuleFact> m_facts{};
};

} // namespace core::model
