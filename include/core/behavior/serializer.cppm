module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>

export module core_behavior:serializer;

import std;
import core_serde;
import :behavior;

export namespace core::behavior {

/**
 * @brief Drop-in replacement for `serde::Serializer<T>` with Behavior mixed in.
 *
 * Both bases keep their own APIs: wire/HTTP methods come from `serde::Serializer<T>`, DB,
 * cache, metrics and audit methods come from `Behavior<T>`. Nothing overrides anything, so
 * existing `serialize()` / `validate()` / `to_response()` call sites keep their behavior.
 */
template<class T>
class Serializer : public serde::Serializer<T>, public Behavior<T>
{};

/** @brief Identity, timestamps and soft-delete shared by every model. */
template<class D>
struct Audit : core::behavior::Serializer<D>
{
    uuids::uuid id{};
    std::string created_at{};
    std::string updated_at{};
    std::string deleted_at{};
    bool deleted{};

    [[nodiscard]] static constexpr auto audit_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"id", &Audit::id, serde::FieldOptions::init().pk().cache_key()>{},
            serde::FieldMeta<
                "created_at",
                &Audit::created_at,
                serde::FieldOptions::init().created_at()>{},
            serde::FieldMeta<
                "updated_at",
                &Audit::updated_at,
                serde::FieldOptions::init().updated_at()>{},
            serde::FieldMeta<"deleted_at", &Audit::deleted_at, serde::FieldOptions{}>{},
            serde::
                FieldMeta<"deleted", &Audit::deleted, serde::FieldOptions::init().soft_delete()>{}
        };
    }
};

/** @brief Shared query/pagination fields. Inherits Audit so models name one base. */
template<class D>
struct Query : Audit<D>
{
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

} // namespace core::behavior
