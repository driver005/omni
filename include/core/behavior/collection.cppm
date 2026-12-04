export module core_behavior:collection;

import std;
import core_database;
import :rest_types;
import :model;
import :spec_builder;

export namespace core::behavior {

/** @brief Executes PostgREST list queries, including OR-group merge and paging. */
template<class T>
class RestCollection
{
public:
    RestCollection(core::db::Database& db, const RestModel<T>& model) :
        m_db{db},
        m_model{model}
    {
    }

    [[nodiscard]] std::expected<std::vector<T>, std::string> collect(
        const RestQuery& query,
        const RestPredicateSet& predicates,
        bool paging
    ) const
    {
        RestSpecBuilder<T> builder{m_model};
        if (predicates.or_groups.empty()) {
            auto spec = builder.build(query, predicates, paging);
            if (!spec) {
                return std::unexpected{spec.error()};
            }
            auto rows = m_db.collect<T>(*spec);
            rows.erase(
                std::remove_if(
                    rows.begin(),
                    rows.end(),
                    [&](const T& row)
                    {
                        return m_model.is_deleted(row);
                    }
                ),
                rows.end()
            );
            return rows;
        }

        auto base = builder.build(query, predicates, false);
        if (!base) {
            return std::unexpected{base.error()};
        }
        std::vector<T> rows;
        std::set<std::string> seen;
        for (const auto& group: predicates.or_groups) {
            for (const auto& predicate: group) {
                auto spec = *base;
                spec.predicates.push_back(predicate);
                for (auto& row: m_db.collect<T>(spec)) {
                    if (m_model.is_deleted(row)) {
                        continue;
                    }
                    if (!seen.insert(m_model.pk_string(row)).second) {
                        continue;
                    }
                    rows.push_back(std::move(row));
                }
            }
        }
        sort_rows(rows, *base);
        if (paging) {
            const std::size_t offset = query.offset.value_or(0);
            if (offset >= rows.size()) {
                rows.clear();
            } else if (offset > 0) {
                rows.erase(rows.begin(), rows.begin() + static_cast<std::ptrdiff_t>(offset));
            }
            if (query.limit && rows.size() > *query.limit) {
                rows.resize(*query.limit);
            }
        }
        return rows;
    }

private:
    void sort_rows(std::vector<T>& rows, const core::db::QuerySpec& spec) const
    {
        if (spec.orderings.empty()) {
            return;
        }
        std::ranges::stable_sort(
            rows,
            [&](const T& left, const T& right)
            {
                for (const auto& [column, direction]: spec.orderings) {
                    const auto lhs = m_model.value(left, column);
                    const auto rhs = m_model.value(right, column);
                    const int cmp = core::db::CompareValues{}(lhs, rhs);
                    if (cmp == 0) {
                        continue;
                    }
                    return direction == core::db::SortOrder::DESC ? cmp > 0 : cmp < 0;
                }
                return false;
            }
        );
    }

    core::db::Database& m_db;
    const RestModel<T>& m_model;
};

} // namespace core::behavior
