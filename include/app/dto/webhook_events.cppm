module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:webhook_events;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::webhook_events {

class EventClassValue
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

enum class EventListConstraintsInternal
{
    GenericFilter,
    ObjectIdFilter,
    EventIdFilter,
};

class EventRecipientValue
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

class EventTypeValue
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

class MerchantIdValue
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

class ProfileIdValue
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

class SecretStringValue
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

class WebhookDeliveryAttemptValue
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

class EventListConstraints
{
public:
    void set_created_after(std::optional<PrimitiveDateTimeValue> value)
    {
        created_after = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_after() const noexcept
    {
        return created_after;
    }

    void set_created_before(std::optional<PrimitiveDateTimeValue> value)
    {
        created_before = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_before() const noexcept
    {
        return created_before;
    }

    void set_limit(std::optional<std::uint16_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint16_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::optional<std::uint16_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint16_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_object_id(std::optional<std::string> value)
    {
        object_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_object_id() const noexcept
    {
        return object_id;
    }

    void set_event_id(std::optional<std::string> value)
    {
        event_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_event_id() const noexcept
    {
        return event_id;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_event_classes(std::optional<std::vector<EventClassValue>> value)
    {
        event_classes = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<EventClassValue>>&
    get_event_classes() const noexcept
    {
        return event_classes;
    }

    void set_event_types(std::optional<std::vector<EventTypeValue>> value)
    {
        event_types = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<EventTypeValue>>& get_event_types() const noexcept
    {
        return event_types;
    }

    void set_is_delivered(std::optional<bool> value)
    {
        is_delivered = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_delivered() const noexcept
    {
        return is_delivered;
    }

    void set_recipient(std::optional<EventRecipientValue> value)
    {
        recipient = std::move(value);
    }

    [[nodiscard]] const std::optional<EventRecipientValue>& get_recipient() const noexcept
    {
        return recipient;
    }

    std::optional<PrimitiveDateTimeValue> created_after{};
    std::optional<PrimitiveDateTimeValue> created_before{};
    std::optional<std::string> object_id{};
    std::optional<std::string> event_id{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<std::vector<EventClassValue>> event_classes{};
    std::optional<std::vector<EventTypeValue>> event_types{};
    std::optional<bool> is_delivered{};
    std::optional<EventRecipientValue> recipient{};
    std::optional<std::uint16_t> limit{};
    std::optional<std::uint16_t> offset{};
};

class EventListItemResponse
{
public:
    void set_event_id(std::string value)
    {
        event_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_event_id() const noexcept
    {
        return event_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_object_id(std::string value)
    {
        object_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_object_id() const noexcept
    {
        return object_id;
    }

    void set_event_type(EventTypeValue value)
    {
        event_type = std::move(value);
    }

    [[nodiscard]] const EventTypeValue& get_event_type() const noexcept
    {
        return event_type;
    }

    void set_event_class(EventClassValue value)
    {
        event_class = std::move(value);
    }

    [[nodiscard]] const EventClassValue& get_event_class() const noexcept
    {
        return event_class;
    }

    void set_is_delivery_successful(std::optional<bool> value)
    {
        is_delivery_successful = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_delivery_successful() const noexcept
    {
        return is_delivery_successful;
    }

    void set_initial_attempt_id(std::string value)
    {
        initial_attempt_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_initial_attempt_id() const noexcept
    {
        return initial_attempt_id;
    }

    void set_processor_merchant_id(std::optional<MerchantIdValue> value)
    {
        processor_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_processor_merchant_id() const noexcept
    {
        return processor_merchant_id;
    }

    void set_created(PrimitiveDateTimeValue value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created() const noexcept
    {
        return created;
    }

    std::string event_id{};
    MerchantIdValue merchant_id{};
    ProfileIdValue profile_id{};
    std::string object_id{};
    EventTypeValue event_type{};
    EventClassValue event_class{};
    std::optional<bool> is_delivery_successful{};
    std::string initial_attempt_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    PrimitiveDateTimeValue created{};
};

class OutgoingWebhookRequestContent
{
public:
    void set_body(SecretStringValue value)
    {
        body = std::move(value);
    }

    [[nodiscard]] const SecretStringValue& get_body() const noexcept
    {
        return body;
    }

    void set_headers(std::vector<std::pair<std::string, SecretStringValue>> value)
    {
        headers = std::move(value);
    }

    [[nodiscard]] const std::vector<std::pair<std::string, SecretStringValue>>&
    get_headers() const noexcept
    {
        return headers;
    }

    SecretStringValue body{};
    std::vector<std::pair<std::string, SecretStringValue>> headers{};
};

class OutgoingWebhookResponseContent
{
public:
    void set_body(std::optional<SecretStringValue> value)
    {
        body = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretStringValue>& get_body() const noexcept
    {
        return body;
    }

    void set_headers(std::optional<std::vector<std::pair<std::string, SecretStringValue>>> value)
    {
        headers = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::pair<std::string, SecretStringValue>>>&
    get_headers() const noexcept
    {
        return headers;
    }

    void set_status_code(std::optional<std::uint16_t> value)
    {
        status_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint16_t>& get_status_code() const noexcept
    {
        return status_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    std::optional<SecretStringValue> body{};
    std::optional<std::vector<std::pair<std::string, SecretStringValue>>> headers{};
    std::optional<std::uint16_t> status_code{};
    std::optional<std::string> error_message{};
};

// Typed result of the upstream list_initial_delivery_attempts core function:
// the page of typed EventListItemResponse rows and the separate COUNT. This is
// the real return type used by the handler (no local ad-hoc placeholder).


// ─── unified model ───
class WebhookEvents : public core::behavior::Query<WebhookEvents>
{
public:
    std::string value{};
    std::optional<PrimitiveDateTimeValue> created_after{};
    std::optional<PrimitiveDateTimeValue> created_before{};
    uuids::uuid object_id{};
    uuids::uuid event_id{};
    uuids::uuid profile_id{};
    std::optional<std::vector<EventClassValue>> event_classes{};
    std::optional<std::vector<EventTypeValue>> event_types{};
    std::optional<bool> is_delivered{};
    std::optional<EventRecipientValue> recipient{};
    MerchantIdValue merchant_id{};
    EventTypeValue event_type{};
    EventClassValue event_class{};
    std::optional<bool> is_delivery_successful{};
    std::string initial_attempt_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    PrimitiveDateTimeValue created{};
    std::optional<SecretStringValue> body{};
    std::vector<std::pair<std::string, SecretStringValue>> headers{};
    std::optional<std::uint16_t> status_code{};
    std::optional<std::string> error_message{};
    EventListConstraints constraints{};
    EventListItemResponse event_information{};
    OutgoingWebhookRequestContent request{};
    OutgoingWebhookResponseContent response{};
    std::optional<WebhookDeliveryAttemptValue> delivery_attempt{};
    std::vector<EventListItemResponse> events{};
    std::int64_t total_count{0};
    std::vector<EventListItemResponse> items{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::optional<bool> has_more{};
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
            core::behavior::Audit<WebhookEvents>::audit_metadata(),
            core::behavior::Query<WebhookEvents>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &WebhookEvents::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "created_after",
                    &WebhookEvents::created_after,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "created_before",
                    &WebhookEvents::created_before,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"object_id", &WebhookEvents::object_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"event_id", &WebhookEvents::event_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &WebhookEvents::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "event_classes",
                    &WebhookEvents::event_classes,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"event_types", &WebhookEvents::event_types, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_delivered",
                    &WebhookEvents::is_delivered,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"recipient", &WebhookEvents::recipient, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"merchant_id", &WebhookEvents::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"event_type", &WebhookEvents::event_type, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"event_class", &WebhookEvents::event_class, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_delivery_successful",
                    &WebhookEvents::is_delivery_successful,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "initial_attempt_id",
                    &WebhookEvents::initial_attempt_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "processor_merchant_id",
                    &WebhookEvents::processor_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"created", &WebhookEvents::created, serde::FieldOptions{}>{},
                serde::FieldMeta<"body", &WebhookEvents::body, serde::FieldOptions{}>{},
                serde::FieldMeta<"headers", &WebhookEvents::headers, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"status_code", &WebhookEvents::status_code, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "error_message",
                    &WebhookEvents::error_message,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"constraints", &WebhookEvents::constraints, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "event_information",
                    &WebhookEvents::event_information,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"request", &WebhookEvents::request, serde::FieldOptions{}>{},
                serde::FieldMeta<"response", &WebhookEvents::response, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "delivery_attempt",
                    &WebhookEvents::delivery_attempt,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"events", &WebhookEvents::events, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"total_count", &WebhookEvents::total_count, serde::FieldOptions{}>{},
                serde::FieldMeta<"items", &WebhookEvents::items, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &WebhookEvents::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "count",
                    &WebhookEvents::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &WebhookEvents::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &WebhookEvents::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &WebhookEvents::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &WebhookEvents::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "connector",
                    &WebhookEvents::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &WebhookEvents::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &WebhookEvents::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &WebhookEvents::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &WebhookEvents::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "amount",
                    &WebhookEvents::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &WebhookEvents::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "currency",
                    &WebhookEvents::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &WebhookEvents::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &WebhookEvents::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &WebhookEvents::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &WebhookEvents::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "email",
                    &WebhookEvents::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "name",
                    &WebhookEvents::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "phone",
                    &WebhookEvents::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &WebhookEvents::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{},
                serde::FieldMeta<
                    "address",
                    &WebhookEvents::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 53}>()>{},
                serde::FieldMeta<
                    "billing",
                    &WebhookEvents::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 54}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &WebhookEvents::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 55}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &WebhookEvents::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 56}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &WebhookEvents::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 57}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &WebhookEvents::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 58}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &WebhookEvents::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 59}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &WebhookEvents::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 60}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &WebhookEvents::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 61}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &WebhookEvents::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 62}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &WebhookEvents::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 63}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "event_list_constraints";
    }
};

} // namespace app::dto::webhook_events
