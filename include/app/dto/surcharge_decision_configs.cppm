module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:surcharge_decision_configs;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::surcharge_decision_configs {

class MerchantSurchargeConfigs
{
public:
    void set_show_surcharge_breakup_screen(std::optional<bool> value)
    {
        show_surcharge_breakup_screen = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_show_surcharge_breakup_screen() const noexcept
    {
        return show_surcharge_breakup_screen;
    }

    std::optional<bool> show_surcharge_breakup_screen{};
};

class PercentageValue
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

class ProgramValue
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

enum class SurchargeOutput
{
    Fixed,
    Rate,
};

class SurchargeDetailsOutput
{
public:
    void set_surcharge(SurchargeOutput value)
    {
        surcharge = std::move(value);
    }

    [[nodiscard]] const SurchargeOutput& get_surcharge() const noexcept
    {
        return surcharge;
    }

    void set_tax_on_surcharge(std::optional<PercentageValue> value)
    {
        tax_on_surcharge = std::move(value);
    }

    [[nodiscard]] const std::optional<PercentageValue>& get_tax_on_surcharge() const noexcept
    {
        return tax_on_surcharge;
    }

    SurchargeOutput surcharge{};
    std::optional<PercentageValue> tax_on_surcharge{};
};

// ─── unified model ───
class SurchargeDecisionConfigs : public core::behavior::Query<SurchargeDecisionConfigs>
{
public:
    std::optional<bool> show_surcharge_breakup_screen{};
    std::string value{};
    std::optional<std::string> name{};
    MerchantSurchargeConfigs merchant_surcharge_configs{};
    std::optional<ProgramValue> algorithm{};
    std::int64_t modified_at{};
    SurchargeOutput surcharge{};
    std::optional<PercentageValue> tax_on_surcharge{};
    std::optional<SurchargeDetailsOutput> surcharge_details{};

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
            core::behavior::Audit<SurchargeDecisionConfigs>::audit_metadata(),
            core::behavior::Query<SurchargeDecisionConfigs>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "show_surcharge_breakup_screen",
                    &SurchargeDecisionConfigs::show_surcharge_breakup_screen,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"value", &SurchargeDecisionConfigs::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &SurchargeDecisionConfigs::name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_surcharge_configs",
                    &SurchargeDecisionConfigs::merchant_surcharge_configs,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "algorithm",
                    &SurchargeDecisionConfigs::algorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "modified_at",
                    &SurchargeDecisionConfigs::modified_at,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge",
                    &SurchargeDecisionConfigs::surcharge,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "tax_on_surcharge",
                    &SurchargeDecisionConfigs::tax_on_surcharge,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge_details",
                    &SurchargeDecisionConfigs::surcharge_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &SurchargeDecisionConfigs::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "count",
                    &SurchargeDecisionConfigs::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &SurchargeDecisionConfigs::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &SurchargeDecisionConfigs::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &SurchargeDecisionConfigs::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &SurchargeDecisionConfigs::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &SurchargeDecisionConfigs::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &SurchargeDecisionConfigs::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &SurchargeDecisionConfigs::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "connector",
                    &SurchargeDecisionConfigs::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &SurchargeDecisionConfigs::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &SurchargeDecisionConfigs::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &SurchargeDecisionConfigs::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &SurchargeDecisionConfigs::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "amount",
                    &SurchargeDecisionConfigs::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &SurchargeDecisionConfigs::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "currency",
                    &SurchargeDecisionConfigs::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &SurchargeDecisionConfigs::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &SurchargeDecisionConfigs::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &SurchargeDecisionConfigs::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &SurchargeDecisionConfigs::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &SurchargeDecisionConfigs::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "email",
                    &SurchargeDecisionConfigs::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "phone",
                    &SurchargeDecisionConfigs::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &SurchargeDecisionConfigs::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "address",
                    &SurchargeDecisionConfigs::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "billing",
                    &SurchargeDecisionConfigs::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &SurchargeDecisionConfigs::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &SurchargeDecisionConfigs::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &SurchargeDecisionConfigs::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &SurchargeDecisionConfigs::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &SurchargeDecisionConfigs::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &SurchargeDecisionConfigs::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &SurchargeDecisionConfigs::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &SurchargeDecisionConfigs::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &SurchargeDecisionConfigs::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "merchant_surcharge_configs";
    }
};

} // namespace app::dto::surcharge_decision_configs
