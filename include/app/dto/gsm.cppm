module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:gsm;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::gsm {

class RetryFeatureData
{
public:
    void set_step_up_possible(bool value)
    {
        step_up_possible = std::move(value);
    }

    [[nodiscard]] const bool& get_step_up_possible() const noexcept
    {
        return step_up_possible;
    }

    void set_clear_pan_possible(bool value)
    {
        clear_pan_possible = std::move(value);
    }

    [[nodiscard]] const bool& get_clear_pan_possible() const noexcept
    {
        return clear_pan_possible;
    }

    void set_alternate_network_possible(bool value)
    {
        alternate_network_possible = std::move(value);
    }

    [[nodiscard]] const bool& get_alternate_network_possible() const noexcept
    {
        return alternate_network_possible;
    }

    void set_decision(std::string value)
    {
        decision = std::move(value);
    }

    [[nodiscard]] const std::string& get_decision() const noexcept
    {
        return decision;
    }

    bool step_up_possible{};
    bool clear_pan_possible{};
    bool alternate_network_possible{};
    std::string decision{"do_default"};
};

class GsmFeatureData
{
public:
    void set_retry(RetryFeatureData value)
    {
        retry = std::move(value);
    }

    [[nodiscard]] const RetryFeatureData& get_retry() const noexcept
    {
        return retry;
    }

    RetryFeatureData retry{};
};

class Gsm : public core::behavior::Query<Gsm>
{
public:
    bool alternate_network_possible{};
    std::optional<bool> clear_pan_possible{};
    std::string code{};
    std::optional<std::string> decision{};
    std::optional<std::string> description{};
    std::optional<std::string> error_category{};
    std::optional<std::string> feature{};
    std::optional<GsmFeatureData> feature_data{};
    std::string flow{};
    bool gsm_rule_delete{};
    std::string message{};
    RetryFeatureData retry{};
    std::optional<std::string> router_error{};
    std::optional<std::string> standardised_code{};
    std::optional<std::string> status{};
    std::optional<bool> step_up_possible{};
    std::string sub_flow{};
    std::optional<std::string> user_guidance_message{};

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
            core::behavior::Audit<Gsm>::audit_metadata(),
            core::behavior::Query<Gsm>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "alternate_network_possible",
                    &Gsm::alternate_network_possible,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "clear_pan_possible",
                    &Gsm::clear_pan_possible,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"code", &Gsm::code, serde::FieldOptions{}>{},
                serde::FieldMeta<"decision", &Gsm::decision, serde::FieldOptions{}>{},
                serde::FieldMeta<"description", &Gsm::description, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_category", &Gsm::error_category, serde::FieldOptions{}>{},
                serde::FieldMeta<"feature", &Gsm::feature, serde::FieldOptions{}>{},
                serde::FieldMeta<"feature_data", &Gsm::feature_data, serde::FieldOptions{}>{},
                serde::FieldMeta<"flow", &Gsm::flow, serde::FieldOptions{}>{},
                serde::FieldMeta<"gsm_rule_delete", &Gsm::gsm_rule_delete, serde::FieldOptions{}>{},
                serde::FieldMeta<"message", &Gsm::message, serde::FieldOptions{}>{},
                serde::FieldMeta<"retry", &Gsm::retry, serde::FieldOptions{}>{},
                serde::FieldMeta<"router_error", &Gsm::router_error, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "standardised_code",
                    &Gsm::standardised_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Gsm::status, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"step_up_possible", &Gsm::step_up_possible, serde::FieldOptions{}>{},
                serde::FieldMeta<"sub_flow", &Gsm::sub_flow, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "user_guidance_message",
                    &Gsm::user_guidance_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Gsm::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "count",
                    &Gsm::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Gsm::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Gsm::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Gsm::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Gsm::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Gsm::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Gsm::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Gsm::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Gsm::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Gsm::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Gsm::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Gsm::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Gsm::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Gsm::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Gsm::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Gsm::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Gsm::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Gsm::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Gsm::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Gsm::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Gsm::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "email",
                    &Gsm::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "name",
                    &Gsm::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Gsm::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Gsm::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "address",
                    &Gsm::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Gsm::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Gsm::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Gsm::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Gsm::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Gsm::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Gsm::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 53}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Gsm::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 54}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Gsm::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 55}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Gsm::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 56}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Gsm::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 57}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "retry_feature_data";
    }
};

} // namespace app::dto::gsm
