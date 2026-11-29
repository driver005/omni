module;
#define UUID_SYSTEM_GENERATOR
#include <simdjson.h>
#include <toml++/toml.hpp>
#include <uuid.h>
export module app_dto:hierarchical_resources;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::hierarchical_resources {

// ─── helper enums / value types retained from the original DTO ───
class PrimitiveDateTimeValue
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

class ResourceIdValue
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

class ResourceRequestorTypeValue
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

class ResourceTypeValue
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

class HierarchicalResourceSummary
{
public:
    void set_id(ResourceIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const ResourceIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_display_schema(serde::RawJson value)
    {
        display_schema = std::move(value);
    }

    [[nodiscard]] const serde::RawJson& get_display_schema() const noexcept
    {
        return display_schema;
    }

    void set_display_data(serde::RawJson value)
    {
        display_data = std::move(value);
    }

    [[nodiscard]] const serde::RawJson& get_display_data() const noexcept
    {
        return display_data;
    }

    void set_created_at(PrimitiveDateTimeValue value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_is_linked(bool value)
    {
        is_linked = std::move(value);
    }

    [[nodiscard]] const bool& get_is_linked() const noexcept
    {
        return is_linked;
    }

    serde::RawJson display_schema{};
    serde::RawJson display_data{};
    bool is_linked{};
    PrimitiveDateTimeValue created_at{};
    ResourceIdValue id{};
};

// ─── unified model ───

class HierarchicalResources : public core::behavior::Query<HierarchicalResources>
{
public:
    std::string certificate{};
    serde::RawJson display_data{};
    serde::RawJson display_schema{};
    bool is_linked{};
    std::string requestor_id{};
    ResourceRequestorTypeValue requestor_type{};
    ResourceTypeValue resource_type{};
    std::vector<HierarchicalResourceSummary> resources{};
    std::optional<std::string> scope_id{};
    std::optional<ResourceRequestorTypeValue> scope_type{};
    ResourceTypeValue type{};
    std::string value{};

    serde::RawJson data{};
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
            core::behavior::Audit<HierarchicalResources>::audit_metadata(),
            core::behavior::Query<HierarchicalResources>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "certificate",
                    &HierarchicalResources::certificate,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_data",
                    &HierarchicalResources::display_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_schema",
                    &HierarchicalResources::display_schema,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_linked",
                    &HierarchicalResources::is_linked,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "requestor_id",
                    &HierarchicalResources::requestor_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "requestor_type",
                    &HierarchicalResources::requestor_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "resource_type",
                    &HierarchicalResources::resource_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "resources",
                    &HierarchicalResources::resources,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "scope_id",
                    &HierarchicalResources::scope_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "scope_type",
                    &HierarchicalResources::scope_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"type", &HierarchicalResources::type, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &HierarchicalResources::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &HierarchicalResources::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "count",
                    &HierarchicalResources::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &HierarchicalResources::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &HierarchicalResources::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &HierarchicalResources::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &HierarchicalResources::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &HierarchicalResources::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &HierarchicalResources::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &HierarchicalResources::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "connector",
                    &HierarchicalResources::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &HierarchicalResources::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &HierarchicalResources::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &HierarchicalResources::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &HierarchicalResources::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "amount",
                    &HierarchicalResources::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &HierarchicalResources::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "currency",
                    &HierarchicalResources::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &HierarchicalResources::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &HierarchicalResources::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &HierarchicalResources::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &HierarchicalResources::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &HierarchicalResources::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "email",
                    &HierarchicalResources::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "name",
                    &HierarchicalResources::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "phone",
                    &HierarchicalResources::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &HierarchicalResources::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "address",
                    &HierarchicalResources::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "billing",
                    &HierarchicalResources::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &HierarchicalResources::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &HierarchicalResources::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &HierarchicalResources::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &HierarchicalResources::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &HierarchicalResources::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &HierarchicalResources::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &HierarchicalResources::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &HierarchicalResources::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &HierarchicalResources::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "generate_hierarchical_resource_request";
    }
};

} // namespace app::dto::hierarchical_resources
