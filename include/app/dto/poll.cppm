module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:poll;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::poll {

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

enum class PollStatus
{
    Pending,
    Completed,
    NotFound,
};

/** @brief snake_case status names from api_models/poll.rs:13-20 (strum/serde). */
class PollStatusWireName
{
public:
    [[nodiscard]] const char* operator()(PollStatus status) const noexcept
    {
        switch (status) {
            case PollStatus::Pending:
                return "pending";
            case PollStatus::Completed:
                return "completed";
            case PollStatus::NotFound:
                return "not_found";
        }
        return "pending";
    }
};

class Poll : public core::behavior::Query<Poll>
{
public:
    uuids::uuid poll_id{};
    SecretSerdeValueValue status{};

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
            core::behavior::Audit<Poll>::audit_metadata(),
            core::behavior::Query<Poll>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"poll_id", &Poll::poll_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Poll::status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Poll::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 2}>()>{},
                serde::FieldMeta<
                    "count",
                    &Poll::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 3}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Poll::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 4}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Poll::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 5}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Poll::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 6}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Poll::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 7}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Poll::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 8}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Poll::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Poll::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Poll::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Poll::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Poll::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Poll::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Poll::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Poll::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Poll::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Poll::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Poll::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Poll::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Poll::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Poll::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Poll::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "email",
                    &Poll::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "name",
                    &Poll::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Poll::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Poll::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "address",
                    &Poll::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Poll::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Poll::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Poll::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Poll::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Poll::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Poll::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Poll::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Poll::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Poll::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Poll::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "poll_id";
    }
};

} // namespace app::dto::poll
