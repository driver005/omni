module;
#define UUID_SYSTEM_GENERATOR
#include <simdjson.h>
#include <toml++/toml.hpp>
#include <uuid.h>
export module app_dto:external_service_auth;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::external_service_auth {

/** @brief Upstream ValidatingService (api_models/external_service_auth.rs:18-23). */
enum class ValidatingService
{
    OfferEngine,
};

class ExternalServiceAuth : public core::behavior::Query<ExternalServiceAuth>
{
public:
    std::string context{};
    std::string email{};
    std::string merchant_id{};
    std::string name{};
    std::vector<std::string> permissions{};
    ValidatingService service{};
    std::string token{};
    std::string user_id{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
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
            core::behavior::Audit<ExternalServiceAuth>::audit_metadata(),
            core::behavior::Query<ExternalServiceAuth>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"context", &ExternalServiceAuth::context, serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &ExternalServiceAuth::email, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_id",
                    &ExternalServiceAuth::merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &ExternalServiceAuth::name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "permissions",
                    &ExternalServiceAuth::permissions,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"service", &ExternalServiceAuth::service, serde::FieldOptions{}>{},
                serde::FieldMeta<"token", &ExternalServiceAuth::token, serde::FieldOptions{}>{},
                serde::FieldMeta<"user_id", &ExternalServiceAuth::user_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &ExternalServiceAuth::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 8}>()>{},
                serde::FieldMeta<
                    "count",
                    &ExternalServiceAuth::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &ExternalServiceAuth::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &ExternalServiceAuth::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &ExternalServiceAuth::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &ExternalServiceAuth::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &ExternalServiceAuth::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &ExternalServiceAuth::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "connector",
                    &ExternalServiceAuth::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &ExternalServiceAuth::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &ExternalServiceAuth::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &ExternalServiceAuth::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &ExternalServiceAuth::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "amount",
                    &ExternalServiceAuth::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &ExternalServiceAuth::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "currency",
                    &ExternalServiceAuth::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &ExternalServiceAuth::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &ExternalServiceAuth::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &ExternalServiceAuth::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &ExternalServiceAuth::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &ExternalServiceAuth::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "phone",
                    &ExternalServiceAuth::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &ExternalServiceAuth::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "address",
                    &ExternalServiceAuth::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "billing",
                    &ExternalServiceAuth::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &ExternalServiceAuth::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &ExternalServiceAuth::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &ExternalServiceAuth::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &ExternalServiceAuth::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &ExternalServiceAuth::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &ExternalServiceAuth::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &ExternalServiceAuth::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &ExternalServiceAuth::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &ExternalServiceAuth::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "external_token_response";
    }
};

} // namespace app::dto::external_service_auth

// ValidatingService is snake_case on the wire ("offer_engine").
template<>
struct serde::FieldConverter<app::dto::external_service_auth::ValidatingService>
{
    using Enum = app::dto::external_service_auth::ValidatingService;
    using rfl_type = std::string;

    [[nodiscard]] static rfl_type to_rfl(const Enum& value)
    {
        switch (value) {
            case Enum::OfferEngine:
                return "offer_engine";
        }
        return "offer_engine";
    }

    [[nodiscard]] static Enum from_rfl(const rfl_type& value)
    {
        if (value == "offer_engine") {
            return Enum::OfferEngine;
        }
        return Enum::OfferEngine;
    }

    static simdjson::error_code from_simdjson(simdjson::ondemand::value& json_value, Enum& out)
    {
        std::string_view string_value;
        if (auto ec = json_value.get_string().get(string_value); ec) {
            return ec;
        }
        if (string_value == "offer_engine") {
            out = Enum::OfferEngine;
            return simdjson::SUCCESS;
        }
        return simdjson::INCORRECT_TYPE;
    }

    [[nodiscard]] static std::expected<Enum, std::string>
    from_toml(const toml::table& table, std::string_view field_name)
    {
        const auto string_value = table[field_name].value<std::string>();
        if (!string_value) {
            return std::unexpected{std::format("missing field '{}'", field_name)};
        }
        if (*string_value == "offer_engine") {
            return Enum::OfferEngine;
        }
        return std::unexpected{
            std::format("invalid ValidatingService '{}' for field '{}'", *string_value, field_name)
        };
    }
};
