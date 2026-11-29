module;
#define UUID_SYSTEM_GENERATOR
#include <simdjson.h>
#include <toml++/toml.hpp>
#include <uuid.h>
export module app_dto:api_keys;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::api_keys {

/**
 * @brief Untagged `ApiKeyExpiration` mirror of api_models/src/api_keys.rs:168-233.
 * Wire form is a plain JSON string: `"never"` or an ISO-8601 datetime.
 */
class ApiKeyExpiration
{
public:
    ApiKeyExpiration() = default;

    [[nodiscard]] static ApiKeyExpiration never()
    {
        return ApiKeyExpiration{"never"};
    }

    [[nodiscard]] static ApiKeyExpiration at(std::string datetime)
    {
        return ApiKeyExpiration{std::move(datetime)};
    }

    [[nodiscard]] const std::string& value() const noexcept
    {
        return m_value;
    }

    [[nodiscard]] bool is_never() const noexcept
    {
        return m_value == "never";
    }

private:
    explicit ApiKeyExpiration(std::string value) :
        m_value{std::move(value)}
    {
    }

    std::string m_value{"never"};
};

class ApiKeyIdValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MerchantIdValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class PrimitiveDateTimeValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class ApiKeys : public core::behavior::Query<ApiKeys>
{
public:
    std::string api_key{};
    PrimitiveDateTimeValue created{};
    std::optional<std::string> description{};
    std::optional<ApiKeyExpiration> expiration{};
    uuids::uuid key_id{};
    std::string prefix{};
    bool revoked{};
    std::string value{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
    uuids::uuid merchant_id{};
    uuids::uuid profile_id{};
    uuids::uuid customer_id{};
    uuids::uuid merchant_reference_id{};
    std::optional<std::string> merchant_name{};
    std::optional<std::string> connector{};
    uuids::uuid merchant_connector_id{};
    uuids::uuid attempt_id{};
    uuids::uuid connector_transaction_id{};
    uuids::uuid connector_refund_id{};
    std::int64_t amount{};
    std::int64_t net_amount{};
    std::optional<std::string> currency{};
    std::optional<std::string> surcharge_refund_amount{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<std::string> email{};
    std::optional<std::string> name{};
    std::optional<std::string> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<std::string> address{};
    std::optional<std::string> billing{};
    std::optional<std::string> shipping{};
    std::optional<std::string> payment_method_type{};
    std::optional<std::string> payment_method{};
    std::optional<std::string> payment_method_data{};
    std::optional<std::string> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> client_secret{};
    std::optional<std::string> return_url{};
    uuids::uuid authentication_id{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<ApiKeys>::audit_metadata(),
            core::behavior::Query<ApiKeys>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"api_key", &ApiKeys::api_key, serde::FieldOptions{}>{},
                serde::FieldMeta<"created", &ApiKeys::created, serde::FieldOptions{}>{},
                serde::FieldMeta<"description", &ApiKeys::description, serde::FieldOptions{}>{},
                serde::FieldMeta<"expiration", &ApiKeys::expiration, serde::FieldOptions{}>{},
                serde::FieldMeta<"key_id", &ApiKeys::key_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"prefix", &ApiKeys::prefix, serde::FieldOptions{}>{},
                serde::FieldMeta<"revoked", &ApiKeys::revoked, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &ApiKeys::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &ApiKeys::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "count",
                    &ApiKeys::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &ApiKeys::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &ApiKeys::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &ApiKeys::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &ApiKeys::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &ApiKeys::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &ApiKeys::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &ApiKeys::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "connector",
                    &ApiKeys::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &ApiKeys::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &ApiKeys::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &ApiKeys::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &ApiKeys::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "amount",
                    &ApiKeys::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &ApiKeys::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "currency",
                    &ApiKeys::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &ApiKeys::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &ApiKeys::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &ApiKeys::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &ApiKeys::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &ApiKeys::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "email",
                    &ApiKeys::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "name",
                    &ApiKeys::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "phone",
                    &ApiKeys::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &ApiKeys::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "address",
                    &ApiKeys::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "billing",
                    &ApiKeys::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &ApiKeys::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &ApiKeys::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &ApiKeys::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &ApiKeys::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &ApiKeys::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &ApiKeys::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &ApiKeys::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &ApiKeys::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &ApiKeys::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "api_key_id_value";
    }
};

} // namespace app::dto::api_keys

// ── Exact upstream wire converters (api_models/src/api_keys.rs:28-104) ─────────
// Upstream key_id/merchant_id are plain strings, `created` is an iso8601
// primitive datetime, and expiration is an untagged string. The local wrapper
// value objects are reduced to those plain strings on the wire.

template<>
struct serde::FieldConverter<app::dto::api_keys::ApiKeyIdValue>
{
    using rfl_type = std::string;

    static rfl_type to_rfl(const app::dto::api_keys::ApiKeyIdValue& v)
    {
        return v.get_value();
    }

    static app::dto::api_keys::ApiKeyIdValue from_rfl(const rfl_type& v)
    {
        app::dto::api_keys::ApiKeyIdValue out;
        out.set_value(v);
        return out;
    }

    static simdjson::error_code
    from_simdjson(simdjson::ondemand::value& j, app::dto::api_keys::ApiKeyIdValue& out)
    {
        std::string_view s;
        if (auto ec = j.get_string().get(s); ec) {
            return ec;
        }
        out.set_value(std::string{s});
        return simdjson::SUCCESS;
    }

