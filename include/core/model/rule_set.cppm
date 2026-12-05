export module core_model:rule_set;

import std;
import :rule_types;
import :rule_expr_types;

export namespace core::model {

/**
 * @brief Firebase-style per-document rules for a model.
 *
 * Rules start disabled for backward compatibility. Call `enable()` to switch to
 * default-deny, or call any allow_* method (which enables the set). A request
 * with `ctx.bypass` (admin/service role) passes every check.
 */
template<class T>
class RuleSet
{
public:
    using ReadRule = std::function<bool(const RuleContext&, const T&)>;
    using CreateRule = std::function<bool(const RuleContext&, const T&)>;
    using UpdateUsingRule = std::function<bool(const RuleContext&, const T&)>;
    using UpdateCheckRule = std::function<bool(const RuleContext&, const T&, const T&)>;
    using RemoveRule = std::function<bool(const RuleContext&, const T&)>;
    using ListExpr = std::function<RuleExpr(const RuleContext&)>;

    /** @brief Enables rules with default deny and no allowances. */
    void enable()
    {
        m_enabled = true;
    }

    [[nodiscard]] bool enabled() const noexcept
    {
        return m_enabled;
    }

    void allow_get(ReadRule rule)
    {
        m_enabled = true;
        m_get.push_back(std::move(rule));
    }

    void allow_list(ReadRule rule)
    {
        m_enabled = true;
        m_list.push_back(std::move(rule));
    }

    void allow_list_expr(ListExpr expr)
    {
        m_enabled = true;
        m_list_expr.push_back(std::move(expr));
    }

    [[nodiscard]] bool has_list_expr() const noexcept
    {
        return !m_list_expr.empty();
    }

    [[nodiscard]] std::vector<RuleExpr> list_exprs(const RuleContext& ctx) const
    {
        std::vector<RuleExpr> result;
        result.reserve(m_list_expr.size());
        for (const auto& expression: m_list_expr) {
            result.push_back(expression(ctx));
        }
        return result;
    }

    void allow_read(ReadRule rule)
    {
        allow_get(rule);
        allow_list(std::move(rule));
    }

    void allow_create(CreateRule rule)
    {
        m_enabled = true;
        m_create.push_back(std::move(rule));
    }

    void allow_update(UpdateUsingRule using_rule, UpdateCheckRule check_rule)
    {
        m_enabled = true;
        m_update.push_back({std::move(using_rule), std::move(check_rule)});
    }

    void allow_remove(RemoveRule rule)
    {
        m_enabled = true;
        m_remove.push_back(std::move(rule));
    }

    /** @brief Firebase `allow write`: create, update and delete with one predicate. */
    void allow_write(ReadRule rule)
    {
        allow_create(rule);
        allow_update(
            rule,
            [rule](const RuleContext& ctx, const T&, const T& after)
            {
                return rule(ctx, after);
            }
        );
        allow_remove(rule);
    }

    [[nodiscard]] bool can_get(const RuleContext& ctx, const T& row) const
    {
        if (!m_enabled || ctx.bypass) {
            return !m_enabled || ctx.bypass;
        }
        return any(m_get, ctx, row);
    }

    [[nodiscard]] bool can_list(const RuleContext& ctx, const T& row) const
    {
        if (!m_enabled || ctx.bypass) {
            return !m_enabled || ctx.bypass;
        }
        return any(m_list, ctx, row);
    }

    [[nodiscard]] bool can_create(const RuleContext& ctx, const T& row) const
    {
        if (!m_enabled || ctx.bypass) {
            return !m_enabled || ctx.bypass;
        }
        return any(m_create, ctx, row);
    }

    [[nodiscard]] bool can_update(const RuleContext& ctx, const T& before, const T& after) const
    {
        if (!m_enabled || ctx.bypass) {
            return !m_enabled || ctx.bypass;
        }
        for (const auto& rule: m_update) {
            if (rule.first(ctx, before) && rule.second(ctx, before, after)) {
                return true;
            }
        }
        return false;
    }

    [[nodiscard]] bool can_remove(const RuleContext& ctx, const T& row) const
    {
        if (!m_enabled || ctx.bypass) {
            return !m_enabled || ctx.bypass;
        }
        return any(m_remove, ctx, row);
    }

private:
    [[nodiscard]] bool any(const std::vector<ReadRule>& rules, const RuleContext& ctx, const T& row)
        const
    {
        for (const auto& rule: rules) {
            if (rule(ctx, row)) {
                return true;
            }
        }
        return false;
    }

    bool m_enabled{false};
    std::vector<ReadRule> m_get{};
    std::vector<ReadRule> m_list{};
    std::vector<ListExpr> m_list_expr{};
    std::vector<CreateRule> m_create{};
    std::vector<std::pair<UpdateUsingRule, UpdateCheckRule>> m_update{};
    std::vector<RemoveRule> m_remove{};
};

} // namespace core::model
