module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:unreferenced_refund;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::unreferenced_refund {

class CardNumberValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class CurrencyValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MerchantConnectorAccountIdValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MinorUnitValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class ProfileIdValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class RecipientPaymentMethodData
{
    Card
};

class RelayErrorValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class RelayIdValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class RelayStatusValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

// ─── unified model ───
class UnreferencedRefund : public core::behavior::Query<UnreferencedRefund>
{
public:
    std::string value{};
    CardNumberValue card_number{};
    std::string card_exp_month{};
    std::string card_exp_year{};
    std::optional<std::string> card_holder_name{};
    MinorUnitValue amount{};
    CurrencyValue currency{};
    MerchantConnectorAccountIdValue connector_id{};
    std::optional<std::string> customer_id{};
    uuids::uuid connector_resource_id{};
    RecipientPaymentMethodData recipient_payment_method_data{};
    RelayStatusValue status{};
    std::string connector{};
    std::optional<std::string> connector_reference_id{};
    ProfileIdValue profile_id{};
    std::optional<RelayErrorValue> error{};
    std::optional<std::string> raw_connector_response{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
    uuids::uuid merchant_id{};
    uuids::uuid merchant_reference_id{};
    std::optional<std::string> merchant_name{};
    uuids::uuid merchant_connector_id{};
    uuids::uuid attempt_id{};
    uuids::uuid connector_transaction_id{};
    uuids::uuid connector_refund_id{};
    std::int64_t net_amount{};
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
            core::behavior::Audit<UnreferencedRefund>::audit_metadata(),
            core::behavior::Query<UnreferencedRefund>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &UnreferencedRefund::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_number",
                    &UnreferencedRefund::card_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_exp_month",
                    &UnreferencedRefund::card_exp_month,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_exp_year",
                    &UnreferencedRefund::card_exp_year,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_holder_name",
                    &UnreferencedRefund::card_holder_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &UnreferencedRefund::amount, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"currency", &UnreferencedRefund::currency, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_id",
                    &UnreferencedRefund::connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_id",
                    &UnreferencedRefund::customer_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_resource_id",
                    &UnreferencedRefund::connector_resource_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recipient_payment_method_data",
                    &UnreferencedRefund::recipient_payment_method_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &UnreferencedRefund::status, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"connector", &UnreferencedRefund::connector, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_reference_id",
                    &UnreferencedRefund::connector_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "profile_id",
                    &UnreferencedRefund::profile_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"error", &UnreferencedRefund::error, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "raw_connector_response",
                    &UnreferencedRefund::raw_connector_response,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &UnreferencedRefund::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "count",
                    &UnreferencedRefund::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &UnreferencedRefund::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &UnreferencedRefund::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &UnreferencedRefund::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &UnreferencedRefund::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &UnreferencedRefund::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &UnreferencedRefund::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &UnreferencedRefund::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &UnreferencedRefund::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &UnreferencedRefund::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &UnreferencedRefund::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &UnreferencedRefund::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &UnreferencedRefund::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &UnreferencedRefund::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &UnreferencedRefund::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &UnreferencedRefund::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "email",
                    &UnreferencedRefund::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "name",
                    &UnreferencedRefund::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "phone",
                    &UnreferencedRefund::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &UnreferencedRefund::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "address",
                    &UnreferencedRefund::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "billing",
                    &UnreferencedRefund::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &UnreferencedRefund::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &UnreferencedRefund::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &UnreferencedRefund::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &UnreferencedRefund::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &UnreferencedRefund::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &UnreferencedRefund::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &UnreferencedRefund::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &UnreferencedRefund::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &UnreferencedRefund::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "unreferenced_refund_request";
    }
};

} // namespace app::dto::unreferenced_refund
