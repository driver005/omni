export module core_model:query;

import std;
import core_serde;
import :audit;

export namespace core::model {

/** @brief Shared query/pagination fields. Inherits Audit so models name one base. */
template<class D>
class Query : public Audit<D>
{
    public:
    std::optional<std::int64_t> limit{};
    std::optional<std::int64_t> offset{};
    std::optional<std::int64_t> skip{};
    std::optional<std::int64_t> page{};
    std::optional<std::int64_t> page_size{};
    std::optional<std::string> sort{};
    std::optional<std::string> filters{};
    std::optional<std::string> time_range{};
    std::optional<std::string> amount_filter{};
    std::optional<std::string> start_amount{};
    std::optional<std::string> end_amount{};
    std::optional<std::string> start_time{};
    std::optional<std::string> end_time{};
    std::optional<std::string> refund_status{};

    [[nodiscard]] static constexpr auto query_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"limit", &Query::limit, serde::FieldOptions{}>{},
            serde::FieldMeta<"offset", &Query::offset, serde::FieldOptions{}>{},
            serde::FieldMeta<"skip", &Query::skip, serde::FieldOptions{}>{},
            serde::FieldMeta<"page", &Query::page, serde::FieldOptions{}>{},
            serde::FieldMeta<"page_size", &Query::page_size, serde::FieldOptions{}>{},
            serde::FieldMeta<"sort", &Query::sort, serde::FieldOptions{}>{},
            serde::FieldMeta<"filters", &Query::filters, serde::FieldOptions{}>{},
            serde::FieldMeta<"time_range", &Query::time_range, serde::FieldOptions{}>{},
            serde::FieldMeta<"amount_filter", &Query::amount_filter, serde::FieldOptions{}>{},
            serde::FieldMeta<"start_amount", &Query::start_amount, serde::FieldOptions{}>{},
            serde::FieldMeta<"end_amount", &Query::end_amount, serde::FieldOptions{}>{},
            serde::FieldMeta<"start_time", &Query::start_time, serde::FieldOptions{}>{},
            serde::FieldMeta<"end_time", &Query::end_time, serde::FieldOptions{}>{},
            serde::FieldMeta<"refund_status", &Query::refund_status, serde::FieldOptions{}>{}
        };
    }
};

} // namespace core::model
