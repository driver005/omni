module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:profile_acquirer;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::profile_acquirer {

class CardNetworkValue
{
public:
    void set_value(std::string val)
    {
        value = std::move(val);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class CountryAlpha2Value
{
public:
    void set_value(std::string val)
    {
        value = std::move(val);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class ProfileAcquirerIdValue
{
public:
    void set_value(std::string val)
    {
        value = std::move(val);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class ProfileIdValue
{
public:
    void set_value(std::string val)
    {
        value = std::move(val);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class AcquirerBucketConfigResponse
{
public:
    void set_acquirer_assigned_merchant_id(std::optional<std::string> value)
    {
        acquirer_assigned_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_acquirer_assigned_merchant_id() const noexcept
    {
        return acquirer_assigned_merchant_id;
    }

    void set_merchant_name(std::optional<std::string> value)
    {
        merchant_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_name() const noexcept
    {
        return merchant_name;
    }

    void set_network(CardNetworkValue value)
    {
        network = std::move(value);
    }

    [[nodiscard]] const CardNetworkValue& get_network() const noexcept
    {
        return network;
    }

    void set_acquirer_bin(std::optional<std::string> value)
    {
        acquirer_bin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acquirer_bin() const noexcept
    {
        return acquirer_bin;
    }

    void set_acquirer_ica(std::optional<std::string> value)
    {
        acquirer_ica = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acquirer_ica() const noexcept
    {
        return acquirer_ica;
    }

    void set_acquirer_fraud_rate(std::optional<double> value)
    {
        acquirer_fraud_rate = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_acquirer_fraud_rate() const noexcept
    {
        return acquirer_fraud_rate;
    }

    void set_acquirer_country_code(std::optional<std::string> value)
    {
        acquirer_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acquirer_country_code() const noexcept
    {
        return acquirer_country_code;
    }

    std::optional<std::string> acquirer_assigned_merchant_id{};
    std::optional<std::string> merchant_name{};
    CardNetworkValue network{};
    std::optional<std::string> acquirer_bin{};
    std::optional<std::string> acquirer_ica{};
    std::optional<double> acquirer_fraud_rate{};
    std::optional<std::string> acquirer_country_code{};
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
class ProfileAcquirer : public core::behavior::Query<ProfileAcquirer>
{
public:
    std::string value{};
    uuids::uuid acquirer_assigned_merchant_id{};
    std::optional<std::string> merchant_name{};
    std::optional<CardNetworkValue> network{};
    std::optional<std::string> acquirer_bin{};
    std::optional<std::string> acquirer_ica{};
    std::optional<double> acquirer_fraud_rate{};
    std::optional<SecretSerdeValueValue> acquirer_country_code{};
    ProfileIdValue profile_id{};
    std::optional<bool> is_default{};
    ProfileAcquirerIdValue profile_acquirer_id{};
    std::optional<ProfileAcquirerIdValue> default_acquirer_config{};
    std::unordered_map<std::string, std::vector<AcquirerBucketConfigResponse>> configs{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
    uuids::uuid merchant_id{};
    uuids::uuid customer_id{};
    uuids::uuid merchant_reference_id{};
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
            core::behavior::Audit<ProfileAcquirer>::audit_metadata(),
            core::behavior::Query<ProfileAcquirer>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &ProfileAcquirer::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_assigned_merchant_id",
                    &ProfileAcquirer::acquirer_assigned_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_name",
                    &ProfileAcquirer::merchant_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"network", &ProfileAcquirer::network, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_bin",
                    &ProfileAcquirer::acquirer_bin,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_ica",
                    &ProfileAcquirer::acquirer_ica,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_fraud_rate",
                    &ProfileAcquirer::acquirer_fraud_rate,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_country_code",
                    &ProfileAcquirer::acquirer_country_code,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"profile_id", &ProfileAcquirer::profile_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"is_default", &ProfileAcquirer::is_default, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "profile_acquirer_id",
                    &ProfileAcquirer::profile_acquirer_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_acquirer_config",
                    &ProfileAcquirer::default_acquirer_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"configs", &ProfileAcquirer::configs, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &ProfileAcquirer::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "count",
                    &ProfileAcquirer::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &ProfileAcquirer::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &ProfileAcquirer::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &ProfileAcquirer::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &ProfileAcquirer::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &ProfileAcquirer::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "connector",
                    &ProfileAcquirer::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &ProfileAcquirer::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &ProfileAcquirer::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &ProfileAcquirer::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &ProfileAcquirer::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "amount",
                    &ProfileAcquirer::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &ProfileAcquirer::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "currency",
                    &ProfileAcquirer::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &ProfileAcquirer::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &ProfileAcquirer::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &ProfileAcquirer::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &ProfileAcquirer::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &ProfileAcquirer::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "email",
                    &ProfileAcquirer::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "name",
                    &ProfileAcquirer::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "phone",
                    &ProfileAcquirer::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &ProfileAcquirer::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "address",
                    &ProfileAcquirer::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "billing",
                    &ProfileAcquirer::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &ProfileAcquirer::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &ProfileAcquirer::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &ProfileAcquirer::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &ProfileAcquirer::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &ProfileAcquirer::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &ProfileAcquirer::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &ProfileAcquirer::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &ProfileAcquirer::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &ProfileAcquirer::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "profile_acquirer_create";
    }
};

} // namespace app::dto::profile_acquirer
