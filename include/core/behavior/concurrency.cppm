export module core_behavior:concurrency;

import std;
import core_database;
import :model;

export namespace core::behavior {

/** @brief ETag/version helper for optimistic concurrency. */
template<class T>
class EntityVersion
{
public:
    EntityVersion(const RestModel<T>& model, std::string_view field) :
        m_model{&model},
        m_field{field}
    {
    }

    [[nodiscard]] std::string etag(const T& row) const
    {
        return std::format("\"{}\"", value(row));
    }

    [[nodiscard]] bool matches(const T& row, std::string_view if_match) const
    {
        if (if_match == "*") {
            return true;
        }
        std::string expected{if_match};
        if (expected.size() >= 2 && expected.front() == '"' && expected.back() == '"') {
            expected = expected.substr(1, expected.size() - 2);
        }
        return expected == value(row);
    }

private:
    [[nodiscard]] std::string value(const T& row) const
    {
        const auto db_value = m_model->value(row, m_field);
        return std::visit(
            [](const auto& item) -> std::string
            {
                using U = std::decay_t<decltype(item)>;
                if constexpr (std::same_as<U, core::db::Null>) {
                    return {};
                } else if constexpr (std::same_as<U, std::string>) {
                    return item;
                } else if constexpr (std::is_arithmetic_v<U>) {
                    return std::format("{}", item);
                } else {
                    return {};
                }
            },
            db_value
        );
    }

    const RestModel<T>* m_model{nullptr};
    std::string m_field{};
};

} // namespace core::behavior
