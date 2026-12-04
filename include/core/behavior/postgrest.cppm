module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>

export module core_behavior:postgrest;

import std;
import interfaces;
import core_serde;
import core_database;
import core_router;
import :serializer;
import :rest_query;
import :rest_error;

namespace postgrest_detail {

template<class T>
consteval auto storage_fields()
{
    if constexpr (requires { serde::Serializable<T>::db_fields(); }) {
        return serde::Serializable<T>::db_fields();
    } else {
        return serde::Serializable<T>::fields();
    }
}

template<class V>
struct field_inner
{
    using type = V;
};

template<class V>
struct field_inner<std::optional<V>>
{
    using type = V;
};

template<class Fd>
using field_inner_t = typename field_inner<std::remove_cvref_t<typename Fd::ValueType>>::type;

template<class T>
consteval bool has_soft_delete()
{
    return []<std::size_t... I>(std::index_sequence<I...>)
    {
        return (... ||
                std::tuple_element_t<I, decltype(storage_fields<T>())>::options.m_soft_delete);
    }(std::make_index_sequence<std::tuple_size_v<decltype(storage_fields<T>())>>{});
}

template<class T>
[[nodiscard]] std::string_view soft_delete_column()
{
    std::string_view result;
    std::apply(
        [&](auto... field)
        {
            (
                [&]
                {
                    using Fd = decltype(field);
                    if constexpr (Fd::options.m_soft_delete) {
                        result = Fd::name.string_view();
                    }
                }(),
                ...);
        },
        storage_fields<T>()
    );
    return result;
}

template<class T>
[[nodiscard]] bool is_soft_deleted(const T& model)
{
    if constexpr (has_soft_delete<T>()) {
        bool deleted = false;
        std::apply(
            [&](auto... field)
            {
                (
                    [&]
                    {
                        using Fd = decltype(field);
                        if constexpr (Fd::options.m_soft_delete) {
                            deleted = static_cast<bool>(serde::field_value<Fd>(model));
                        }
                    }(),
                    ...);
            },
            storage_fields<T>()
        );
        return deleted;
    } else {
        return false;
    }
}

template<class T>
[[nodiscard]] std::string_view pk_name()
{
    std::string_view result;
    std::apply(
        [&](auto... field)
        {
            (
                [&]
                {
                    using Fd = decltype(field);
                    if constexpr (Fd::options.m_db.m_primary_key) {
                        result = Fd::name.string_view();
                    }
                }(),
                ...);
        },
        storage_fields<T>()
    );
    return result;
}

template<class T, class Fn>
[[nodiscard]] bool with_field(std::string_view name, Fn&& fn)
{
    bool found = false;
    std::apply(
        [&](auto... field)
        {
            (
                [&]
                {
                    using Fd = decltype(field);
                    if (Fd::name.string_view() == name) {
                        fn(Fd{});
                        found = true;
                    }
                }(),
                ...);
        },
        storage_fields<T>()
    );
    return found;
}

template<class Fd>
[[nodiscard]] std::expected<field_inner_t<Fd>, std::string>
coerce_native(std::string_view raw)
{
    using V = field_inner_t<Fd>;
    if constexpr (std::same_as<V, std::string>) {
        return std::string{raw};
    } else if constexpr (std::same_as<V, bool>) {
        if (raw == "true" || raw == "1") {
            return true;
        }
        if (raw == "false" || raw == "0") {
            return false;
        }
        return std::unexpected{std::string{"invalid boolean value"}};
    } else if constexpr (std::is_integral_v<V>) {
        V value{};
        const auto result = std::from_chars(raw.data(), raw.data() + raw.size(), value);
        if (result.ec != std::errc{} || result.ptr != raw.data() + raw.size()) {
            return std::unexpected{std::string{"invalid integer value"}};
        }
        return value;
    } else if constexpr (std::is_floating_point_v<V>) {
        std::string text{raw};
        try {
            return static_cast<V>(std::stod(text));
        } catch (...) {
            return std::unexpected{std::string{"invalid numeric value"}};
        }
    } else if constexpr (std::same_as<V, uuids::uuid>) {
        const auto id = uuids::uuid::from_string(raw);
        if (!id) {
            return std::unexpected{std::string{"invalid UUID value"}};
        }
        return *id;
    } else {
        return std::unexpected{std::string{"unsupported filter column type"}};
    }
}

[[nodiscard]] inline std::string replace_wildcards(std::string_view value)
{
    std::string out;
    out.reserve(value.size());
    for (const char c: value) {
        out.push_back(c == '*' ? '%' : c);
    }
    return out;
}

[[nodiscard]] inline std::vector<std::string> parse_list(std::string_view value)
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

/** @brief Field predicates produced by one REST query: AND filters plus OR groups. */
struct PredicateSet
{
    std::vector<core::db::Predicate> filters{};
    std::vector<std::vector<core::db::Predicate>> or_groups{};
};

template<class T>
[[nodiscard]] std::expected<void, std::string>
append_filter(const core::behavior::RestFilter& raw, std::vector<core::db::Predicate>& out,
              PredicateSet& set, bool inside_group);

template<class T>
[[nodiscard]] std::expected<void, std::string>
make_predicate(
    std::string_view column,
    std::string op,
    std::string_view raw_value,
    std::vector<core::db::Predicate>& out
)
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
        bool is_null = raw_value == "null";
        bool is_not_null = raw_value == "not_null" || raw_value == "not-null";
        if (raw_value == "true" || raw_value == "false") {
            bool found = with_field<T>(
                column,
                [&](auto fd)
                {
                    using Fd = decltype(fd);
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
                return std::unexpected{std::string{"unknown column"} + std::string{column}};
            }
            return {};
        }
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
        if (!with_field<T>(column, [](auto) {})) {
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

    bool found = false;
    std::string error;
    (void)with_field<T>(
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

            auto native = coerce_native<Fd>(raw_value);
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

template<class T>
[[nodiscard]] std::expected<void, std::string>
append_filter(
    const core::behavior::RestFilter& raw,
    std::vector<core::db::Predicate>& out,
    PredicateSet& set,
    bool inside_group
)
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
            auto status = make_predicate<T>(raw.column, "eq", value, group);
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
    return make_predicate<T>(raw.column, raw.op, raw.value, out);
}

template<class T>
[[nodiscard]] std::expected<PredicateSet, std::string>
build_predicates(const core::behavior::RestQuery& query)
{
    PredicateSet set;
    for (const auto& filter: query.filters) {
        auto status = append_filter<T>(filter, set.filters, set, false);
        if (!status) {
            return std::unexpected{status.error()};
        }
    }
    for (const auto& raw_group: query.or_groups) {
        std::vector<core::db::Predicate> group;
        for (const auto& filter: raw_group) {
            auto status = append_filter<T>(filter, group, set, true);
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

template<class T>
[[nodiscard]] std::expected<core::db::QuerySpec, std::string>
build_spec(
    const core::behavior::RestQuery& query,
    const PredicateSet& predicates,
    bool apply_paging
)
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
            const bool found = with_field<T>(column, [](auto) {});
            if (!found) {
                return std::unexpected{std::string{"unknown select column '"} + column + "'"};
            }
            spec.columns.push_back(column);
        }
    }

    const auto ensure_column = [&](std::string_view column)
    {
        if (std::ranges::find(spec.columns, column) == spec.columns.end()) {
            spec.columns.emplace_back(column);
        }
    };
    const auto pk = pk_name<T>();
    if (!pk.empty()) {
        ensure_column(pk);
    }
    spec.predicates = predicates.filters;
    if constexpr (has_soft_delete<T>()) {
        spec.predicates.push_back(
            core::db::Predicate{
                .column = std::string{soft_delete_column<T>()},
                .comparison = core::db::Compare::EQ,
                .value = core::db::to_db_value(false),
            }
        );
    }

    for (const auto& [column, direction]: query.order) {
        const bool found = with_field<T>(column, [](auto) {});
        if (!found) {
            return std::unexpected{std::string{"unknown order column '"} + column + "'"};
        }
        ensure_column(column);
        spec.orderings.emplace_back(
            column,
            direction == "desc" ? core::db::SortOrder::DESC : core::db::SortOrder::ASC
        );
    }

    if (apply_paging) {
        spec.limit_count = query.limit;
        spec.offset_count = query.offset;
    }
    return spec;
}

template<class T>
[[nodiscard]] core::db::DbValue field_value_at(const T& row, std::string_view column, bool& found)
{
    core::db::DbValue value{core::db::Null{}};
    found = with_field<T>(
        column,
        [&](auto fd)
        {
            using Fd = decltype(fd);
            value = core::db::to_db_value(serde::field_value<Fd>(row));
        }
    );
    return value;
}

template<class T>
void sort_rows(std::vector<T>& rows, const core::db::QuerySpec& spec)
{
    if (spec.orderings.empty()) {
        return;
    }
    std::ranges::stable_sort(
        rows,
        [&](const T& left, const T& right)
        {
            for (const auto& [column, direction]: spec.orderings) {
                bool found_left = false;
                bool found_right = false;
                const auto lhs = field_value_at(left, column, found_left);
                const auto rhs = field_value_at(right, column, found_right);
                if (!found_left || !found_right) {
                    continue;
                }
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

template<class T>
[[nodiscard]] std::string pk_string(const T& row)
{
    std::string result;
    (void)with_field<T>(
        pk_name<T>(),
        [&](auto fd)
        {
            using Fd = decltype(fd);
            const auto value = serde::field_value<Fd>(row);
            using V = std::remove_cvref_t<decltype(value)>;
            if constexpr (std::same_as<V, uuids::uuid>) {
                result = uuids::to_string(value);
            } else if constexpr (std::convertible_to<V, std::string_view>) {
                result = std::string{std::string_view{value}};
            } else {
                result = std::format("{}", value);
            }
        }
    );
    return result;
}

template<class T>
[[nodiscard]] std::expected<core::db::DbValue, std::string>
pk_value(std::string_view raw)
{
    std::expected<core::db::DbValue, std::string> result{
        std::unexpected{std::string{"no primary key"}}
    };
    (void)with_field<T>(
        pk_name<T>(),
        [&](auto fd)
        {
            using Fd = decltype(fd);
            auto value = coerce_native<Fd>(raw);
            if (!value) {
                result = std::unexpected{value.error()};
                return;
            }
            result = core::db::to_db_value(*value);
        }
    );
    return result;
}

template<class T>
[[nodiscard]] std::expected<void, std::string>
assign_pk(T& row, std::string_view raw)
{
    std::expected<void, std::string> result{};
    (void)with_field<T>(
        pk_name<T>(),
        [&](auto fd)
        {
            using Fd = decltype(fd);
            auto value = coerce_native<Fd>(raw);
            if (!value) {
                result = std::unexpected{value.error()};
                return;
            }
            serde::set_field_value<Fd>(row, std::move(*value));
        }
    );
    return result;
}

template<class V>
[[nodiscard]] std::expected<V, std::string> decode_value(const serde::Value& value);

template<class T>
[[nodiscard]] std::expected<void, std::string>
apply_object(T& row, const serde::Value::Object& object);

template<class T>
[[nodiscard]] std::expected<T, std::string> parse_body_text(std::string_view body)
{
    if (body.empty()) {
        return std::unexpected{std::string{"empty request body"}};
    }
    auto document = core_serde::JsonCodec{}.decode<serde::Value>(body);
    if (!document) {
        return std::unexpected{std::string{"invalid JSON body"}};
    }
    const auto* object = std::get_if<serde::Value::Object>(&document->get());
    if (object == nullptr) {
        return std::unexpected{std::string{"body must be a JSON object"}};
    }
    T value{};
    auto applied = apply_object(value, *object);
    if (!applied) {
        return std::unexpected{applied.error()};
    }
    auto valid = T::validate_value(value);
    if (!valid) {
        return std::unexpected{valid.error().message};
    }
    return value;
}

template<class T>
[[nodiscard]] std::expected<T, std::string> parse_body(interfaces::io::IRequest& request)
{
    return parse_body_text<T>(request.body_as_string());
}

template<class T>
[[nodiscard]] std::expected<std::vector<T>, std::string>
collect_matching(
    core::db::Database& db,
    const core::behavior::RestQuery& query,
    const PredicateSet& predicates,
    bool apply_paging
)
{
    if (predicates.or_groups.empty()) {
        auto spec = build_spec<T>(query, predicates, apply_paging);
        if (!spec) {
            return std::unexpected{spec.error()};
        }
        auto rows = db.collect<T>(*spec);
        rows.erase(
            std::remove_if(
                rows.begin(),
                rows.end(),
                [](const T& row)
                {
                    return is_soft_deleted(row);
                }
            ),
            rows.end()
        );
        return rows;
    }

    auto base = build_spec<T>(query, predicates, false);
    if (!base) {
        return std::unexpected{base.error()};
    }
    std::vector<T> rows;
    std::set<std::string> seen;
    for (const auto& group: predicates.or_groups) {
        for (const auto& predicate: group) {
            auto spec = *base;
            spec.predicates.push_back(predicate);
            for (auto& row: db.collect<T>(spec)) {
                if (is_soft_deleted(row)) {
                    continue;
                }
                if (!seen.insert(pk_string(row)).second) {
                    continue;
                }
                rows.push_back(std::move(row));
            }
        }
    }
    sort_rows(rows, *base);
    if (apply_paging) {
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

template<class V>
[[nodiscard]] std::expected<V, std::string> decode_value(const serde::Value& value);

template<class T>
[[nodiscard]] std::expected<void, std::string>
apply_patch(T& row, std::string_view body)
{
    auto document = core_serde::JsonCodec{}.decode<serde::Value>(body);
    if (!document) {
        return std::unexpected{std::string{"invalid JSON body"}};
    }
    const auto* object = std::get_if<serde::Value::Object>(&document->get());
    if (object == nullptr) {
        return std::unexpected{std::string{"body must be a JSON object"}};
    }
    return apply_object(row, *object);
}

template<class V>
[[nodiscard]] std::expected<V, std::string> decode_value(const serde::Value& value)
{
    using U = std::remove_cvref_t<V>;
    if constexpr (std::same_as<U, uuids::uuid>) {
        const auto* text = std::get_if<std::string>(&value.get());
        if (text == nullptr) {
            return std::unexpected{std::string{"expected a UUID string"}};
        }
        const auto id = uuids::uuid::from_string(*text);
        if (!id) {
            return std::unexpected{std::string{"invalid UUID value"}};
        }
        return *id;
    } else if constexpr (std::same_as<U, std::optional<uuids::uuid>>) {
        if (value.is_null()) {
            return std::optional<uuids::uuid>{};
        }
        const auto* text = std::get_if<std::string>(&value.get());
        if (text == nullptr) {
            return std::unexpected{std::string{"expected a UUID string"}};
        }
        const auto id = uuids::uuid::from_string(*text);
        if (!id) {
            return std::unexpected{std::string{"invalid UUID value"}};
        }
        return std::optional<uuids::uuid>{*id};
    } else {
        const std::string text = serde::Ser::encode_json(value);
        auto parsed = core_serde::JsonCodec{}.decode<V>(text);
        if (!parsed) {
            return std::unexpected{std::string{"invalid field value"}};
        }
        return std::move(*parsed);
    }
}

template<class T>
[[nodiscard]] std::expected<void, std::string>
apply_object(T& row, const serde::Value::Object& object)
{
    for (const auto& [key, value]: object) {
        bool found = false;
        std::string error;
        std::apply(
            [&](auto... field)
            {
                (
                    [&]
                    {
                        using Fd = decltype(field);
                        if (Fd::name.string_view() != key) {
                            return;
                        }
                        found = true;
                        auto parsed = decode_value<typename Fd::ValueType>(value);
                        if (!parsed) {
                            error = "invalid value for column '" + key + "'";
                            return;
                        }
                        serde::set_field_value<Fd>(row, std::move(*parsed));
                    }(),
                    ...);
            },
            serde::Serializable<T>::fields()
        );
        if (!found) {
            return std::unexpected{std::string{"unknown column '"} + key + "'"};
        }
        if (!error.empty()) {
            return std::unexpected{error};
        }
    }
    return {};
}

[[nodiscard]] inline std::string target_path(std::string_view target)
{
    const auto question = target.find('?');
    std::string path{question == std::string_view::npos ? target : target.substr(0, question)};
    while (!path.empty() && path.back() == '/') {
        path.pop_back();
    }
    return path;
}

[[nodiscard]] inline std::string last_segment(std::string_view target)
{
    const std::string path = target_path(target);
    const auto slash = path.rfind('/');
    return slash == std::string::npos ? path : path.substr(slash + 1);
}

[[nodiscard]] inline bool prefer_representation(std::string_view prefer)
{
    return prefer.find("return=representation") != std::string_view::npos;
}

[[nodiscard]] inline bool prefer_count(std::string_view prefer)
{
    return prefer.find("count=exact") != std::string_view::npos ||
           prefer.find("count=planned") != std::string_view::npos ||
           prefer.find("count=estimated") != std::string_view::npos;
}

[[nodiscard]] inline bool wants_single_object(std::string_view accept)
{
    return accept.find("vnd.pgrst.object") != std::string_view::npos;
}

[[nodiscard]] inline std::optional<std::pair<std::size_t, std::size_t>>
parse_range(std::string_view value)
{
    const auto dash = value.find('-');
    if (dash == std::string_view::npos) {
        return std::nullopt;
    }
    const auto start_text = value.substr(0, dash);
    const auto end_text = value.substr(dash + 1);
    std::size_t start{0};
    std::size_t end{0};
    const auto a = std::from_chars(start_text.data(), start_text.data() + start_text.size(), start);
    const auto b = std::from_chars(end_text.data(), end_text.data() + end_text.size(), end);
    if (a.ec != std::errc{} || b.ec != std::errc{} || end < start) {
        return std::nullopt;
    }
    return std::pair{start, end};
}

inline void send_text(
    interfaces::io::IResponse& response,
    interfaces::io::types::Status status,
    std::string_view text,
    std::function<void()> send
)
{
    std::vector<std::byte> body;
    body.reserve(text.size());
    for (const char c: text) {
        body.push_back(static_cast<std::byte>(c));
    }
    response.set_status(status);
    response.set_header(
        interfaces::io::types::Token::CONTENT_TYPE,
        std::string_view{"application/json; charset=utf-8"}
    );
    response.set_body(std::move(body));
    send();
}

inline void fail(
    interfaces::io::IResponse& response,
    interfaces::io::types::Status status,
    std::string_view code,
    std::string message,
    std::function<void()> send
)
{
    core::behavior::send_rest_error(
        response,
        status,
        core::behavior::RestErrorBody{
            .code = std::string{code},
            .details = {},
            .hint = {},
            .message = std::move(message),
        },
        std::move(send)
    );
}

} // namespace postgrest_detail

export namespace core::behavior {

/**
 * @brief Auto-generates a PostgREST-compatible CRUD API for a reflected model.
 *
 * The model opts in by inheriting `Resource<T>` (directly or through `Serializer<T>`)
 * and declaring `field_metadata()` plus `table_name()`. `install()` then emits
 * `/table` and `/table/:id` GET/POST/PATCH/PUT/DELETE handlers, PostgREST query
 * parsing (select/order/limit/offset/eq/neq/gt/gte/lt/lte/like/ilike/in/is/and/or),
 * validation through `validate_value`, WireOp projections, and Content-Range/Prefer
 * handling. No per-model route file is needed.
 */
template<class T>
class Resource : public Serializer<T>
{
public:
    struct Options
    {
        std::string_view path{};
        bool allow_bulk{true};
    };

    /** @brief Decodes a JSON object into T using the model's reflected fields. */
    [[nodiscard]] static std::expected<T, std::string> from_json(std::string_view body)
    {
        return postgrest_detail::parse_body_text<T>(body);
    }

    void install(
        core::router::RouterContext<>& router,
        core::db::Database& db,
        Options options = {}
    )
    {
        static_assert(
            core::db::reflect::ReflectedEntity<T>,
            "Resource<T> requires a reflected entity with field_metadata() and table_name()"
        );
        const std::string base = options.path.empty()
                                     ? std::string{
                                           core::db::reflect::EntityMeta<T>::table
                                       }
                                     : std::string{options.path};

        auto* database = &db;
        const bool allow_bulk = options.allow_bulk;

        core::router::Router<>{router, base}
            .get(
                [database](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    list(*database, request, response, std::move(send));
                }
            )
            .post(
                [database, base](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    create(base, *database, request, response, std::move(send));
                }
            )
            .patch(
                [database, allow_bulk](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    bulk_patch(allow_bulk, *database, request, response, std::move(send));
                }
            )
            .delt(
                [database, allow_bulk](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    bulk_delete(allow_bulk, *database, request, response, std::move(send));
                }
            )
            .add_router(
                core::router::Router<>{router, ":id"}
                    .get(
                        [database](
                            interfaces::io::IRequest& request,
                            interfaces::io::IResponse& response,
                            std::function<void()> send
                        )
                        {
                            read_one(*database, request, response, std::move(send));
                        }
                    )
                    .put(
                        [database](
                            interfaces::io::IRequest& request,
                            interfaces::io::IResponse& response,
                            std::function<void()> send
                        )
                        {
                            replace_one(*database, request, response, std::move(send));
                        }
                    )
                    .patch(
                        [database](
                            interfaces::io::IRequest& request,
                            interfaces::io::IResponse& response,
                            std::function<void()> send
                        )
                        {
                            patch_one(*database, request, response, std::move(send));
                        }
                    )
                    .delt(
                        [database](
                            interfaces::io::IRequest& request,
                            interfaces::io::IResponse& response,
                            std::function<void()> send
                        )
                        {
                            delete_one(*database, request, response, std::move(send));
                        }
                    )
            );
    }

private:
    static void list(
        core::db::Database& db,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        using namespace postgrest_detail;
        auto query = parse_rest_query(request.get_path());
        if (!query) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST100", query.error(),
                 std::move(send));
            return;
        }

        const auto range_header = request.find_header(interfaces::io::types::Token::RANGE);
        if (!range_header.empty()) {
            auto range = parse_range(range_header);
            if (!range) {
                fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST103",
                     "invalid Range header", std::move(send));
                return;
            }
            query->offset = range->first;
            query->limit = range->second - range->first + 1;
        }

        auto predicates = build_predicates<T>(*query);
        if (!predicates) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST100",
                 predicates.error(), std::move(send));
            return;
        }

        auto rows_result = collect_matching<T>(db, *query, *predicates, true);
        if (!rows_result) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST204",
                 rows_result.error(), std::move(send));
            return;
        }
        const std::vector<T>& rows = *rows_result;

        std::size_t total = rows.size();
        if (prefer_count(request.find_header("prefer"))) {
            auto counted = collect_matching<T>(db, *query, *predicates, false);
            if (counted) {
                total = counted->size();
            }
        }

        const std::size_t offset = query->offset.value_or(0);
        const std::size_t end = rows.empty() ? 0 : offset + rows.size() - 1;
        response.set_header(
            interfaces::io::types::Token::CONTENT_RANGE,
            rows.empty() ? std::format("*/{}", total)
                         : std::format("{}-{}/{}", offset, end, total)
        );

        if (wants_single_object(request.get_accept())) {
            if (rows.size() != 1) {
                fail(response, interfaces::io::types::Status::NOT_ACCEPTABLE, "PGRST116",
                     "JSON object requested, multiple (or no) rows returned",
                     std::move(send));
                return;
            }
            std::vector<std::string_view> selected;
            selected.reserve(query->select.size());
            for (const auto& column: query->select) {
                selected.push_back(column);
            }
            send_one(
                response,
                rows.front(),
                interfaces::io::types::Status::OK,
                std::move(send),
                serde::WireOp::list,
                selected
            );
            return;
        }

        std::vector<std::string_view> selected;
        selected.reserve(query->select.size());
        for (const auto& column: query->select) {
            selected.push_back(column);
        }
        send_many(response, rows, selected, std::move(send));
    }

    static void read_one(
        core::db::Database& db,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        using namespace postgrest_detail;
        const std::string id = last_segment(request.get_path());
        auto key = pk_value<T>(id);
        if (!key) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST102", key.error(),
                 std::move(send));
            return;
        }
        auto found = db.find<T>(*key);
        if (!found || is_soft_deleted(*found)) {
            fail(response, interfaces::io::types::Status::NOT_FOUND, "PGRST116",
                 "no rows returned", std::move(send));
            return;
        }
        send_one(response, *found, interfaces::io::types::Status::OK, std::move(send));
    }

