module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:currency;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::currency {

/** @brief Local mirror of common_utils::types::MinorUnit(i64); parsed from query text. */
struct MinorUnit
{
    MinorUnit() = default;

    explicit MinorUnit(std::int64_t value) noexcept :
        m_value{value}
    {
    }

    void set_value(std::int64_t value) noexcept
    {
        m_value = value;
    }

    [[nodiscard]] std::int64_t get_value() const noexcept
    {
        return m_value;
    }

    [[nodiscard]] std::int64_t get_amount_as_i64() const noexcept
    {
        return m_value;
    }

    [[nodiscard]] static std::optional<MinorUnit> from_string(std::string_view text) noexcept
    {
        std::int64_t value{};
        const auto parsed = std::from_chars(text.data(), text.data() + text.size(), value);
        if (parsed.ec != std::errc{} || parsed.ptr != text.data() + text.size()) {
            return std::nullopt;
        }
        return MinorUnit{value};
    }

    std::int64_t m_value{};
};

class Currency : public core::behavior::Query<Currency>
{
public:
    std::string converted_amount{};
    std::string from_currency{};
    std::int64_t m_value{};
    std::string to_currency{};
    std::int64_t value{};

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
            core::behavior::Audit<Currency>::audit_metadata(),
            core::behavior::Query<Currency>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "converted_amount",
                    &Currency::converted_amount,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"from_currency", &Currency::from_currency, serde::FieldOptions{}>{},
                serde::FieldMeta<"m_value", &Currency::m_value, serde::FieldOptions{}>{},
                serde::FieldMeta<"to_currency", &Currency::to_currency, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Currency::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Currency::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 5}>()>{},
                serde::FieldMeta<
                    "count",
                    &Currency::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 6}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Currency::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 7}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Currency::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 8}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Currency::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Currency::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Currency::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Currency::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Currency::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Currency::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Currency::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Currency::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Currency::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Currency::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Currency::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Currency::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Currency::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Currency::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Currency::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Currency::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Currency::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Currency::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "email",
                    &Currency::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "name",
                    &Currency::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Currency::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Currency::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "address",
                    &Currency::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Currency::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Currency::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Currency::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Currency::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Currency::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Currency::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Currency::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Currency::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Currency::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Currency::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "minor_unit";
    }
};

} // namespace app::dto::currency
