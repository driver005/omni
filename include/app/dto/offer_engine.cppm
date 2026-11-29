module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:offer_engine;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::offer_engine {

/**
 * @brief Scalar wrappers kept for source compatibility with older callers.
 *
 * They are NOT used by the wire DTOs below: upstream serializes `Currency` and
 * `PrimitiveDateTime` as plain JSON strings (types.rs:373-392,
 * api_models/offer_engine.rs:35-55), so `BrowseOffer::currency` and
 * `BrowseOffer::valid_till` now hold `std::optional<std::string>` directly.
 */
class CurrencyValue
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

enum class OfferEngineCredentialSource
{
    None,
    Application,
    Merchant,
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

/** @brief Upstream `api_models::offer_engine::BrowseOffer` (offer_engine.rs:33-55). */
class BrowseOffer
{
public:
    void set_code(std::string value)
    {
        code = std::move(value);
    }

    [[nodiscard]] const std::string& get_code() const noexcept
    {
        return code;
    }

    void set_title(std::optional<std::string> value)
    {
        title = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_title() const noexcept
    {
        return title;
    }

    void set_display_title(std::optional<std::string> value)
    {
        display_title = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_display_title() const noexcept
    {
        return display_title;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    // Plain strings on the wire: upstream `Option<Currency>` / `Option<PrimitiveDateTime>`
    // serialize via serde as a JSON string or null, never as an object `{"value":...}`.
    void set_currency(std::optional<std::string> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_currency() const noexcept
    {
        return currency;
    }

    void set_valid_till(std::optional<std::string> value)
    {
        valid_till = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_valid_till() const noexcept
    {
        return valid_till;
    }

    std::string code{};
    std::optional<std::string> title{};
    std::optional<std::string> display_title{};
    std::optional<std::string> description{};
    std::optional<std::string> currency{};
    std::optional<std::string> valid_till{};
};

class OfferPaymentInfo
{
public:
    void set_currency(std::string value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::string& get_currency() const noexcept
    {
        return currency;
    }

    std::string currency{};
};

class OfferEngine : public core::behavior::Query<OfferEngine>
{
public:
    std::string code{};
    std::optional<std::string> description{};
    std::optional<std::string> display_title{};
    std::optional<OfferPaymentInfo> offer_payment_info{};
    std::vector<BrowseOffer> offers{};
    std::optional<std::string> title{};
    std::optional<std::string> valid_till{};
    std::string value{};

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
            core::behavior::Audit<OfferEngine>::audit_metadata(),
            core::behavior::Query<OfferEngine>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"code", &OfferEngine::code, serde::FieldOptions{}>{},
                serde::FieldMeta<"description", &OfferEngine::description, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_title",
                    &OfferEngine::display_title,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "offer_payment_info",
                    &OfferEngine::offer_payment_info,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"offers", &OfferEngine::offers, serde::FieldOptions{}>{},
                serde::FieldMeta<"title", &OfferEngine::title, serde::FieldOptions{}>{},
                serde::FieldMeta<"valid_till", &OfferEngine::valid_till, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &OfferEngine::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &OfferEngine::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "count",
                    &OfferEngine::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &OfferEngine::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &OfferEngine::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &OfferEngine::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &OfferEngine::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &OfferEngine::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &OfferEngine::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &OfferEngine::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "connector",
                    &OfferEngine::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &OfferEngine::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &OfferEngine::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &OfferEngine::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &OfferEngine::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "amount",
                    &OfferEngine::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &OfferEngine::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "currency",
                    &OfferEngine::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &OfferEngine::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &OfferEngine::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &OfferEngine::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &OfferEngine::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &OfferEngine::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "email",
                    &OfferEngine::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "name",
                    &OfferEngine::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "phone",
                    &OfferEngine::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &OfferEngine::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "address",
                    &OfferEngine::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "billing",
                    &OfferEngine::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &OfferEngine::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &OfferEngine::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &OfferEngine::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &OfferEngine::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &OfferEngine::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &OfferEngine::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &OfferEngine::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &OfferEngine::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &OfferEngine::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "offer_payment_info";
    }
};

} // namespace app::dto::offer_engine
