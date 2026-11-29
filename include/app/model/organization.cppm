module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:organization;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::model::organization {

// ─── helper enums / row types retained from the original ───
class MerchantIdValue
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

class OrganizationIdValue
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

class OrganizationTypeValue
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
class Organization : public core::behavior::Query<Organization>
{
public:
    std::optional<SecretSerdeValueValue> metadata{};
    PrimitiveDateTimeValue modified_at{};
    OrganizationIdValue org_id{};
    std::optional<std::string> org_name{};
    OrganizationTypeValue org_type{};
    std::optional<SecretSerdeValueValue> organization_details{};
    OrganizationIdValue organization_id{};
    std::optional<std::string> organization_name{};
    std::optional<OrganizationTypeValue> organization_type{};
    uuids::uuid platform_merchant_id{};
    std::optional<std::string> platform_merchant_name{};
    std::string value{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Organization>::audit_metadata(),
            core::behavior::Query<Organization>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"metadata", &Organization::metadata, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"modified_at", &Organization::modified_at, serde::FieldOptions{}>{},
                serde::FieldMeta<"org_id", &Organization::org_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"org_name", &Organization::org_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"org_type", &Organization::org_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "organization_details",
                    &Organization::organization_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "organization_id",
                    &Organization::organization_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "organization_name",
                    &Organization::organization_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "organization_type",
                    &Organization::organization_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "platform_merchant_id",
                    &Organization::platform_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "platform_merchant_name",
                    &Organization::platform_merchant_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Organization::value, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "organization_new";
    }
};

} // namespace app::model::organization
