export module core_behavior:predicates;

import std;
import core_database;
import :rest_types;
import :model;

export namespace core::behavior {

/** @brief Turns raw RestFilters into database predicates. */
template<class T>
class RestPredicates
{
public:
    RestPredicates(const RestModel<T>& model, const RestQuery& query) :
        m_model{model},
        m_query{query}
    {
    }

    [[nodiscard]] std::expected<RestPredicateSet, std::string> build() const
    {
        RestPredicateSet set;
        for (const auto& filter: m_query.filters) {
            auto status = append_filter(filter, set.filters, set, false);
            if (!status) {
                return std::unexpected{status.error()};
            }
        }
        for (const auto& raw_group: m_query.or_groups) {
            std::vector<core::db::Predicate> group;
            for (const auto& filter: raw_group) {
                auto status = append_filter(filter, group, set, true);
                if (!status) {
                    return std::unexpected{status.error()};
                }
            }
            if (group.empty()) {
                return std::unexpected{std::string{"empty OR group"}};
            }
            set.or_groups.push_back(std::move(group));
        }
        return set;
    }

private:
    [[nodiscard]] std::string replace_wildcards(std::string_view value) const
    {
        std::string out;
        out.reserve(value.size());
        for (const char c: value) {
            out.push_back(c == '*' ? '%' : c);
        }
        return out;
    }

    [[nodiscard]] std::vector<std::string> parse_list(std::string_view value) const
    {
        if (value.size() >= 2 && value.front() == '(' && value.back() == ')') {
            value = value.substr(1, value.size() - 2);
        }
        std::vector<std::string> values;
        std::size_t start = 0;
        std::size_t depth = 0;
        for (std::size_t i = 0; i <= value.size(); ++i) {
            const bool end = i == value.size();
            if (!end) {
                if (value[i] == '(') {
                    ++depth;
                } else if (value[i] == ')' && depth > 0) {
                    --depth;
                }
            }
            if (end || (value[i] == ',' && depth == 0)) {
                std::string item{value.substr(start, i - start)};
                if (item.size() >= 2 && (item.front() == '"' || item.front() == '\'') &&
                    item.back() == item.front()) {
                    item = item.substr(1, item.size() - 2);
                }
                values.push_back(std::move(item));
                start = i + 1;
            }
        }
        return values;
    }

    [[nodiscard]] std::expected<void, std::string> make_predicate(
        std::string_view column,
        std::string op,
        std::string_view raw_value,
        std::vector<core::db::Predicate>& out
    ) const
    {
        bool negate = false;
        if (op.starts_with("not.")) {
            negate = true;
            op = op.substr(4);
        }
        if (op == "in") {
            return std::unexpected{std::string{"in filter is handled by the caller"}};
        }
        if (op == "is") {
            return is_predicate(column, negate, raw_value, out);
        }

        bool found = false;
        std::string error;
        (void)m_model.with_field(
            column,
            [&](auto fd)
            {
                using Fd = decltype(fd);
                found = true;
                if (op == "like" || op == "ilike") {
                    if (negate) {
                        error = "negated like filters are unsupported";
                        return;
                    }
                    out.push_back(
                        core::db::Predicate{
                            .column = std::string{column},
                            .comparison = op == "like" ? core::db::Compare::LIKE
                                                       : core::db::Compare::ILIKE,
                            .value = core::db::to_db_value(replace_wildcards(raw_value)),
                        }
                    );
                    return;
                }

                auto native = m_model.template coerce<Fd>(raw_value);
                if (!native) {
                    error = native.error();
                    return;
                }
                auto comparison = core::db::Compare::EQ;
                if (op == "eq") {
                    comparison = negate ? core::db::Compare::NE : core::db::Compare::EQ;
                } else if (op == "neq") {
                    comparison = negate ? core::db::Compare::EQ : core::db::Compare::NE;
                } else if (op == "gt") {
                    comparison = negate ? core::db::Compare::LE : core::db::Compare::GT;
                } else if (op == "gte") {
                    comparison = negate ? core::db::Compare::LT : core::db::Compare::GE;
                } else if (op == "lt") {
                    comparison = negate ? core::db::Compare::GE : core::db::Compare::LT;
                } else if (op == "lte") {
                    comparison = negate ? core::db::Compare::GT : core::db::Compare::LE;
                } else {
                    error = "unsupported filter operator '" + op + "'";
                    return;
                }
                out.push_back(
                    core::db::Predicate{
                        .column = std::string{column},
                        .comparison = comparison,
                        .value = core::db::to_db_value(*native),
                    }
                );
            }
        );
        if (!found) {
            return std::unexpected{std::string{"unknown column '"} + std::string{column} + "'"};
        }
        if (!error.empty()) {
            return std::unexpected{error};
        }
        return {};
    }

    [[nodiscard]] std::expected<void, std::string> is_predicate(
        std::string_view column,
        bool negate,
        std::string_view raw_value,
        std::vector<core::db::Predicate>& out
    ) const
    {
        if (raw_value == "true" || raw_value == "false") {
            bool found = false;
            (void)m_model.with_field(
                column,
                [&](auto)
                {
                    found = true;
                    const bool value = raw_value == "true";
                    out.push_back(
                        core::db::Predicate{
                            .column = std::string{column},
                            .comparison = (value == negate) ? core::db::Compare::NE
                                                            : core::db::Compare::EQ,
                            .value = core::db::to_db_value(value),
                        }
                    );
                }
            );
            if (!found) {
                return std::unexpected{
                    std::string{"unknown column '"} + std::string{column} + "'"
                };
            }
            return {};
        }

        bool is_null = raw_value == "null";
        bool is_not_null = raw_value == "not_null" || raw_value == "not-null";
        if (is_null && negate) {
            is_null = false;
            is_not_null = true;
        } else if (is_not_null && negate) {
            is_not_null = false;
            is_null = true;
        }
        if (!is_null && !is_not_null) {
            return std::unexpected{std::string{"unsupported is filter"}};
        }
        if (!m_model.with_field(column, [](auto) {})) {
            return std::unexpected{std::string{"unknown column '"} + std::string{column} + "'"};
        }
        out.push_back(
            core::db::Predicate{
                .column = std::string{column},
                .comparison = is_null ? core::db::Compare::IS_NULL
                                      : core::db::Compare::IS_NOT_NULL,
                .value = core::db::DbValue{core::db::Null{}},
            }
        );
        return {};
    }

    [[nodiscard]] std::expected<void, std::string> append_filter(
        const RestFilter& raw,
        std::vector<core::db::Predicate>& out,
        RestPredicateSet& set,
        bool inside_group
    ) const
    {
        std::string op = raw.op;
        bool negate = false;
        if (op.starts_with("not.")) {
            negate = true;
            op = op.substr(4);
        }
        if (op == "in") {
            const auto values = parse_list(raw.value);
            std::vector<core::db::Predicate> group;
            for (const auto& value: values) {
                auto status = make_predicate(raw.column, "eq", value, group);
                if (!status) {
                    return status;
                }
            }
            if (negate) {
                for (auto& predicate: group) {
                    predicate.comparison = core::db::Compare::NE;
                    out.push_back(std::move(predicate));
                }
            } else if (inside_group) {
                out.insert(
                    out.end(),
                    std::make_move_iterator(group.begin()),
                    std::make_move_iterator(group.end())
                );
            } else {
                set.or_groups.push_back(std::move(group));
            }
            return {};
        }
        return make_predicate(raw.column, raw.op, raw.value, out);
    }

    const RestModel<T>& m_model;
    const RestQuery& m_query;
};

} // namespace core::behavior
