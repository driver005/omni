module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:three_ds_decision_rule;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::three_ds_decision_rule {

// ─── helper enums / value types retained from the original DTO ───
enum class ThreeDSDecision
{
    no_three_ds,
    challenge_requested,
    challenge_preferred,
    no_preference,
    three_ds_exemption_requested_tra,
    three_ds_exemption_requested_low_value,
    issuer_three_ds_exemption_requested,
};

class CardDiscoveryValue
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

class CardNetworkValue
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

class CountryValue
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

class CurrencyValue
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

class CustomerDeviceDisplaySizeValue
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

class CustomerDevicePlatformValue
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

class CustomerDeviceTypeValue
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

class MinorUnitValue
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

class RoutingIdValue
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

class AcquirerData
{
public:
    void set_country(std::optional<CountryValue> value)
    {
        country = std::move(value);
    }

    [[nodiscard]] const std::optional<CountryValue>& get_country() const noexcept
    {
        return country;
    }

    void set_fraud_rate(std::optional<double> value)
    {
        fraud_rate = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_fraud_rate() const noexcept
    {
        return fraud_rate;
    }

    std::optional<CountryValue> country{};
    std::optional<double> fraud_rate{};
};

class CustomerDeviceData
{
public:
    void set_platform(std::optional<CustomerDevicePlatformValue> value)
    {
        platform = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDevicePlatformValue>& get_platform() const noexcept
    {
        return platform;
    }

    void set_device_type(std::optional<CustomerDeviceTypeValue> value)
    {
        device_type = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDeviceTypeValue>& get_device_type() const noexcept
    {
        return device_type;
    }

    void set_display_size(std::optional<CustomerDeviceDisplaySizeValue> value)
    {
        display_size = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDeviceDisplaySizeValue>&
    get_display_size() const noexcept
    {
        return display_size;
    }

    std::optional<CustomerDevicePlatformValue> platform{};
    std::optional<CustomerDeviceTypeValue> device_type{};
    std::optional<CustomerDeviceDisplaySizeValue> display_size{};
};

class IssuerData
{
public:
    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    void set_country(std::optional<CountryValue> value)
    {
        country = std::move(value);
    }

    [[nodiscard]] const std::optional<CountryValue>& get_country() const noexcept
    {
        return country;
    }

    std::optional<std::string> name{};
    std::optional<CountryValue> country{};
};

class PaymentMethodMetaData
{
public:
    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_discovery(std::optional<CardDiscoveryValue> value)
    {
        card_discovery = std::move(value);
    }

    [[nodiscard]] const std::optional<CardDiscoveryValue>& get_card_discovery() const noexcept
    {
        return card_discovery;
    }

    std::optional<CardNetworkValue> card_network{};
    std::optional<CardDiscoveryValue> card_discovery{};
};

class PaymentData
{
public:
    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_card_bin(std::optional<std::string> value)
    {
        card_bin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_bin() const noexcept
    {
        return card_bin;
    }

    void set_extended_card_bin(std::optional<std::string> value)
    {
        extended_card_bin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_extended_card_bin() const noexcept
    {
        return extended_card_bin;
    }

    void set_business_country(std::optional<CountryValue> value)
    {
        business_country = std::move(value);
    }

    [[nodiscard]] const std::optional<CountryValue>& get_business_country() const noexcept
    {
        return business_country;
    }

    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::optional<std::string> card_bin{};
    std::optional<std::string> extended_card_bin{};
    std::optional<CountryValue> business_country{};
};

class ThreeDSDecisionWireName
{
public:
    [[nodiscard]] constexpr const char* operator()(ThreeDSDecision decision) const noexcept
    {
        switch (decision) {
            case ThreeDSDecision::no_three_ds:
                return "no_three_ds";
            case ThreeDSDecision::challenge_requested:
                return "challenge_requested";
            case ThreeDSDecision::challenge_preferred:
                return "challenge_preferred";
            case ThreeDSDecision::no_preference:
                return "no_preference";
            case ThreeDSDecision::three_ds_exemption_requested_tra:
                return "three_ds_exemption_requested_tra";
            case ThreeDSDecision::three_ds_exemption_requested_low_value:
                return "three_ds_exemption_requested_low_value";
            case ThreeDSDecision::issuer_three_ds_exemption_requested:
                return "issuer_three_ds_exemption_requested";
        }
        return "no_three_ds";
    }
};

// ─── unified model ───

class ThreeDsDecisionRule : public core::behavior::Query<ThreeDsDecisionRule>
{
public:
    std::optional<AcquirerData> acquirer{};
    std::optional<CountryValue> business_country{};
    std::optional<std::string> card_bin{};
    std::optional<CardDiscoveryValue> card_discovery{};
    std::optional<CountryValue> country{};
    std::optional<CustomerDeviceData> customer_device{};
    ThreeDSDecision decision{ThreeDSDecision::no_three_ds};
    std::optional<CustomerDeviceTypeValue> device_type{};
    std::optional<CustomerDeviceDisplaySizeValue> display_size{};
    std::optional<std::string> extended_card_bin{};
    std::optional<double> fraud_rate{};
    std::optional<IssuerData> issuer{};
    std::optional<serde::Value> metadata{};
    PaymentData payment{};
    std::optional<CustomerDevicePlatformValue> platform{};
    RoutingIdValue routing_id{};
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
    std::int64_t net_amount{};
    std::optional<std::string> surcharge_refund_amount{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<std::string> email{};
    std::optional<std::string> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<std::string> address{};
    std::optional<std::string> billing{};
    std::optional<std::string> shipping{};
    std::optional<std::string> payment_method_type{};
    std::optional<PaymentMethodMetaData> payment_method{};
    std::optional<std::string> payment_method_data{};
    std::optional<std::string> card_type{};
    std::optional<std::string> client_secret{};
    std::optional<std::string> return_url{};
    uuids::uuid authentication_id{};
    std::int64_t amount{};
    std::optional<std::string> currency{};
    std::optional<std::string> name{};
    std::optional<std::string> card_network{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<ThreeDsDecisionRule>::audit_metadata(),
            core::behavior::Query<ThreeDsDecisionRule>::query_metadata(),
            std::tuple{
                serde::
                    FieldMeta<"acquirer", &ThreeDsDecisionRule::acquirer, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_country",
                    &ThreeDsDecisionRule::business_country,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_bin", &ThreeDsDecisionRule::card_bin, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_discovery",
                    &ThreeDsDecisionRule::card_discovery,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"country", &ThreeDsDecisionRule::country, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_device",
                    &ThreeDsDecisionRule::customer_device,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"decision", &ThreeDsDecisionRule::decision, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "device_type",
                    &ThreeDsDecisionRule::device_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_size",
                    &ThreeDsDecisionRule::display_size,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "extended_card_bin",
                    &ThreeDsDecisionRule::extended_card_bin,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "fraud_rate",
                    &ThreeDsDecisionRule::fraud_rate,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"issuer", &ThreeDsDecisionRule::issuer, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"metadata", &ThreeDsDecisionRule::metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<"payment", &ThreeDsDecisionRule::payment, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"platform", &ThreeDsDecisionRule::platform, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_id",
                    &ThreeDsDecisionRule::routing_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &ThreeDsDecisionRule::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &ThreeDsDecisionRule::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "count",
                    &ThreeDsDecisionRule::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &ThreeDsDecisionRule::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &ThreeDsDecisionRule::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &ThreeDsDecisionRule::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &ThreeDsDecisionRule::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &ThreeDsDecisionRule::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &ThreeDsDecisionRule::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &ThreeDsDecisionRule::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "connector",
                    &ThreeDsDecisionRule::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &ThreeDsDecisionRule::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &ThreeDsDecisionRule::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &ThreeDsDecisionRule::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &ThreeDsDecisionRule::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &ThreeDsDecisionRule::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &ThreeDsDecisionRule::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &ThreeDsDecisionRule::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &ThreeDsDecisionRule::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &ThreeDsDecisionRule::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &ThreeDsDecisionRule::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "email",
                    &ThreeDsDecisionRule::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "phone",
                    &ThreeDsDecisionRule::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &ThreeDsDecisionRule::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "address",
                    &ThreeDsDecisionRule::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "billing",
                    &ThreeDsDecisionRule::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &ThreeDsDecisionRule::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &ThreeDsDecisionRule::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &ThreeDsDecisionRule::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &ThreeDsDecisionRule::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &ThreeDsDecisionRule::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &ThreeDsDecisionRule::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &ThreeDsDecisionRule::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &ThreeDsDecisionRule::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "amount",
                    &ThreeDsDecisionRule::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 99}>()>{},
                serde::FieldMeta<
                    "currency",
                    &ThreeDsDecisionRule::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 99}>()>{},
                serde::FieldMeta<
                    "name",
                    &ThreeDsDecisionRule::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 99}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &ThreeDsDecisionRule::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 99}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "payment_data";
    }
};

} // namespace app::dto::three_ds_decision_rule
