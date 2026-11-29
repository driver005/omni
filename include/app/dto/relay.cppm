module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:relay;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::relay {
class CaptureMethodValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class CurrencyValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MerchantConnectorAccountIdValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MinorUnitValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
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
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class RecipientPaymentMethodDataValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class RelayData
{
    Refund,
    Capture,
    IncrementalAuthorization,
    Void,
    UnreferencedRefund
};

class RelayError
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

    void set_message(std::string value)
    {
        message = std::move(value);
    }

    [[nodiscard]] const std::string& get_message() const noexcept
    {
        return message;
    }

    std::string code{};
    std::string message{};
};

class RelayIdValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class RelayRetrieveBody
{
public:
    void set_force_sync(bool value)
    {
        force_sync = std::move(value);
    }

    [[nodiscard]] const bool& get_force_sync() const noexcept
    {
        return force_sync;
    }

    bool force_sync{};
};

class RelayStatusValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class RelayTypeValue
{
public:
    void set_value(std::string value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class RelayCaptureRequestData
{
public:
    void set_authorized_amount(MinorUnitValue value)
    {
        authorized_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_authorized_amount() const noexcept
    {
        return authorized_amount;
    }

    void set_amount_to_capture(MinorUnitValue value)
    {
        amount_to_capture = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount_to_capture() const noexcept
    {
        return amount_to_capture;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    MinorUnitValue authorized_amount{};
    MinorUnitValue amount_to_capture{};
    CurrencyValue currency{};
    std::optional<CaptureMethodValue> capture_method{};
};

class RelayIncrementalAuthorizationRequestData
{
public:
    void set_total_amount(MinorUnitValue value)
    {
        total_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_total_amount() const noexcept
    {
        return total_amount;
    }

    void set_additional_amount(MinorUnitValue value)
    {
        additional_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_additional_amount() const noexcept
    {
        return additional_amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    MinorUnitValue total_amount{};
    MinorUnitValue additional_amount{};
    CurrencyValue currency{};
};

class RelayRefundRequestData
{
public:
    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_reason(std::optional<std::string> value)
    {
        reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_reason() const noexcept
    {
        return reason;
    }

    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::optional<std::string> reason{};
};

class RelayRequest
{
public:
    void set_connector_resource_id(std::string value)
    {
        connector_resource_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector_resource_id() const noexcept
    {
        return connector_resource_id;
    }

    void set_connector_id(MerchantConnectorAccountIdValue value)
    {
        connector_id = std::move(value);
    }

    [[nodiscard]] const MerchantConnectorAccountIdValue& get_connector_id() const noexcept
    {
        return connector_id;
    }

    void set_relay_type(RelayTypeValue value)
    {
        relay_type = std::move(value);
    }

    [[nodiscard]] const RelayTypeValue& get_relay_type() const noexcept
    {
        return relay_type;
    }

    void set_data(std::optional<RelayData> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::optional<RelayData>& get_data() const noexcept
    {
        return data;
    }

    std::string connector_resource_id{};
    MerchantConnectorAccountIdValue connector_id{};
    RelayTypeValue relay_type{};
    std::optional<RelayData> data{};
};

class RelayRetrieveRequest
{
public:
    void set_force_sync(bool value)
    {
        force_sync = std::move(value);
    }

    [[nodiscard]] const bool& get_force_sync() const noexcept
    {
        return force_sync;
    }

    void set_id(RelayIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const RelayIdValue& get_id() const noexcept
    {
        return id;
    }

    bool force_sync{};
    RelayIdValue id{};
};

class RelayUnreferencedRefundData
{
public:
    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_customer_id(std::optional<std::string> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_recipient_payment_method_data(std::optional<RecipientPaymentMethodDataValue> value)
    {
        recipient_payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<RecipientPaymentMethodDataValue>&
    get_recipient_payment_method_data() const noexcept
    {
        return recipient_payment_method_data;
    }

    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::optional<std::string> customer_id{};
    std::optional<RecipientPaymentMethodDataValue> recipient_payment_method_data{};
};

class RelayVoidRequestData
{
public:
    void set_amount(std::optional<MinorUnitValue> value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount() const noexcept
    {
        return amount;
    }

    void set_currency(std::optional<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    std::optional<MinorUnitValue> amount{};
    std::optional<CurrencyValue> currency{};
    std::optional<std::string> cancellation_reason{};
};

class RelayResponseData
{
public:
    void clear() noexcept
    {
        tag_.clear();
        inner_ = serde::Value{};
    }

    void set_refund(const RelayRefundRequestData& value)
    {
        serde::Value::Object object{};
        object["amount"] = minor_unit(value.get_amount().get_value());
        object["currency"] = serde::Value{value.get_currency().get_value()};
        object["reason"] = optional_text(value.get_reason());
        assign("refund", serde::Value{std::move(object)});
    }

    void set_capture(const RelayCaptureRequestData& value)
    {
        serde::Value::Object object{};
        object["authorized_amount"] = minor_unit(value.get_authorized_amount().get_value());
        object["amount_to_capture"] = minor_unit(value.get_amount_to_capture().get_value());
        object["currency"] = serde::Value{value.get_currency().get_value()};
        if (value.get_capture_method()) {
            object["capture_method"] = serde::Value{value.get_capture_method()->get_value()};
        } else {
            object["capture_method"] = serde::Value{};
        }
        assign("capture", serde::Value{std::move(object)});
    }

    void set_incremental_authorization(const RelayIncrementalAuthorizationRequestData& value)
    {
        serde::Value::Object object{};
        object["total_amount"] = minor_unit(value.get_total_amount().get_value());
        object["additional_amount"] = minor_unit(value.get_additional_amount().get_value());
        object["currency"] = serde::Value{value.get_currency().get_value()};
        assign("incremental_authorization", serde::Value{std::move(object)});
    }

    void set_void(const RelayVoidRequestData& value)
    {
        serde::Value::Object object{};
        object["amount"] =
            value.get_amount() ? minor_unit(value.get_amount()->get_value()) : serde::Value{};
        object["currency"] =
            value.get_currency() ? serde::Value{value.get_currency()->get_value()} : serde::Value{};
        object["cancellation_reason"] = optional_text(value.get_cancellation_reason());
        assign("void", serde::Value{std::move(object)});
    }

    void set_unreferenced_refund(const RelayUnreferencedRefundData& value)
    {
        serde::Value::Object object{};
        object["amount"] = minor_unit(value.get_amount().get_value());
        object["currency"] = serde::Value{value.get_currency().get_value()};
        object["customer_id"] = optional_text(value.get_customer_id());
        if (value.get_recipient_payment_method_data()) {
            object["recipient_payment_method_data"] =
                nested_object(value.get_recipient_payment_method_data()->get_value());
        } else {
            object["recipient_payment_method_data"] = serde::Value{};
        }
        assign("unreferenced_refund", serde::Value{std::move(object)});
    }

    /** @brief Wire round-trip entry point used by FieldConverter::from_rfl. */
    void set_variant(std::string tag, serde::Value inner)
    {
        tag_ = std::move(tag);
        inner_ = std::move(inner);
    }

    [[nodiscard]] std::string_view tag() const noexcept
    {
        return tag_;
    }

    [[nodiscard]] bool present() const noexcept
    {
        return !tag_.empty();
    }

    [[nodiscard]] const serde::Value& inner() const noexcept
    {
        return inner_;
    }

    /** @brief Externally tagged `RelayData`; empty DTO -> upstream `null`. */
    [[nodiscard]] serde::Value to_wire() const
    {
        if (tag_.empty()) {
            return serde::Value{};
        }
        serde::Value::Object object{};
        object[tag_] = inner_;
        return serde::Value{std::move(object)};
    }

private:
    static serde::Value minor_unit(std::string_view text)
    {
        std::int64_t parsed{};
        const auto [end, ec] = std::from_chars(text.data(), text.data() + text.size(), parsed);
        return ec == std::errc{} && end == text.data() + text.size() ? serde::Value{parsed}
                                                                     : serde::Value{};
    }

    static serde::Value optional_text(const std::optional<std::string>& value)
    {
        return value ? serde::Value{*value} : serde::Value{};
    }

    static serde::Value nested_object(std::string_view json)
    {
        if (json.empty()) {
            return serde::Value{};
        }
        const auto parsed = serde::Ser::decode_generic("application/json", json);
        return parsed ? *parsed : serde::Value{};
    }

    void assign(std::string tag, serde::Value inner)
    {
        tag_ = std::move(tag);
        inner_ = std::move(inner);
    }

    std::string tag_{};
    serde::Value inner_{};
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

class Relay : public core::behavior::Query<Relay>
{
public:
    std::string value{};
    std::string code{};
    std::string message{};
    bool force_sync{};
    MinorUnitValue authorized_amount{};
    MinorUnitValue amount_to_capture{};
    std::optional<CurrencyValue> currency{};
    std::optional<CaptureMethodValue> capture_method{};
    MinorUnitValue total_amount{};
    MinorUnitValue additional_amount{};
    std::optional<MinorUnitValue> amount{};
    std::optional<std::string> reason{};
    std::string connector_resource_id{};
    MerchantConnectorAccountIdValue connector_id{};
    RelayTypeValue relay_type{};
    SecretSerdeValueValue data{};
    std::optional<std::string> customer_id{};
    std::optional<RecipientPaymentMethodDataValue> recipient_payment_method_data{};
    std::optional<std::string> cancellation_reason{};
    RelayStatusValue status{};
    std::optional<RelayError> error{};
    std::optional<std::string> connector_reference_id{};
    ProfileIdValue profile_id{};

    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
    uuids::uuid merchant_id{};
    uuids::uuid merchant_reference_id{};
    std::optional<std::string> merchant_name{};
    std::optional<std::string> connector{};
    uuids::uuid merchant_connector_id{};
    uuids::uuid attempt_id{};
    uuids::uuid connector_transaction_id{};
    uuids::uuid connector_refund_id{};
    std::int64_t net_amount{};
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
            core::behavior::Audit<Relay>::audit_metadata(),
            core::behavior::Query<Relay>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &Relay::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"code", &Relay::code, serde::FieldOptions{}>{},
                serde::FieldMeta<"message", &Relay::message, serde::FieldOptions{}>{},
                serde::FieldMeta<"force_sync", &Relay::force_sync, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authorized_amount",
                    &Relay::authorized_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "amount_to_capture",
                    &Relay::amount_to_capture,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &Relay::currency, serde::FieldOptions{}>{},
                serde::FieldMeta<"capture_method", &Relay::capture_method, serde::FieldOptions{}>{},
                serde::FieldMeta<"total_amount", &Relay::total_amount, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "additional_amount",
                    &Relay::additional_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &Relay::amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"reason", &Relay::reason, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_resource_id",
                    &Relay::connector_resource_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"connector_id", &Relay::connector_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"relay_type", &Relay::relay_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"data", &Relay::data, serde::FieldOptions{}>{},
                serde::FieldMeta<"customer_id", &Relay::customer_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recipient_payment_method_data",
                    &Relay::recipient_payment_method_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cancellation_reason",
                    &Relay::cancellation_reason,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Relay::status, serde::FieldOptions{}>{},
                serde::FieldMeta<"error", &Relay::error, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_reference_id",
                    &Relay::connector_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Relay::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "count",
                    &Relay::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Relay::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Relay::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Relay::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Relay::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Relay::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Relay::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Relay::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Relay::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Relay::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Relay::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Relay::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Relay::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Relay::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Relay::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Relay::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Relay::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "email",
                    &Relay::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "name",
                    &Relay::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Relay::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Relay::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "address",
                    &Relay::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Relay::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Relay::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Relay::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Relay::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Relay::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Relay::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Relay::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Relay::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 53}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Relay::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 54}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Relay::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 55}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "relay_request";
    }
};
} // namespace app::dto::relay

/**
 * @brief rfl bridge for the typed response data: the reflected field value is
 * the externally tagged `serde::Value` produced by `RelayResponseData::to_wire`,
 * so `rfl::json::write(RelayResponse)` emits upstream's `data` shape verbatim.
 */
template<>
struct serde::FieldConverter<app::dto::relay::RelayResponseData>
{
    using rfl_type = serde::Value;

    static rfl_type to_rfl(const app::dto::relay::RelayResponseData& value)
    {
        return value.to_wire();
    }

    static app::dto::relay::RelayResponseData from_rfl(const rfl_type& value)
    {
        app::dto::relay::RelayResponseData result{};
        const auto* object = std::get_if<serde::Value::Object>(&value.get());
        if (object != nullptr && object->begin() != object->end()) {
            const auto& first = *object->begin();
            result.set_variant(first.first, first.second);
        }
        return result;
    }
};