    static std::expected<app::dto::api_keys::ApiKeyIdValue, std::string>
    from_toml(const toml::table& table, std::string_view name)
    {
        auto v = table[name].value<std::string>();
        if (!v) {
            return std::unexpected{std::format("missing field '{}'", name)};
        }
        app::dto::api_keys::ApiKeyIdValue out;
        out.set_value(*v);
        return out;
    }
};

template<>
struct serde::FieldConverter<app::dto::api_keys::MerchantIdValue>
{
    using rfl_type = std::string;

    static rfl_type to_rfl(const app::dto::api_keys::MerchantIdValue& v)
    {
        return v.get_value();
    }

    static app::dto::api_keys::MerchantIdValue from_rfl(const rfl_type& v)
    {
        app::dto::api_keys::MerchantIdValue out;
        out.set_value(v);
        return out;
    }

    static simdjson::error_code
    from_simdjson(simdjson::ondemand::value& j, app::dto::api_keys::MerchantIdValue& out)
    {
        std::string_view s;
        if (auto ec = j.get_string().get(s); ec) {
            return ec;
        }
        out.set_value(std::string{s});
        return simdjson::SUCCESS;
    }

    static std::expected<app::dto::api_keys::MerchantIdValue, std::string>
    from_toml(const toml::table& table, std::string_view name)
    {
        auto v = table[name].value<std::string>();
        if (!v) {
            return std::unexpected{std::format("missing field '{}'", name)};
        }
        app::dto::api_keys::MerchantIdValue out;
        out.set_value(*v);
        return out;
    }
};

template<>
struct serde::FieldConverter<app::dto::api_keys::PrimitiveDateTimeValue>
{
    using rfl_type = std::string;

    static rfl_type to_rfl(const app::dto::api_keys::PrimitiveDateTimeValue& v)
    {
        return v.get_value();
    }

    static app::dto::api_keys::PrimitiveDateTimeValue from_rfl(const rfl_type& v)
    {
        app::dto::api_keys::PrimitiveDateTimeValue out;
        out.set_value(v);
        return out;
    }

    static simdjson::error_code
    from_simdjson(simdjson::ondemand::value& j, app::dto::api_keys::PrimitiveDateTimeValue& out)
    {
        std::string_view s;
        if (auto ec = j.get_string().get(s); ec) {
            return ec;
        }
        out.set_value(std::string{s});
        return simdjson::SUCCESS;
    }

    static std::expected<app::dto::api_keys::PrimitiveDateTimeValue, std::string>
    from_toml(const toml::table& table, std::string_view name)
    {
        auto v = table[name].value<std::string>();
        if (!v) {
            return std::unexpected{std::format("missing field '{}'", name)};
        }
        app::dto::api_keys::PrimitiveDateTimeValue out;
        out.set_value(*v);
        return out;
    }
};

template<>
struct serde::FieldConverter<app::dto::api_keys::ApiKeyExpiration>
{
    using rfl_type = std::string;

    static rfl_type to_rfl(const app::dto::api_keys::ApiKeyExpiration& v)
    {
        return v.value();
    }

    static app::dto::api_keys::ApiKeyExpiration from_rfl(const rfl_type& v)
    {
        return v == "never" ? app::dto::api_keys::ApiKeyExpiration::never()
                            : app::dto::api_keys::ApiKeyExpiration::at(v);
    }

    static simdjson::error_code
    from_simdjson(simdjson::ondemand::value& j, app::dto::api_keys::ApiKeyExpiration& out)
    {
        std::string_view s;
        if (auto ec = j.get_string().get(s); ec) {
            return ec;
        }
        out = from_rfl(std::string{s});
        return simdjson::SUCCESS;
    }

    static std::expected<app::dto::api_keys::ApiKeyExpiration, std::string>
    from_toml(const toml::table& table, std::string_view name)
    {
        auto v = table[name].value<std::string>();
        if (!v) {
            return std::unexpected{std::format("missing field '{}'", name)};
        }
        return from_rfl(*v);
    }
};

template<>
struct serde::FieldConverter<std::optional<app::dto::api_keys::ApiKeyExpiration>>
{
    using rfl_type = std::optional<std::string>;

    static rfl_type to_rfl(const std::optional<app::dto::api_keys::ApiKeyExpiration>& v)
    {
        return v ? std::optional<std::string>{v->value()} : std::nullopt;
    }

    static std::optional<app::dto::api_keys::ApiKeyExpiration> from_rfl(const rfl_type& v)
    {
        if (!v) {
            return std::nullopt;
        }
        return *v == "never" ? app::dto::api_keys::ApiKeyExpiration::never()
                             : app::dto::api_keys::ApiKeyExpiration::at(*v);
    }

    static simdjson::error_code from_simdjson(
        simdjson::ondemand::value& j,
        std::optional<app::dto::api_keys::ApiKeyExpiration>& out
    )
    {
        if (j.is_null()) {
            out = std::nullopt;
            return simdjson::SUCCESS;
        }
        std::string_view s;
        if (auto ec = j.get_string().get(s); ec) {
            return ec;
        }
        out = from_rfl(std::string{s});
        return simdjson::SUCCESS;
    }

    static std::expected<std::optional<app::dto::api_keys::ApiKeyExpiration>, std::string>
    from_toml(const toml::table& table, std::string_view name)
    {
        auto v = table[name].value<std::string>();
        if (!v) {
            return std::nullopt;
        }
        return from_rfl(*v);
    }
};
