module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:apple_pay_certificates_migration;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::apple_pay_certificates_migration {

class ApplePayCertificatesMigration : public core::behavior::Query<ApplePayCertificatesMigration>
{
public:
    std::vector<std::string> merchant_ids{};
    std::vector<std::string> migration_failed{};
    std::vector<std::string> migration_successful{};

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
            core::behavior::Audit<ApplePayCertificatesMigration>::audit_metadata(),
            core::behavior::Query<ApplePayCertificatesMigration>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "merchant_ids",
                    &ApplePayCertificatesMigration::merchant_ids,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "migration_failed",
                    &ApplePayCertificatesMigration::migration_failed,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "migration_successful",
                    &ApplePayCertificatesMigration::migration_successful,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &ApplePayCertificatesMigration::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 3}>()>{},
                serde::FieldMeta<
                    "count",
                    &ApplePayCertificatesMigration::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 4}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &ApplePayCertificatesMigration::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 5}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &ApplePayCertificatesMigration::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 6}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &ApplePayCertificatesMigration::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 7}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &ApplePayCertificatesMigration::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 8}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &ApplePayCertificatesMigration::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &ApplePayCertificatesMigration::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &ApplePayCertificatesMigration::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "connector",
                    &ApplePayCertificatesMigration::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &ApplePayCertificatesMigration::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &ApplePayCertificatesMigration::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &ApplePayCertificatesMigration::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &ApplePayCertificatesMigration::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "amount",
                    &ApplePayCertificatesMigration::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &ApplePayCertificatesMigration::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "currency",
                    &ApplePayCertificatesMigration::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &ApplePayCertificatesMigration::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &ApplePayCertificatesMigration::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &ApplePayCertificatesMigration::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &ApplePayCertificatesMigration::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &ApplePayCertificatesMigration::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "email",
                    &ApplePayCertificatesMigration::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "name",
                    &ApplePayCertificatesMigration::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "phone",
                    &ApplePayCertificatesMigration::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &ApplePayCertificatesMigration::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "address",
                    &ApplePayCertificatesMigration::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "billing",
                    &ApplePayCertificatesMigration::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &ApplePayCertificatesMigration::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &ApplePayCertificatesMigration::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &ApplePayCertificatesMigration::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &ApplePayCertificatesMigration::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &ApplePayCertificatesMigration::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &ApplePayCertificatesMigration::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &ApplePayCertificatesMigration::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &ApplePayCertificatesMigration::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &ApplePayCertificatesMigration::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "apple_pay_certificates_migration_response";
    }
};

} // namespace app::dto::apple_pay_certificates_migration
