module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:webhooks;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::webhooks {

// ─── helper enums / value types retained from the original DTO ───
enum class AuthenticationIdType
{
    AuthenticationId,
    ConnectorAuthenticationId,
};
enum class InvoiceIdType
{
    ConnectorInvoiceId,
};
enum class MandateIdType
{
    MandateId,
    ConnectorMandateId,
};
enum class PayoutIdType
{
    PayoutAttemptId,
    ConnectorPayoutId,
};
enum class RefundIdType
{
    RefundId,
    ConnectorRefundId,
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
enum class ObjectReferenceId
{
    PaymentId,
    RefundId,
    MandateId,
    ExternalAuthenticationID,
    PayoutId,
    InvoiceId,
    SubscriptionId,
};
enum class OutgoingWebhookContent
{
    PaymentDetails,
    RefundDetails,
    DisputeDetails,
    MandateDetails,
    PayoutDetails,
    SubscriptionDetails,
    RecoveryRetryDetails,
};
enum class IncomingWebhookEvent
{
    PaymentIntentFailure,
    PaymentIntentSuccess,
    PaymentIntentProcessing,
    PaymentIntentPartiallyFunded,
    PaymentIntentCancelled,
    PaymentIntentCancelFailure,
    PaymentIntentAuthorizationSuccess,
    PaymentIntentAuthorizationFailure,
    PaymentIntentExtendAuthorizationSuccess,
    PaymentIntentExtendAuthorizationFailure,
    PaymentIntentCaptureSuccess,
    PaymentIntentCaptureFailure,
    PaymentIntentExpired,
    PaymentActionRequired,
    PaymentAssociatedDataUpdate,
    EventNotSupported,
    SourceChargeable,
    SourceTransactionCreated,
    RefundFailure,
    RefundSuccess,
    RefundReview,
    DisputeOpened,
    DisputeExpired,
    DisputeAccepted,
    DisputeCancelled,
    DisputeChallenged,
    DisputeWon,
    DisputeLost,
    MandateActive,
    MandateRevoked,
    MandateActionRequired,
    EndpointVerification,
    ExternalAuthenticationARes,
    FrmApproved,
    FrmRejected,
    PayoutSuccess,
    PayoutFailure,
    PayoutProcessing,
    PayoutCancelled,
    PayoutCreated,
    PayoutExpired,
    PayoutReversed,
    RecoveryPaymentFailure,
    RecoveryPaymentSuccess,
    RecoveryPaymentPending,
    RecoveryInvoiceCancel,
    SetupWebhook,
    InvoiceGenerated,
};
enum class WebhookFlow
{
    Payment,
    Payout,
    Refund,
    Dispute,
    Subscription,
    ReturnResponse,
    BankTransfer,
    Mandate,
    AssociatedDataUpdate,
    ExternalAuthentication,
    FraudCheck,
    Recovery,
    Setup,
};
enum class WebhookResponseTracker
{
    Payment,
    Payout,
    Refund,
    Dispute,
    Mandate,
    PaymentMethod,
    NoEffect,
    Relay,
};
enum class WebhookResponseKind : std::uint8_t
{
    STATUS_OK,         // WebhookResponse::StatusOk
    JSON,              // WebhookResponse::Json(R)
    TEXT_PLAIN,        // WebhookResponse::TextPlain(String)
    FILE_DATA,         // WebhookResponse::FileData((Vec<u8>, Mime))
    JSON_WITH_HEADERS, // WebhookResponse::JsonWithHeaders((R, Vec<(String, Maskable<String>)>))
};

class WebhookResponse
{
public:
    using Header = std::pair<std::string, std::string>;

    WebhookResponse() = default; // upstream trait default: StatusOk

    [[nodiscard]] static WebhookResponse status_ok() noexcept
    {
        return WebhookResponse{};
    }

    [[nodiscard]] static WebhookResponse json(std::string body)
    {
        WebhookResponse response;
        response.m_kind = WebhookResponseKind::JSON;
        response.m_body = std::move(body);
        return response;
    }

    [[nodiscard]] static WebhookResponse text_plain(std::string body)
    {
        WebhookResponse response;
        response.m_kind = WebhookResponseKind::TEXT_PLAIN;
        response.m_body = std::move(body);
        return response;
    }

    [[nodiscard]] static WebhookResponse file_data(std::vector<std::uint8_t> data, std::string mime)
    {
        WebhookResponse response;
        response.m_kind = WebhookResponseKind::FILE_DATA;
        response.m_file_data = std::move(data);
        response.m_mime = std::move(mime);
        return response;
    }

    [[nodiscard]] static WebhookResponse
    json_with_headers(std::string body, std::vector<Header> headers)
    {
        WebhookResponse response;
        response.m_kind = WebhookResponseKind::JSON_WITH_HEADERS;
        response.m_body = std::move(body);
        response.m_headers = std::move(headers);
        return response;
    }

    void set_kind(WebhookResponseKind value) noexcept
    {
        m_kind = value;
    }

    [[nodiscard]] WebhookResponseKind kind() const noexcept
    {
        return m_kind;
    }

    void set_body(std::string value)
    {
        m_body = std::move(value);
    }

    [[nodiscard]] const std::string& body() const noexcept
    {
        return m_body;
    }

    void set_file_data(std::vector<std::uint8_t> value)
    {
        m_file_data = std::move(value);
    }

    [[nodiscard]] const std::vector<std::uint8_t>& file_data() const noexcept
    {
        return m_file_data;
    }

    void set_mime(std::string value)
    {
        m_mime = std::move(value);
    }

    [[nodiscard]] const std::string& mime() const noexcept
    {
        return m_mime;
    }

    void set_headers(std::vector<Header> value)
    {
        m_headers = std::move(value);
    }

    [[nodiscard]] const std::vector<Header>& headers() const noexcept
    {
        return m_headers;
    }

private:
    WebhookResponseKind m_kind{WebhookResponseKind::STATUS_OK};
    std::string m_body{};
    std::vector<std::uint8_t> m_file_data{};
    std::string m_mime{};
    std::vector<Header> m_headers{};
};

// ─── unified model ───

class Webhooks : public core::behavior::Query<Webhooks>
{
public:
    std::optional<std::string> additional_secret{};
    OutgoingWebhookContent content{};
    std::string event_id{};
    EventTypeValue event_type{};
    ObjectReferenceId object_reference_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    std::vector<std::uint8_t> resource_object{};
    std::vector<std::uint8_t> secret{};
    PrimitiveDateTimeValue timestamp{};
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
            core::behavior::Audit<Webhooks>::audit_metadata(),
            core::behavior::Query<Webhooks>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "additional_secret",
                    &Webhooks::additional_secret,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"content", &Webhooks::content, serde::FieldOptions{}>{},
                serde::FieldMeta<"event_id", &Webhooks::event_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"event_type", &Webhooks::event_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "object_reference_id",
                    &Webhooks::object_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "processor_merchant_id",
                    &Webhooks::processor_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "resource_object",
                    &Webhooks::resource_object,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"secret", &Webhooks::secret, serde::FieldOptions{}>{},
                serde::FieldMeta<"timestamp", &Webhooks::timestamp, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Webhooks::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Webhooks::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "count",
                    &Webhooks::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Webhooks::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Webhooks::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Webhooks::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Webhooks::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Webhooks::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Webhooks::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Webhooks::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Webhooks::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Webhooks::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Webhooks::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Webhooks::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Webhooks::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Webhooks::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Webhooks::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Webhooks::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Webhooks::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Webhooks::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Webhooks::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Webhooks::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Webhooks::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "email",
                    &Webhooks::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "name",
                    &Webhooks::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Webhooks::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Webhooks::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "address",
                    &Webhooks::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Webhooks::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Webhooks::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Webhooks::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Webhooks::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Webhooks::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Webhooks::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Webhooks::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Webhooks::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Webhooks::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Webhooks::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "incoming_webhook_details";
    }
};

} // namespace app::dto::webhooks
