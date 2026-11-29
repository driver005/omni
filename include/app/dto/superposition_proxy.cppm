module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:superposition_proxy;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::superposition_proxy {


class ResolveExplanationEntry
{
public:
    void set_context_id(std::string value)
    {
        context_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_context_id() const noexcept
    {
        return context_id;
    }

    void set_condition(serde::Value value)
    {
        condition = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_condition() const noexcept
    {
        return condition;
    }

    void set_override_id(std::string value)
    {
        override_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_override_id() const noexcept
    {
        return override_id;
    }

    void set_value_before(serde::Value value)
    {
        value_before = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_value_before() const noexcept
    {
        return value_before;
    }

    void set_value_after(serde::Value value)
    {
        value_after = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_value_after() const noexcept
    {
        return value_after;
    }

    std::string context_id{};
    serde::Value condition{};
    std::string override_id{};
    serde::Value value_before{};
    serde::Value value_after{};
};

class ResolvedConfigEntry
{
public:
    void set_description(std::string value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::string& get_description() const noexcept
    {
        return description;
    }

    void set_schema(serde::Value value)
    {
        schema = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_schema() const noexcept
    {
        return schema;
    }

    void set_value(serde::Value value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_value() const noexcept
    {
        return value;
    }

    std::string description{};
    serde::Value schema{};
    serde::Value value{};
};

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

// ─── unified model ───
class SuperpositionProxy : public core::behavior::Query<SuperpositionProxy>
{
public:
    std::string table_name_value{};
    std::string user_name{};
    std::string timestamp{};
    std::string action{};
    std::optional<serde::Value> original_data{};
    std::optional<serde::Value> new_data{};
    std::string query{};
    SecretSerdeValueValue value{};
    serde::Value override_{};
    std::string override_id{};
    std::string weight{};
    std::string description{};
    std::string change_reason{};
    std::string created_by{};
    std::string last_modified_at{};
    std::string last_modified_by{};
    std::string key{};
    serde::Value schema{};
    std::optional<std::string> value_validation_function_name{};
    std::optional<std::string> value_compute_function_name{};
    std::string dimension{};
    std::int32_t position{};
    serde::Value dependency_graph{};
    serde::Value dimension_type{};
    bool mandatory{};
    std::int32_t total_pages{};
    std::int32_t total_items{};
    std::vector<std::string> data{};
    std::string context_id{};
    serde::Value condition{};
    serde::Value value_before{};
    serde::Value value_after{};
    std::vector<ResolveExplanationEntry> timeline{};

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
            core::behavior::Audit<SuperpositionProxy>::audit_metadata(),
            core::behavior::Query<SuperpositionProxy>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "table_name",
                    &SuperpositionProxy::table_name_value,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{
                            serde::WireView::get,
                            0,
                            serde::FieldWireName{"table_name"}
                        }>()>{},
                serde::
                    FieldMeta<"user_name", &SuperpositionProxy::user_name, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"timestamp", &SuperpositionProxy::timestamp, serde::FieldOptions{}>{},
                serde::FieldMeta<"action", &SuperpositionProxy::action, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "original_data",
                    &SuperpositionProxy::original_data,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"new_data", &SuperpositionProxy::new_data, serde::FieldOptions{}>{},
                serde::FieldMeta<"query", &SuperpositionProxy::query, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &SuperpositionProxy::value, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"override_", &SuperpositionProxy::override_, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "override_id",
                    &SuperpositionProxy::override_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"weight", &SuperpositionProxy::weight, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "description",
                    &SuperpositionProxy::description,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "change_reason",
                    &SuperpositionProxy::change_reason,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "created_by",
                    &SuperpositionProxy::created_by,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "last_modified_at",
                    &SuperpositionProxy::last_modified_at,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "last_modified_by",
                    &SuperpositionProxy::last_modified_by,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"key", &SuperpositionProxy::key, serde::FieldOptions{}>{},
                serde::FieldMeta<"schema", &SuperpositionProxy::schema, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "value_validation_function_name",
                    &SuperpositionProxy::value_validation_function_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "value_compute_function_name",
                    &SuperpositionProxy::value_compute_function_name,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"dimension", &SuperpositionProxy::dimension, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"position", &SuperpositionProxy::position, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "dependency_graph",
                    &SuperpositionProxy::dependency_graph,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "dimension_type",
                    &SuperpositionProxy::dimension_type,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"mandatory", &SuperpositionProxy::mandatory, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_pages",
                    &SuperpositionProxy::total_pages,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_items",
                    &SuperpositionProxy::total_items,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"data", &SuperpositionProxy::data, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "context_id",
                    &SuperpositionProxy::context_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"condition", &SuperpositionProxy::condition, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "value_before",
                    &SuperpositionProxy::value_before,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "value_after",
                    &SuperpositionProxy::value_after,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"timeline", &SuperpositionProxy::timeline, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "count",
                    &SuperpositionProxy::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &SuperpositionProxy::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &SuperpositionProxy::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &SuperpositionProxy::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &SuperpositionProxy::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &SuperpositionProxy::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &SuperpositionProxy::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &SuperpositionProxy::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "connector",
                    &SuperpositionProxy::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &SuperpositionProxy::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &SuperpositionProxy::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &SuperpositionProxy::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &SuperpositionProxy::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "amount",
                    &SuperpositionProxy::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &SuperpositionProxy::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "currency",
                    &SuperpositionProxy::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &SuperpositionProxy::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &SuperpositionProxy::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &SuperpositionProxy::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 53}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &SuperpositionProxy::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 54}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &SuperpositionProxy::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 55}>()>{},
                serde::FieldMeta<
                    "email",
                    &SuperpositionProxy::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 56}>()>{},
                serde::FieldMeta<
                    "name",
                    &SuperpositionProxy::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 57}>()>{},
                serde::FieldMeta<
                    "phone",
                    &SuperpositionProxy::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 58}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &SuperpositionProxy::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 59}>()>{},
                serde::FieldMeta<
                    "address",
                    &SuperpositionProxy::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 60}>()>{},
                serde::FieldMeta<
                    "billing",
                    &SuperpositionProxy::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 61}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &SuperpositionProxy::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 62}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &SuperpositionProxy::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 63}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &SuperpositionProxy::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 64}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &SuperpositionProxy::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 65}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &SuperpositionProxy::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 66}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &SuperpositionProxy::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 67}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &SuperpositionProxy::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 68}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &SuperpositionProxy::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 69}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &SuperpositionProxy::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 70}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "context_response";
    }
};

} // namespace app::dto::superposition_proxy
