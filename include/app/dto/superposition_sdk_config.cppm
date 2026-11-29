module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:superposition_sdk_config;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::superposition_sdk_config {

// ─── helper enums / value types retained from the original DTO ───
enum class PaymentMethodCriteria
{
    CardNetwork,
    BankName,
    PaymentExperience,
};

class PaymentMethodTypeValue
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

class PaymentMethodValue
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

class SecretStringValue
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
enum class VaultingAction
{
    Tokenize,
    Skip,
};

class SdkCriteriaRule
{
public:
    void set_criteria_value(std::string value)
    {
        criteria_value = std::move(value);
    }

    [[nodiscard]] const std::string& get_criteria_value() const noexcept
    {
        return criteria_value;
    }

    void set_eligible_connectors(std::vector<std::string> value)
    {
        eligible_connectors = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_eligible_connectors() const noexcept
    {
        return eligible_connectors;
    }

    std::string criteria_value{};
    std::vector<std::string> eligible_connectors{};
};

class ProfileAccountConfig
{
public:
    void set_collect_shipping_details_from_wallet_connector(bool value)
    {
        collect_shipping_details_from_wallet_connector = std::move(value);
    }

    [[nodiscard]] const bool& get_collect_shipping_details_from_wallet_connector() const noexcept
    {
        return collect_shipping_details_from_wallet_connector;
    }

    void set_collect_billing_details_from_wallet_connector(bool value)
    {
        collect_billing_details_from_wallet_connector = std::move(value);
    }

    [[nodiscard]] const bool& get_collect_billing_details_from_wallet_connector() const noexcept
    {
        return collect_billing_details_from_wallet_connector;
    }

    void set_always_collect_billing_details_from_wallet_connector(bool value)
    {
        always_collect_billing_details_from_wallet_connector = std::move(value);
    }

    [[nodiscard]] const bool&
    get_always_collect_billing_details_from_wallet_connector() const noexcept
    {
        return always_collect_billing_details_from_wallet_connector;
    }

    void set_always_collect_shipping_details_from_wallet_connector(bool value)
    {
        always_collect_shipping_details_from_wallet_connector = std::move(value);
    }

    [[nodiscard]] const bool&
    get_always_collect_shipping_details_from_wallet_connector() const noexcept
    {
        return always_collect_shipping_details_from_wallet_connector;
    }

    void set_vaulting_action(VaultingAction value)
    {
        vaulting_action = std::move(value);
    }

    [[nodiscard]] const VaultingAction& get_vaulting_action() const noexcept
    {
        return vaulting_action;
    }

    bool collect_shipping_details_from_wallet_connector{};
    bool collect_billing_details_from_wallet_connector{};
    bool always_collect_billing_details_from_wallet_connector{};
    bool always_collect_shipping_details_from_wallet_connector{};
    VaultingAction vaulting_action{};
};

class SdkConfigRequest
{
public:
    void set_client_secret(std::optional<SecretStringValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretStringValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    std::optional<SecretStringValue> client_secret{};
};

class SdkPaymentMethodType
{
public:
    void set_payment_method_type(PaymentMethodTypeValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodTypeValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_criteria(std::optional<PaymentMethodCriteria> value)
    {
        payment_method_criteria = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodCriteria>&
    get_payment_method_criteria() const noexcept
    {
        return payment_method_criteria;
    }

    void set_criteria_rules(std::vector<SdkCriteriaRule> value)
    {
        criteria_rules = std::move(value);
    }

    [[nodiscard]] const std::vector<SdkCriteriaRule>& get_criteria_rules() const noexcept
    {
        return criteria_rules;
    }

    PaymentMethodTypeValue payment_method_type{};
    std::optional<PaymentMethodCriteria> payment_method_criteria{};
    std::vector<SdkCriteriaRule> criteria_rules{};
};

class SdkPaymentMethod
{
public:
    void set_payment_method(PaymentMethodValue value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_types(std::vector<SdkPaymentMethodType> value)
    {
        payment_method_types = std::move(value);
    }

    [[nodiscard]] const std::vector<SdkPaymentMethodType>& get_payment_method_types() const noexcept
    {
        return payment_method_types;
    }

    PaymentMethodValue payment_method{};
    std::vector<SdkPaymentMethodType> payment_method_types{};
};

class AccountConfig
{
public:
    void set_profile(ProfileAccountConfig value)
    {
        profile = std::move(value);
    }

    [[nodiscard]] const ProfileAccountConfig& get_profile() const noexcept
    {
        return profile;
    }

    ProfileAccountConfig profile{};
};

class Config
{
public:
    void set_contexts(serde::Value value)
    {
        contexts = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_contexts() const noexcept
    {
        return contexts;
    }

    void set_overrides(serde::Value value)
    {
        overrides = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_overrides() const noexcept
    {
        return overrides;
    }

    void set_default_configs(serde::Value value)
    {
        default_configs = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_default_configs() const noexcept
    {
        return default_configs;
    }

    void set_dimensions(serde::Value value)
    {
        dimensions = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_dimensions() const noexcept
    {
        return dimensions;
    }

    serde::Value contexts{serde::Value::Array{}};
    serde::Value overrides{serde::Value::Object{}};
    serde::Value default_configs{serde::Value::Object{}};
    serde::Value dimensions{serde::Value::Object{}};
};

// ─── unified model ───

class SuperpositionSdkConfig : public core::behavior::Query<SuperpositionSdkConfig>
{
public:
    AccountConfig account_config{};
    bool always_collect_billing_details_from_wallet_connector{};
    bool always_collect_shipping_details_from_wallet_connector{};
    bool collect_billing_details_from_wallet_connector{};
    bool collect_shipping_details_from_wallet_connector{};
    serde::Value context_used{};
    serde::Value contexts{serde::Value::Array{}};
    std::vector<SdkCriteriaRule> criteria_rules{};
    std::string criteria_value{};
    serde::Value default_configs{serde::Value::Object{}};
    serde::Value dimensions{serde::Value::Object{}};
    std::vector<std::string> eligible_connectors{};
    serde::Value overrides{serde::Value::Object{}};
    std::optional<PaymentMethodCriteria> payment_method_criteria{};
    std::vector<SdkPaymentMethodType> payment_method_types{};
    std::optional<std::vector<SdkPaymentMethod>> payment_methods{};
    ProfileAccountConfig profile{};
    Config raw_configs{};
    std::optional<serde::Value> resolved_configs{};
    std::string value{};
    VaultingAction vaulting_action{};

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
    std::optional<std::string> payment_method_data{};
    std::optional<std::string> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> return_url{};
    uuids::uuid authentication_id{};
    std::optional<std::string> payment_method_type{};
    std::optional<std::string> payment_method{};
    std::optional<std::string> client_secret{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<SuperpositionSdkConfig>::audit_metadata(),
            core::behavior::Query<SuperpositionSdkConfig>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "account_config",
                    &SuperpositionSdkConfig::account_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "always_collect_billing_details_from_wallet_connector",
                    &SuperpositionSdkConfig::always_collect_billing_details_from_wallet_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "always_collect_shipping_details_from_wallet_connector",
                    &SuperpositionSdkConfig::always_collect_shipping_details_from_wallet_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "collect_billing_details_from_wallet_connector",
                    &SuperpositionSdkConfig::collect_billing_details_from_wallet_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "collect_shipping_details_from_wallet_connector",
                    &SuperpositionSdkConfig::collect_shipping_details_from_wallet_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "context_used",
                    &SuperpositionSdkConfig::context_used,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "contexts",
                    &SuperpositionSdkConfig::contexts,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "criteria_rules",
                    &SuperpositionSdkConfig::criteria_rules,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "criteria_value",
                    &SuperpositionSdkConfig::criteria_value,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_configs",
                    &SuperpositionSdkConfig::default_configs,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "dimensions",
                    &SuperpositionSdkConfig::dimensions,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "eligible_connectors",
                    &SuperpositionSdkConfig::eligible_connectors,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "overrides",
                    &SuperpositionSdkConfig::overrides,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_criteria",
                    &SuperpositionSdkConfig::payment_method_criteria,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_types",
                    &SuperpositionSdkConfig::payment_method_types,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_methods",
                    &SuperpositionSdkConfig::payment_methods,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"profile", &SuperpositionSdkConfig::profile, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "raw_configs",
                    &SuperpositionSdkConfig::raw_configs,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "resolved_configs",
                    &SuperpositionSdkConfig::resolved_configs,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &SuperpositionSdkConfig::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "vaulting_action",
                    &SuperpositionSdkConfig::vaulting_action,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &SuperpositionSdkConfig::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "count",
                    &SuperpositionSdkConfig::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &SuperpositionSdkConfig::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &SuperpositionSdkConfig::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &SuperpositionSdkConfig::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &SuperpositionSdkConfig::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &SuperpositionSdkConfig::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &SuperpositionSdkConfig::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &SuperpositionSdkConfig::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "connector",
                    &SuperpositionSdkConfig::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &SuperpositionSdkConfig::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &SuperpositionSdkConfig::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &SuperpositionSdkConfig::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &SuperpositionSdkConfig::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "amount",
                    &SuperpositionSdkConfig::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &SuperpositionSdkConfig::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "currency",
                    &SuperpositionSdkConfig::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &SuperpositionSdkConfig::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &SuperpositionSdkConfig::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &SuperpositionSdkConfig::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &SuperpositionSdkConfig::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &SuperpositionSdkConfig::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "email",
                    &SuperpositionSdkConfig::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "name",
                    &SuperpositionSdkConfig::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "phone",
                    &SuperpositionSdkConfig::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &SuperpositionSdkConfig::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "address",
                    &SuperpositionSdkConfig::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "billing",
                    &SuperpositionSdkConfig::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &SuperpositionSdkConfig::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &SuperpositionSdkConfig::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &SuperpositionSdkConfig::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &SuperpositionSdkConfig::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &SuperpositionSdkConfig::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 53}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &SuperpositionSdkConfig::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 54}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &SuperpositionSdkConfig::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 99}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &SuperpositionSdkConfig::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 99}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &SuperpositionSdkConfig::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 99}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "sdk_config_request";
    }
};

} // namespace app::dto::superposition_sdk_config
