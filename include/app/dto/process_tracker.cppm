module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:process_tracker;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::process_tracker {

class ProcessTracker : public core::behavior::Query<ProcessTracker>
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
            core::behavior::Audit<ProcessTracker>::audit_metadata(),
            core::behavior::Query<ProcessTracker>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "data",
                    &ProcessTracker::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 1}>()>{},
                serde::FieldMeta<
                    "count",
                    &ProcessTracker::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 2}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &ProcessTracker::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 3}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &ProcessTracker::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 4}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &ProcessTracker::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 5}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &ProcessTracker::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 6}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &ProcessTracker::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 7}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &ProcessTracker::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 8}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &ProcessTracker::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "connector",
                    &ProcessTracker::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &ProcessTracker::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &ProcessTracker::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &ProcessTracker::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &ProcessTracker::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "amount",
                    &ProcessTracker::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &ProcessTracker::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "currency",
                    &ProcessTracker::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &ProcessTracker::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &ProcessTracker::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &ProcessTracker::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &ProcessTracker::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &ProcessTracker::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "email",
                    &ProcessTracker::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "name",
                    &ProcessTracker::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "phone",
                    &ProcessTracker::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &ProcessTracker::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "address",
                    &ProcessTracker::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "billing",
                    &ProcessTracker::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &ProcessTracker::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &ProcessTracker::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &ProcessTracker::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &ProcessTracker::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &ProcessTracker::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &ProcessTracker::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &ProcessTracker::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &ProcessTracker::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &ProcessTracker::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "process_tracker_catalog";
    }
};

} // namespace app::dto::process_tracker
