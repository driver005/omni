module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:proxy;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::proxy {

class SecretSerdeValueValue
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

class Headers
{
public:
    void set_value(std::unordered_map<std::string, std::string> v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::string>& get_value() const noexcept
    {
        return value;
    }

    std::unordered_map<std::string, std::string> value{};
};

class MethodValue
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

enum class ProxyResponseBody
{
    Json,
    Text,
};

class SafeOutboundUrlValue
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

enum class TokenType
{
    TokenizationId,
    PaymentMethodId,
    VolatilePaymentMethodId,
    PaymentMethodToken,
};

class Proxy : public core::behavior::Query<Proxy>
{
public:
    SafeOutboundUrlValue destination_url{};
    Headers headers{};
    MethodValue method{};
    serde::Value request_body{};
    ProxyResponseBody response{};
    Headers response_headers{};
    std::uint16_t status_code{};
    std::string token{};
    TokenType token_type{};
    SecretSerdeValueValue value{};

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
            core::behavior::Audit<Proxy>::audit_metadata(),
            core::behavior::Query<Proxy>::query_metadata(),
            std::tuple{
                serde::
                    FieldMeta<"destination_url", &Proxy::destination_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"headers", &Proxy::headers, serde::FieldOptions{}>{},
                serde::FieldMeta<"method", &Proxy::method, serde::FieldOptions{}>{},
                serde::FieldMeta<"request_body", &Proxy::request_body, serde::FieldOptions{}>{},
                serde::FieldMeta<"response", &Proxy::response, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "response_headers",
                    &Proxy::response_headers,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status_code", &Proxy::status_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"token", &Proxy::token, serde::FieldOptions{}>{},
                serde::FieldMeta<"token_type", &Proxy::token_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Proxy::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Proxy::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "count",
                    &Proxy::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Proxy::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Proxy::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Proxy::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Proxy::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Proxy::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Proxy::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Proxy::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Proxy::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Proxy::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Proxy::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Proxy::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Proxy::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Proxy::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Proxy::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Proxy::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Proxy::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Proxy::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Proxy::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Proxy::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Proxy::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "email",
                    &Proxy::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "name",
                    &Proxy::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Proxy::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Proxy::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "address",
                    &Proxy::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Proxy::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Proxy::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Proxy::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Proxy::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Proxy::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Proxy::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Proxy::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Proxy::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Proxy::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Proxy::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "headers";
    }
};

} // namespace app::dto::proxy
