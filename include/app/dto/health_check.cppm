module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:health_check;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::health_check {

// ─── helper enums / value types retained from the original DTO ───
enum class HealthCheckServices
{
    DynamicRoutingService,
};
enum class HealthState
{
    Running,
    Error,
    NotApplicable,
};

// ─── unified model ───

class HealthCheck : public core::behavior::Query<HealthCheck>
{
public:
    bool analytics{};
    bool database{};
    bool decision_engine{};
    std::unordered_map<std::string, bool> grpc_health_check{};
    bool opensearch{};
    bool outgoing_request{};
    bool redis{};
    std::optional<bool> unified_connector_service{};
    std::optional<bool> vault{};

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
            core::behavior::Audit<HealthCheck>::audit_metadata(),
            core::behavior::Query<HealthCheck>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"analytics", &HealthCheck::analytics, serde::FieldOptions{}>{},
                serde::FieldMeta<"database", &HealthCheck::database, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "decision_engine",
                    &HealthCheck::decision_engine,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "grpc_health_check",
                    &HealthCheck::grpc_health_check,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"opensearch", &HealthCheck::opensearch, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "outgoing_request",
                    &HealthCheck::outgoing_request,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"redis", &HealthCheck::redis, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unified_connector_service",
                    &HealthCheck::unified_connector_service,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"vault", &HealthCheck::vault, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &HealthCheck::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "count",
                    &HealthCheck::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &HealthCheck::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &HealthCheck::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &HealthCheck::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &HealthCheck::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &HealthCheck::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &HealthCheck::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &HealthCheck::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "connector",
                    &HealthCheck::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &HealthCheck::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &HealthCheck::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &HealthCheck::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &HealthCheck::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "amount",
                    &HealthCheck::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &HealthCheck::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "currency",
                    &HealthCheck::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &HealthCheck::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &HealthCheck::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &HealthCheck::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &HealthCheck::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &HealthCheck::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "email",
                    &HealthCheck::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "name",
                    &HealthCheck::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "phone",
                    &HealthCheck::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &HealthCheck::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "address",
                    &HealthCheck::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "billing",
                    &HealthCheck::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &HealthCheck::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &HealthCheck::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &HealthCheck::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &HealthCheck::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &HealthCheck::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &HealthCheck::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &HealthCheck::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &HealthCheck::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &HealthCheck::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "routerhealthcheckresponse";
    }
};

} // namespace app::dto::health_check
