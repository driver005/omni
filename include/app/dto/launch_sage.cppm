module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:launch_sage;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::launch_sage {

// ─── helper enums / value types retained from the original DTO ───
class ScopeEntry
{
public:
    void set_entity_type(std::string value)
    {
        entity_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_entity_type() const noexcept
    {
        return entity_type;
    }

    void set_entity_id(std::string value)
    {
        entity_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_entity_id() const noexcept
    {
        return entity_id;
    }

    void set_path(std::unordered_map<std::string, std::string> value)
    {
        path = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::string>& get_path() const noexcept
    {
        return path;
    }

    void set_constraints(std::unordered_map<std::string, serde::Value> value)
    {
        constraints = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, serde::Value>&
    get_constraints() const noexcept
    {
        return constraints;
    }

    std::string entity_type{};
    std::string entity_id{};
    std::unordered_map<std::string, std::string> path{};
    std::unordered_map<std::string, serde::Value> constraints{};
};

// ─── unified model ───

class LaunchSage : public core::behavior::Query<LaunchSage>
{
public:
    std::unordered_map<std::string, serde::Value> constraints{};
    std::string entity_id{};
    std::string entity_type{};
    std::optional<std::string> expires_at{};
    std::string handoff_url{};
    std::string launch_merchant_id{};
    std::string launch_profile_id{};
    std::string org_id{};
    std::unordered_map<std::string, std::string> path{};
    std::string role{};
    std::vector<ScopeEntry> scope{};
    std::string source{};
    std::optional<std::string> subject_jti{};
    std::string user_id{};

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
            core::behavior::Audit<LaunchSage>::audit_metadata(),
            core::behavior::Query<LaunchSage>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"constraints", &LaunchSage::constraints, serde::FieldOptions{}>{},
                serde::FieldMeta<"entity_id", &LaunchSage::entity_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"entity_type", &LaunchSage::entity_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"expires_at", &LaunchSage::expires_at, serde::FieldOptions{}>{},
                serde::FieldMeta<"handoff_url", &LaunchSage::handoff_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "launch_merchant_id",
                    &LaunchSage::launch_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "launch_profile_id",
                    &LaunchSage::launch_profile_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"org_id", &LaunchSage::org_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"path", &LaunchSage::path, serde::FieldOptions{}>{},
                serde::FieldMeta<"role", &LaunchSage::role, serde::FieldOptions{}>{},
                serde::FieldMeta<"scope", &LaunchSage::scope, serde::FieldOptions{}>{},
                serde::FieldMeta<"source", &LaunchSage::source, serde::FieldOptions{}>{},
                serde::FieldMeta<"subject_jti", &LaunchSage::subject_jti, serde::FieldOptions{}>{},
                serde::FieldMeta<"user_id", &LaunchSage::user_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &LaunchSage::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "count",
                    &LaunchSage::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &LaunchSage::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &LaunchSage::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &LaunchSage::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &LaunchSage::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &LaunchSage::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &LaunchSage::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &LaunchSage::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "connector",
                    &LaunchSage::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &LaunchSage::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &LaunchSage::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &LaunchSage::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &LaunchSage::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "amount",
                    &LaunchSage::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &LaunchSage::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "currency",
                    &LaunchSage::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &LaunchSage::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &LaunchSage::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &LaunchSage::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &LaunchSage::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &LaunchSage::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "email",
                    &LaunchSage::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "name",
                    &LaunchSage::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "phone",
                    &LaunchSage::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &LaunchSage::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "address",
                    &LaunchSage::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "billing",
                    &LaunchSage::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &LaunchSage::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &LaunchSage::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &LaunchSage::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &LaunchSage::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &LaunchSage::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &LaunchSage::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &LaunchSage::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &LaunchSage::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &LaunchSage::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "launch_sage_response";
    }
};

} // namespace app::dto::launch_sage
