export module core_model:rule_expr_builder;

import std;
import :rule_expr_types;

export namespace core::model {

/** @brief Builder for RuleExpr values. */
class RuleExprBuilder
{
public:
    [[nodiscard]] RuleExpr boolean(bool value) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::boolean, .boolean = value};
    }

    [[nodiscard]] RuleExpr integer(std::int64_t value) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::integer, .integer = value};
    }

    [[nodiscard]] RuleExpr real(double value) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::real, .real = value};
    }

    [[nodiscard]] RuleExpr string(std::string value) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::string, .text = std::move(value)};
    }

    [[nodiscard]] RuleExpr null_value() const
    {
        return RuleExpr{.kind = RuleExpr::Kind::null_value};
    }

    [[nodiscard]] RuleExpr column(std::string name) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::column, .text = std::move(name)};
    }

    [[nodiscard]] RuleExpr auth_uid() const
    {
        return RuleExpr{.kind = RuleExpr::Kind::auth_uid};
    }

    [[nodiscard]] RuleExpr auth_claim(std::string name) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::auth_claim, .text = std::move(name)};
    }

    [[nodiscard]] RuleExpr unknown() const
    {
        return RuleExpr{.kind = RuleExpr::Kind::unknown};
    }

    [[nodiscard]] RuleExpr neg(RuleExpr value) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::neg, .args = {std::move(value)}};
    }

    [[nodiscard]] RuleExpr add(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::add, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr sub(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::sub, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr mul(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::mul, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr div(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::div, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr eq(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::eq, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr ne(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::ne, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr lt(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::lt, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr le(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::le, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr gt(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::gt, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr ge(RuleExpr left, RuleExpr right) const
    {
        return binary(RuleExpr::Kind::ge, std::move(left), std::move(right));
    }

    [[nodiscard]] RuleExpr in(RuleExpr value, std::vector<RuleExpr> values) const
    {
        RuleExpr result{.kind = RuleExpr::Kind::in, .args = std::move(values)};
        result.args.insert(result.args.begin(), std::move(value));
        return result;
    }

    [[nodiscard]] RuleExpr is_null(RuleExpr value) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::is_null, .args = {std::move(value)}};
    }

    [[nodiscard]] RuleExpr is_not_null(RuleExpr value) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::not_node,
                        .args = {is_null(std::move(value))}};
    }

    [[nodiscard]] RuleExpr like(RuleExpr value, std::string pattern) const
    {
        return RuleExpr{
            .kind = RuleExpr::Kind::like,
            .text = std::move(pattern),
            .args = {std::move(value)},
        };
    }

    [[nodiscard]] RuleExpr ilike(RuleExpr value, std::string pattern) const
    {
        return RuleExpr{
            .kind = RuleExpr::Kind::ilike,
            .text = std::move(pattern),
            .args = {std::move(value)},
        };
    }

    [[nodiscard]] RuleExpr and_(std::vector<RuleExpr> values) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::and_node, .args = std::move(values)};
    }

    [[nodiscard]] RuleExpr or_(std::vector<RuleExpr> values) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::or_node, .args = std::move(values)};
    }

    [[nodiscard]] RuleExpr not_(RuleExpr value) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::not_node, .args = {std::move(value)}};
    }

    [[nodiscard]] RuleExpr exists(std::string path) const
    {
        return RuleExpr{.kind = RuleExpr::Kind::exists, .text = std::move(path)};
    }

    [[nodiscard]] RuleExpr get(std::string path, std::string field) const
    {
        return RuleExpr{
            .kind = RuleExpr::Kind::get,
            .text = std::move(path),
            .field = std::move(field),
        };
    }

private:
    [[nodiscard]] RuleExpr binary(RuleExpr::Kind kind, RuleExpr left, RuleExpr right) const
    {
        return RuleExpr{
            .kind = kind,
            .args = {std::move(left), std::move(right)},
        };
    }
};

} // namespace core::model
