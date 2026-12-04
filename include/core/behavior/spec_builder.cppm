export module core_behavior:spec_builder;

import std;
import core_database;
import :rest_types;
import :model;

export namespace core::behavior {

/** @brief Builds a QuerySpec from a parsed PostgREST query. */
template<class T>
class RestSpecBuilder
{
public:
    explicit RestSpecBuilder(const RestModel<T>& model) :
        m_model{model}
    {
    }

    [[nodiscard]] std::expected<core::db::QuerySpec, std::string> build(
        const RestQuery& query,
        const RestPredicateSet& predicates,
        bool paging
    ) const
    {
        core::db::QuerySpec spec;
        spec.table = std::string{core::db::reflect::EntityMeta<T>::table};

        if (query.select.empty()) {
            const std::string joined = core::db::reflect::SqlGenerator{}.select_columns<T>();
            for (const auto part: std::views::split(joined, ',')) {
                spec.columns.emplace_back(std::ranges::begin(part), std::ranges::end(part));
            }
        } else {
            for (const auto& column: query.select) {
                if (!m_model.with_field(column, [](auto) {})) {
                    return std::unexpected{
                        std::string{"unknown select column '"} + column + "'"
                    };
                }
                spec.columns.push_back(column);
            }
        }

        ensure_column(spec, m_model.pk_name());
        spec.predicates = predicates.filters;
        if constexpr (RestHasSoftDelete<T>) {
            spec.predicates.push_back(
                core::db::Predicate{
                    .column = std::string{m_model.soft_delete_column()},
                    .comparison = core::db::Compare::EQ,
                    .value = core::db::to_db_value(false),
                }
            );
        }

        for (const auto& order: query.order) {
            if (!m_model.with_field(order.column, [](auto) {})) {
                return std::unexpected{
                    std::string{"unknown order column '"} + order.column + "'"
                };
            }
            ensure_column(spec, order.column);
            spec.orderings.emplace_back(order.column, order.direction);
        }

        if (paging) {
            spec.limit_count = query.limit;
            spec.offset_count = query.offset;
        }
        return spec;
    }

private:
    void ensure_column(core::db::QuerySpec& spec, std::string_view column) const
    {
        if (column.empty()) {
            return;
        }
        if (std::ranges::find(spec.columns, column) == spec.columns.end()) {
            spec.columns.emplace_back(column);
        }
    }

    const RestModel<T>& m_model;
};

} // namespace core::behavior
