module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:verifications;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::verifications {

struct MerchantConnectorAccountIdValue
{
    std::string value{};

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }
};

struct MerchantIdValue
{
    std::string value{};

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }
};

class Verifications : public core::behavior::Query<Verifications>
{
public:
    std::vector<std::string> domainNames{};
    std::vector<std::string> domain_names{};
    std::string encryptTo{};
    std::string encrypt_to{};
    MerchantConnectorAccountIdValue merchant_connector_account_id{};
    MerchantIdValue merchant_id{};
    std::string partnerInternalMerchantIdentifier{};
    std::string partnerMerchantName{};
    std::string partner_internal_merchant_identifier{};
    std::string partner_merchant_name{};
    std::string status_message{};
    std::string value{};
    std::vector<std::string> verified_domains{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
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
            core::behavior::Audit<Verifications>::audit_metadata(),
            core::behavior::Query<Verifications>::query_metadata(),
            std::tuple{
                serde::
                    FieldMeta<"domainNames", &Verifications::domainNames, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "domain_names",
                    &Verifications::domain_names,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"encryptTo", &Verifications::encryptTo, serde::FieldOptions{}>{},
                serde::FieldMeta<"encrypt_to", &Verifications::encrypt_to, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_connector_account_id",
                    &Verifications::merchant_connector_account_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"merchant_id", &Verifications::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "partnerInternalMerchantIdentifier",
                    &Verifications::partnerInternalMerchantIdentifier,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "partnerMerchantName",
                    &Verifications::partnerMerchantName,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "partner_internal_merchant_identifier",
                    &Verifications::partner_internal_merchant_identifier,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "partner_merchant_name",
                    &Verifications::partner_merchant_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "status_message",
                    &Verifications::status_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Verifications::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "verified_domains",
                    &Verifications::verified_domains,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Verifications::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "count",
                    &Verifications::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Verifications::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Verifications::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Verifications::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Verifications::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Verifications::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Verifications::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Verifications::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Verifications::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Verifications::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Verifications::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Verifications::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Verifications::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Verifications::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Verifications::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Verifications::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Verifications::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Verifications::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Verifications::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Verifications::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "email",
                    &Verifications::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "name",
                    &Verifications::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Verifications::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Verifications::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "address",
                    &Verifications::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Verifications::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Verifications::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Verifications::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Verifications::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Verifications::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Verifications::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Verifications::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Verifications::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Verifications::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Verifications::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "applepay_merchant_verification_configs";
    }
};

} // namespace app::dto::verifications
