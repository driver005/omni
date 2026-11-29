module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:events;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::model::events {

class Events : public core::behavior::Query<Events>
{
public:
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
            core::behavior::Audit<Events>::audit_metadata(),
            core::behavior::Query<Events>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "data",
                    &Events::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 1}>()>{},
                serde::FieldMeta<
                    "count",
                    &Events::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 2}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Events::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 3}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Events::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 4}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Events::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 5}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Events::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 6}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Events::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 7}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Events::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 8}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Events::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Events::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Events::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Events::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Events::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Events::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Events::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Events::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Events::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Events::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Events::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Events::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Events::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Events::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "email",
                    &Events::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "name",
                    &Events::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Events::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Events::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "address",
                    &Events::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Events::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Events::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Events::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Events::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Events::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Events::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Events::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Events::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Events::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Events::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "events_catalog";
    }
};

} // namespace app::model::events
