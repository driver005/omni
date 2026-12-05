export module core_behavior:scope;

import std;
import core_database;
import :model;

export namespace core::behavior {

/** @brief Fetches one row with a mandatory row-scope predicate. */
template<class T>
class ScopedFetcher
{
public:
    ScopedFetcher(core::db::Database& db, const RestModel<T>& model) :
        m_db{db},
        m_model{model}
    {
    }

    [[nodiscard]] std::optional<T> find(
        const core::db::DbValue& key,
        const core::db::Predicate& scope
    ) const
    {
        core::db::QuerySpec spec;
        spec.table = std::string{core::db::reflect::EntityMeta<T>::table};
        spec.columns = split(core::db::reflect::SqlGenerator{}.select_columns<T>());
        spec.predicates.push_back(
            core::db::Predicate{
                std::string{m_model.pk_name()},
                core::db::Compare::EQ,
                key,
            }
        );
        spec.predicates.push_back(scope);
        spec.limit_count = 1;
        auto rows = m_db.collect<T>(spec);
        return rows.empty() ? std::nullopt : std::optional<T>{std::move(rows.front())};
    }

private:
    static std::vector<std::string> split(std::string_view joined)
    {
        std::vector<std::string> columns;
        for (const auto part: std::views::split(joined, ',')) {
            columns.emplace_back(std::ranges::begin(part), std::ranges::end(part));
        }
        return columns;
    }

    core::db::Database& m_db;
    const RestModel<T>& m_model;
};

} // namespace core::behavior
