export module core_model:rule_guard;

import :rule_types;
import :rule_set;

export namespace core::model {

/** @brief Thin enforcement wrapper over RuleSet for a model. */
template<class T>
class RuleGuard
{
public:
    explicit RuleGuard(const RuleSet<T>& rules) :
        m_rules{rules}
    {
    }

    [[nodiscard]] bool can_get(const RuleContext& ctx, const T& row) const
    {
        return m_rules.can_get(ctx, row);
    }

    [[nodiscard]] bool can_list(const RuleContext& ctx, const T& row) const
    {
        return m_rules.can_list(ctx, row);
    }

    [[nodiscard]] bool can_create(const RuleContext& ctx, const T& row) const
    {
        return m_rules.can_create(ctx, row);
    }

    [[nodiscard]] bool can_update(const RuleContext& ctx, const T& before, const T& after) const
    {
        return m_rules.can_update(ctx, before, after);
    }

    [[nodiscard]] bool can_remove(const RuleContext& ctx, const T& row) const
    {
        return m_rules.can_remove(ctx, row);
    }

private:
    const RuleSet<T>& m_rules;
};

} // namespace core::model