    static void create(
        const std::string& path,
        core::db::Database& db,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        using namespace postgrest_detail;
        auto parsed = parse_body<T>(request);
        if (!parsed) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST102",
                 parsed.error(), std::move(send));
            return;
        }
        const T saved = parsed->insert(db);
        response.set_header(
            interfaces::io::types::Token::LOCATION,
            path + "/" + pk_string(saved)
        );
        if (prefer_representation(request.find_header("prefer"))) {
            send_one(
                response,
                saved,
                interfaces::io::types::Status::CREATED,
                std::move(send),
                serde::WireOp::create
            );
            return;
        }
        response.set_status(interfaces::io::types::Status::CREATED);
        response.set_body(std::vector<std::byte>{});
        send();
    }

    static void replace_one(
        core::db::Database& db,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        using namespace postgrest_detail;
        const std::string id = last_segment(request.get_path());
        auto parsed = parse_body<T>(request);
        if (!parsed) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST102",
                 parsed.error(), std::move(send));
            return;
        }
        auto assigned = assign_pk(*parsed, id);
        if (!assigned) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST102",
                 assigned.error(), std::move(send));
            return;
        }
        auto key = pk_value<T>(id);
        auto existing = key ? db.find<T>(*key) : std::nullopt;
        if (!existing || is_soft_deleted(*existing)) {
            fail(response, interfaces::io::types::Status::NOT_FOUND, "PGRST116",
                 "no rows returned", std::move(send));
            return;
        }
        parsed->update(db);
        if (prefer_representation(request.find_header("prefer"))) {
            send_one(
                response,
                *parsed,
                interfaces::io::types::Status::OK,
                std::move(send),
                serde::WireOp::update
            );
            return;
        }
        response.set_status(interfaces::io::types::Status::NO_CONTENT);
        response.set_body(std::vector<std::byte>{});
        send();
    }

    static void patch_one(
        core::db::Database& db,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        using namespace postgrest_detail;
        const std::string id = last_segment(request.get_path());
        auto key = pk_value<T>(id);
        if (!key) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST102", key.error(),
                 std::move(send));
            return;
        }
        auto existing = db.find<T>(*key);
        if (!existing || is_soft_deleted(*existing)) {
            fail(response, interfaces::io::types::Status::NOT_FOUND, "PGRST116",
                 "no rows returned", std::move(send));
            return;
        }
        auto patched = apply_patch(*existing, request.body_as_string());
        if (!patched) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST102",
                 patched.error(), std::move(send));
            return;
        }
        existing->update(db);
        if (prefer_representation(request.find_header("prefer"))) {
            send_one(
                response,
                *existing,
                interfaces::io::types::Status::OK,
                std::move(send),
                serde::WireOp::update
            );
            return;
        }
        response.set_status(interfaces::io::types::Status::NO_CONTENT);
        response.set_body(std::vector<std::byte>{});
        send();
    }

    static void delete_one(
        core::db::Database& db,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        using namespace postgrest_detail;
        const std::string id = last_segment(request.get_path());
        auto key = pk_value<T>(id);
        if (!key) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST102", key.error(),
                 std::move(send));
            return;
        }
        auto existing = db.find<T>(*key);
        if (!existing || is_soft_deleted(*existing)) {
            fail(response, interfaces::io::types::Status::NOT_FOUND, "PGRST116",
                 "no rows returned", std::move(send));
            return;
        }
        existing->remove(db);
        if (prefer_representation(request.find_header("prefer"))) {
            send_one(
                response,
                *existing,
                interfaces::io::types::Status::OK,
                std::move(send),
                serde::WireOp::del
            );
            return;
        }
        response.set_status(interfaces::io::types::Status::NO_CONTENT);
        response.set_body(std::vector<std::byte>{});
        send();
    }

    static void bulk_patch(
        bool allow_bulk,
        core::db::Database& db,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        using namespace postgrest_detail;
        if (!allow_bulk) {
            fail(response, interfaces::io::types::Status::METHOD_NOT_ALLOWED, "PGRST000",
                 "bulk updates are disabled for this resource", std::move(send));
            return;
        }
        auto query = parse_rest_query(request.get_path());
        if (!query) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST100", query.error(),
                 std::move(send));
            return;
        }
        auto predicates = build_predicates<T>(*query);
        if (!predicates) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST100",
                 predicates.error(), std::move(send));
            return;
        }
        auto rows = collect_matching<T>(db, *query, *predicates, true);
        if (!rows) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST100",
                 rows.error(), std::move(send));
            return;
        }
        std::vector<T> updated;
        for (auto& row: *rows) {
            auto patched = apply_patch(row, request.body_as_string());
            if (!patched) {
                fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST102",
                     patched.error(), std::move(send));
                return;
            }
            row.update(db);
            if (prefer_representation(request.find_header("prefer"))) {
                updated.push_back(row);
            }
        }
        if (prefer_representation(request.find_header("prefer"))) {
            send_many(response, updated, {}, std::move(send));
            return;
        }
        response.set_status(interfaces::io::types::Status::NO_CONTENT);
        response.set_body(std::vector<std::byte>{});
        send();
    }

    static void bulk_delete(
        bool allow_bulk,
        core::db::Database& db,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        using namespace postgrest_detail;
        if (!allow_bulk) {
            fail(response, interfaces::io::types::Status::METHOD_NOT_ALLOWED, "PGRST000",
                 "bulk deletes are disabled for this resource", std::move(send));
            return;
        }
        auto query = parse_rest_query(request.get_path());
        if (!query) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST100", query.error(),
                 std::move(send));
            return;
        }
        auto predicates = build_predicates<T>(*query);
        if (!predicates) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST100",
                 predicates.error(), std::move(send));
            return;
        }
        auto rows = collect_matching<T>(db, *query, *predicates, true);
        if (!rows) {
            fail(response, interfaces::io::types::Status::BAD_REQUEST, "PGRST100",
                 rows.error(), std::move(send));
            return;
        }
        std::vector<T> deleted;
        for (auto& row: *rows) {
            row.remove(db);
            if (prefer_representation(request.find_header("prefer"))) {
                deleted.push_back(row);
            }
        }
        if (prefer_representation(request.find_header("prefer"))) {
            send_many(response, deleted, {}, std::move(send));
            return;
        }
        response.set_status(interfaces::io::types::Status::NO_CONTENT);
        response.set_body(std::vector<std::byte>{});
        send();
    }

    static void send_one(
        interfaces::io::IResponse& response,
        const T& row,
        interfaces::io::types::Status status,
        std::function<void()> send,
        serde::WireOp op = serde::WireOp::read,
        std::span<const std::string_view> fields = {}
    )
    {
        const auto value = serde::Serializer<T>::build_value(row, fields, op);
        const std::string text = serde::Ser::encode_json(value);
        postgrest_detail::send_text(response, status, text, std::move(send));
    }

    static void send_many(
        interfaces::io::IResponse& response,
        const std::vector<T>& rows,
        std::span<const std::string_view> fields,
        std::function<void()> send
    )
    {
        serde::Value::Array array;
        array.reserve(rows.size());
        for (const auto& row: rows) {
            array.push_back(serde::Serializer<T>::build_value(row, fields, serde::WireOp::list));
        }
        const std::string text =
            serde::Ser::encode_json(serde::Value{std::move(array)});
        postgrest_detail::send_text(
            response,
            interfaces::io::types::Status::OK,
            text,
            std::move(send)
        );
    }
};

} // namespace core::behavior
