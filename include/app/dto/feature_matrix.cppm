module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:feature_matrix;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

// Wire types mirror api_models/src/feature_matrix.rs:6-95 exactly. Upstream enum fields are
// serialized by serde as snake_case strings (e.g. PaymentMethod::Card -> "card"), so the
// reflected members below are plain std::string / std::vector<std::string> rather than the
// single-field `{ value }` wrappers the first port used. rfl (reflect-cpp) reflects these public
// members directly, producing the same JSON scalar/array shapes as upstream.
export namespace app::dto::feature_matrix {

/** @brief api_models CardSpecificFeatures (feature_matrix.rs:13-24). */


/** @brief api_models PaymentMethodSpecificFeatures::Card untagged variant
 * (feature_matrix.rs:26-31). */
class CardSpecificFeatures
{
public:
    void set_three_ds(std::string value)
    {
        three_ds = std::move(value);
    }

    [[nodiscard]] const std::string& get_three_ds() const noexcept
    {
        return three_ds;
    }

    void set_no_three_ds(std::string value)
    {
        no_three_ds = std::move(value);
    }

    [[nodiscard]] const std::string& get_no_three_ds() const noexcept
    {
        return no_three_ds;
    }

    void set_supported_card_networks(std::vector<std::string> value)
    {
        supported_card_networks = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_supported_card_networks() const noexcept
    {
        return supported_card_networks;
    }

    std::string three_ds{};
    std::string no_three_ds{};
    std::vector<std::string> supported_card_networks{};
};

using PaymentMethodSpecificFeatures = CardSpecificFeatures;

/** @brief api_models FeatureMatrixRequest (feature_matrix.rs:6-11). */


/** @brief api_models SupportedPaymentMethod (feature_matrix.rs:33-61). */
class SupportedPaymentMethod
{
public:
    void set_payment_method(std::string value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::string value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_type_display_name(std::string value)
    {
        payment_method_type_display_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_method_type_display_name() const noexcept
    {
        return payment_method_type_display_name;
    }

    void set_mandates(std::string value)
    {
        mandates = std::move(value);
    }

    [[nodiscard]] const std::string& get_mandates() const noexcept
    {
        return mandates;
    }

    void set_refunds(std::string value)
    {
        refunds = std::move(value);
    }

    [[nodiscard]] const std::string& get_refunds() const noexcept
    {
        return refunds;
    }

    void set_supported_capture_methods(std::vector<std::string> value)
    {
        supported_capture_methods = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_supported_capture_methods() const noexcept
    {
        return supported_capture_methods;
    }

    // Upstream `#[serde(flatten)] payment_method_specific_features:
    // Option<PaymentMethodSpecificFeatures>` (feature_matrix.rs:52-54) emits the Card variant's
    // fields at the TOP level of the row when present and nothing when absent. rfl omits empty
    // std::optionals, so modelling the three fields as optional members reproduces that flatten
    // behavior on the wire.
    void set_three_ds(std::optional<std::string> value)
    {
        three_ds = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_three_ds() const noexcept
    {
        return three_ds;
    }

    void set_no_three_ds(std::optional<std::string> value)
    {
        no_three_ds = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_no_three_ds() const noexcept
    {
        return no_three_ds;
    }

    void set_supported_card_networks(std::optional<std::vector<std::string>> value)
    {
        supported_card_networks = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>&
    get_supported_card_networks() const noexcept
    {
        return supported_card_networks;
    }

    void set_supported_countries(std::optional<std::vector<std::string>> value)
    {
        supported_countries = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>&
    get_supported_countries() const noexcept
    {
        return supported_countries;
    }

    void set_supported_currencies(std::optional<std::vector<std::string>> value)
    {
        supported_currencies = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>&
    get_supported_currencies() const noexcept
    {
        return supported_currencies;
    }

    std::string payment_method{};
    std::string payment_method_type{};
    std::string payment_method_type_display_name{};
    std::string mandates{};
    std::string refunds{};
    std::vector<std::string> supported_capture_methods{};
    std::optional<std::string> three_ds{};
    std::optional<std::string> no_three_ds{};
    std::optional<std::vector<std::string>> supported_card_networks{};
    std::optional<std::vector<std::string>> supported_countries{};
    std::optional<std::vector<std::string>> supported_currencies{};
};

/** @brief api_models ConnectorFeatureMatrixResponse (feature_matrix.rs:63-84). */
class ConnectorFeatureMatrixResponse
{
public:
    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_display_name(std::string value)
    {
        display_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_display_name() const noexcept
    {
        return display_name;
    }

    void set_description(std::string value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::string& get_description() const noexcept
    {
        return description;
    }

    void set_base_url(std::optional<std::string> value)
    {
        base_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_base_url() const noexcept
    {
        return base_url;
    }

    void set_category(std::string value)
    {
        category = std::move(value);
    }

    [[nodiscard]] const std::string& get_category() const noexcept
    {
        return category;
    }

    void set_integration_status(std::string value)
    {
        integration_status = std::move(value);
    }

    [[nodiscard]] const std::string& get_integration_status() const noexcept
    {
        return integration_status;
    }

    void set_supported_payment_methods(std::optional<std::vector<SupportedPaymentMethod>> value)
    {
        supported_payment_methods = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<SupportedPaymentMethod>>&
    get_supported_payment_methods() const noexcept
    {
        return supported_payment_methods;
    }

    void set_supported_webhook_flows(std::optional<std::vector<std::string>> value)
    {
        supported_webhook_flows = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>&
    get_supported_webhook_flows() const noexcept
    {
        return supported_webhook_flows;
    }

    std::string name{};
    std::string display_name{};
    std::string description{};
    std::optional<std::string> base_url{};
    std::string category{};
    std::string integration_status{};
    std::optional<std::vector<SupportedPaymentMethod>> supported_payment_methods{};
    std::optional<std::vector<std::string>> supported_webhook_flows{};
};

/** @brief api_models FeatureMatrixListResponse (feature_matrix.rs:86-92). */


// ─── unified model ───
class FeatureMatrix : public core::behavior::Query<FeatureMatrix>
{
public:
    std::optional<std::string> three_ds{};
    std::optional<std::string> no_three_ds{};
    std::vector<std::string> supported_card_networks{};
    std::vector<ConnectorFeatureMatrixResponse> connectors{};
    std::string payment_method{};
    std::string payment_method_type{};
    std::string payment_method_type_display_name{};
    std::string mandates{};
    std::string refunds{};
    std::vector<std::string> supported_capture_methods{};
    std::optional<std::vector<std::string>> supported_countries{};
    std::optional<std::vector<std::string>> supported_currencies{};
    std::string name{};
    std::string display_name{};
    std::string description{};
    std::optional<std::string> base_url{};
    std::string category{};
    std::string integration_status{};
    std::optional<std::vector<SupportedPaymentMethod>> supported_payment_methods{};
    std::optional<std::vector<std::string>> supported_webhook_flows{};
    std::size_t connector_count{};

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
    std::optional<std::string> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<std::string> address{};
    std::optional<std::string> billing{};
    std::optional<std::string> shipping{};
    std::optional<std::string> payment_method_data{};
    std::optional<std::string> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> client_secret{};
    std::optional<std::string> return_url{};
    uuids::uuid authentication_id{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<FeatureMatrix>::audit_metadata(),
            core::behavior::Query<FeatureMatrix>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"three_ds", &FeatureMatrix::three_ds, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"no_three_ds", &FeatureMatrix::no_three_ds, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "supported_card_networks",
                    &FeatureMatrix::supported_card_networks,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"connectors", &FeatureMatrix::connectors, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method",
                    &FeatureMatrix::payment_method,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &FeatureMatrix::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type_display_name",
                    &FeatureMatrix::payment_method_type_display_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"mandates", &FeatureMatrix::mandates, serde::FieldOptions{}>{},
                serde::FieldMeta<"refunds", &FeatureMatrix::refunds, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "supported_capture_methods",
                    &FeatureMatrix::supported_capture_methods,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "supported_countries",
                    &FeatureMatrix::supported_countries,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "supported_currencies",
                    &FeatureMatrix::supported_currencies,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &FeatureMatrix::name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_name",
                    &FeatureMatrix::display_name,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"description", &FeatureMatrix::description, serde::FieldOptions{}>{},
                serde::FieldMeta<"base_url", &FeatureMatrix::base_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"category", &FeatureMatrix::category, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "integration_status",
                    &FeatureMatrix::integration_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "supported_payment_methods",
                    &FeatureMatrix::supported_payment_methods,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "supported_webhook_flows",
                    &FeatureMatrix::supported_webhook_flows,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_count",
                    &FeatureMatrix::connector_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &FeatureMatrix::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "count",
                    &FeatureMatrix::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &FeatureMatrix::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &FeatureMatrix::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &FeatureMatrix::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &FeatureMatrix::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &FeatureMatrix::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &FeatureMatrix::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &FeatureMatrix::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "connector",
                    &FeatureMatrix::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &FeatureMatrix::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &FeatureMatrix::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &FeatureMatrix::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &FeatureMatrix::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "amount",
                    &FeatureMatrix::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &FeatureMatrix::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "currency",
                    &FeatureMatrix::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &FeatureMatrix::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &FeatureMatrix::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &FeatureMatrix::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &FeatureMatrix::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &FeatureMatrix::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "email",
                    &FeatureMatrix::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "phone",
                    &FeatureMatrix::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &FeatureMatrix::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "address",
                    &FeatureMatrix::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "billing",
                    &FeatureMatrix::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &FeatureMatrix::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &FeatureMatrix::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &FeatureMatrix::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &FeatureMatrix::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &FeatureMatrix::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &FeatureMatrix::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 53}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &FeatureMatrix::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 54}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "feature_matrix_request";
    }
};

} // namespace app::dto::feature_matrix
