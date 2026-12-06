module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>

export module behavior:model;

import std;
import core_serde;
import core_database;
import :rest_types;

export namespace behavior {

/** @brief Reflection access for one PostgREST model: fields, PK, soft delete, coercion. */
template<class T>
class RestModel
{
private:
    template<class V>
    class Inner
    {
        public:
        using type = V;
    };

    template<class V>
    class Inner<std::optional<V>>
    {
        public:
        using type = V;
    };

public:
    /** @brief DB storage fields (db_fields() when present, fields() otherwise). */
    [[nodiscard]] constexpr auto fields() const
    {
        return RestStorageFields<T>{};
    }

    /** @brief Name of the soft-delete column, or empty when the model has none. */
    [[nodiscard]] std::string_view soft_delete_column() const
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
            fields()
        );
        return result;
    }

    /** @brief Name of the primary-key column, or empty when the model has none. */
    [[nodiscard]] std::string_view pk_name() const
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
            fields()
        );
        return result;
    }

    /** @brief True when the row's soft-delete field is set. */
    [[nodiscard]] bool is_deleted(const T& row) const
    {
        if constexpr (RestHasSoftDelete<T>) {
            bool deleted = false;
            std::apply(
                [&](auto... field)
                {
                    (
                        [&]
                        {
                            using Fd = decltype(field);
                            if constexpr (Fd::options.m_soft_delete) {
                                deleted = static_cast<bool>(serde::field_value<Fd>(row));
                            }
                        }(),
                        ...);
                },
                fields()
            );
            return deleted;
        } else {
            return false;
        }
    }

    /** @brief Invokes `fn(Fd{})` for the first field whose declared name matches. */
    template<class Fn>
    [[nodiscard]] bool with_field(std::string_view name, Fn&& fn) const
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
            fields()
        );
        return found;
    }

    /** @brief Reads one field as a DB value, or Null when the name is unknown. */
    [[nodiscard]] core::db::DbValue value(const T& row, std::string_view name) const
    {
        core::db::DbValue result{core::db::Null{}};
        (void)with_field(
            name,
            [&](auto fd)
            {
                using Fd = decltype(fd);
                result = core::db::to_db_value(serde::field_value<Fd>(row));
            }
        );
        return result;
    }

    /** @brief Renders the primary key as text for Location headers and merge keys. */
    [[nodiscard]] std::string pk_string(const T& row) const
    {
        std::string result;
        (void)with_field(
            pk_name(),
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

    /** @brief Coerces a path/text key into the model's PK DB value. */
    [[nodiscard]] std::expected<core::db::DbValue, std::string>
    pk_value(std::string_view raw) const
    {
        std::expected<core::db::DbValue, std::string> result{
            std::unexpected{std::string{"no primary key"}}
        };
        (void)with_field(
            pk_name(),
            [&](auto fd)
            {
                using Fd = decltype(fd);
                auto native = coerce<Fd>(raw);
                if (!native) {
                    result = std::unexpected{native.error()};
                    return;
                }
                result = core::db::to_db_value(*native);
            }
        );
        return result;
    }

    /** @brief Writes a path/text key into the model's PK field. */
    [[nodiscard]] std::expected<void, std::string>
    assign_pk(T& row, std::string_view raw) const
    {
        std::expected<void, std::string> result{};
        (void)with_field(
            pk_name(),
            [&](auto fd)
            {
                using Fd = decltype(fd);
                auto native = coerce<Fd>(raw);
                if (!native) {
                    result = std::unexpected{native.error()};
                    return;
                }
                serde::set_field_value<Fd>(row, std::move(*native));
            }
        );
        return result;
    }

    /** @brief Coerces a text value into the C++ type of `Fd`. */
    template<class Fd>
    [[nodiscard]] std::expected<typename Inner<typename Fd::ValueType>::type, std::string>
    coerce(std::string_view raw) const
    {
        using V = typename Inner<typename Fd::ValueType>::type;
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
};

} // namespace behavior
