module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:pm_auth;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::pm_auth {

struct MerchantConnectorAccountIdValue
{
    std::string value{};

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }
};

struct PaymentIdValue
{
    std::string value{};

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }
};

struct PaymentMethodTypeValue
{
    std::string value{};

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }
};

struct PaymentMethodValue
{
    std::string value{};

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }
};

struct PaymentMethodAuthConnectorChoice
{
    PaymentMethodValue payment_method{};
    PaymentMethodTypeValue payment_method_type{};
    std::string connector_name{};
    MerchantConnectorAccountIdValue mca_id{};
};

class PmAuth : public core::behavior::Query<PmAuth>
{
public:
    std::string access_token{};
    std::optional<std::string> client_secret{};
    std::string connector{};
    std::string connector_name{};
    std::vector<PaymentMethodAuthConnectorChoice> enabled_payment_methods{};
    std::optional<std::string> language{};
    std::string link_token{};
    MerchantConnectorAccountIdValue mca_id{};
    PaymentIdValue payment_id{};
    PaymentMethodValue payment_method{};
    PaymentMethodTypeValue payment_method_type{};
    std::string public_token{};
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
    std::optional<std::string> payment_method_data{};
    std::optional<std::string> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> return_url{};
    uuids::uuid authentication_id{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<PmAuth>::audit_metadata(),
            core::behavior::Query<PmAuth>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"access_token", &PmAuth::access_token, serde::FieldOptions{}>{},
                serde::FieldMeta<"client_secret", &PmAuth::client_secret, serde::FieldOptions{}>{},
                serde::FieldMeta<"connector", &PmAuth::connector, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"connector_name", &PmAuth::connector_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enabled_payment_methods",
                    &PmAuth::enabled_payment_methods,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"language", &PmAuth::language, serde::FieldOptions{}>{},
                serde::FieldMeta<"link_token", &PmAuth::link_token, serde::FieldOptions{}>{},
                serde::FieldMeta<"mca_id", &PmAuth::mca_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_id", &PmAuth::payment_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_method", &PmAuth::payment_method, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &PmAuth::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"public_token", &PmAuth::public_token, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &PmAuth::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &PmAuth::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "count",
                    &PmAuth::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &PmAuth::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &PmAuth::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &PmAuth::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &PmAuth::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &PmAuth::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &PmAuth::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &PmAuth::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &PmAuth::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &PmAuth::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &PmAuth::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &PmAuth::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "amount",
                    &PmAuth::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &PmAuth::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "currency",
                    &PmAuth::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &PmAuth::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &PmAuth::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &PmAuth::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &PmAuth::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &PmAuth::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "email",
                    &PmAuth::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "name",
                    &PmAuth::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "phone",
                    &PmAuth::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &PmAuth::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "address",
                    &PmAuth::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "billing",
                    &PmAuth::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &PmAuth::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &PmAuth::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &PmAuth::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &PmAuth::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &PmAuth::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &PmAuth::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "link_token_create_request";
    }
};

} // namespace app::dto::pm_auth
