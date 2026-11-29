module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:merchant_connector_webhook_management;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::merchant_connector_webhook_management {

class ConnectorWebhookEventTypeValue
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

enum class ConnectorWebhookScope
{
    NotSpecific,
    PaymentMethodType,
    EventType,
};

enum class Scope
{
    NotSpecific,
    PaymentMethodTypes,
    EventTypes,
};

enum class ScopeIdentifier
{
    NotSpecific,
    PaymentMethodType,
    EventType,
};

enum class ScopeType
{
    NotSpecific,
    PaymentMethodType,
    EventType,
};

class WebhookRegistrationError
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

class WebhookRegistrationStatusValue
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

class WebhookSecretErrorDetails
{
public:
    void set_code(std::optional<std::string> value)
    {
        code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_code() const noexcept
    {
        return code;
    }

    void set_message(std::optional<std::string> value)
    {
        message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_message() const noexcept
    {
        return message;
    }

    std::optional<std::string> code{};
    std::optional<std::string> message{};
};

class WebhookSecretGenerationStatusValue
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

class ConnectorWebhookResponse
{
public:
    void set_connector_webhook_id(std::string value)
    {
        connector_webhook_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector_webhook_id() const noexcept
    {
        return connector_webhook_id;
    }

    void set_event_type(std::optional<ConnectorWebhookEventTypeValue> value)
    {
        event_type = std::move(value);
    }

    [[nodiscard]] const std::optional<ConnectorWebhookEventTypeValue>&
    get_event_type() const noexcept
    {
        return event_type;
    }

    void set_scope(std::optional<ConnectorWebhookScope> value)
    {
        scope = std::move(value);
    }

    [[nodiscard]] const std::optional<ConnectorWebhookScope>& get_scope() const noexcept
    {
        return scope;
    }

    std::string connector_webhook_id{};
    std::optional<ConnectorWebhookEventTypeValue> event_type{};
    std::optional<ConnectorWebhookScope> scope{};
};

class WebhookRegistrationResult
{
public:
    void set_identifier(ScopeIdentifier value)
    {
        identifier = std::move(value);
    }

    [[nodiscard]] const ScopeIdentifier& get_identifier() const noexcept
    {
        return identifier;
    }

    void set_status(WebhookRegistrationStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const WebhookRegistrationStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_connector_webhook_id(std::optional<std::string> value)
    {
        connector_webhook_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_webhook_id() const noexcept
    {
        return connector_webhook_id;
    }

    void set_error(std::optional<WebhookRegistrationError> value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::optional<WebhookRegistrationError>& get_error() const noexcept
    {
        return error;
    }

    ScopeIdentifier identifier{};
    WebhookRegistrationStatusValue status{};
    std::optional<std::string> connector_webhook_id{};
    std::optional<WebhookRegistrationError> error{};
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
class MerchantConnectorWebhookManagement :
    public core::behavior::Query<MerchantConnectorWebhookManagement>
{
public:
    std::string value{};
    std::optional<std::string> code{};
    std::optional<std::string> message{};
    std::optional<SecretSerdeValueValue> scope{};
    std::optional<ConnectorWebhookEventTypeValue> event_type{};
    uuids::uuid connector_webhook_id{};
    ScopeIdentifier identifier{};
    WebhookRegistrationStatusValue status{};
    std::optional<WebhookRegistrationError> error{};
    std::string connector{};
    std::vector<ConnectorWebhookResponse> webhooks{};
    std::optional<WebhookRegistrationStatusValue> webhook_registration_status{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<WebhookSecretGenerationStatusValue> secret_generation_status{};
    std::optional<WebhookSecretErrorDetails> secret_error{};
    std::optional<ScopeType> scope_type{};
    std::optional<std::vector<ScopeIdentifier>> requested{};
    std::optional<std::vector<WebhookRegistrationResult>> results{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
    uuids::uuid merchant_id{};
    uuids::uuid profile_id{};
    uuids::uuid customer_id{};
    uuids::uuid merchant_reference_id{};
    std::optional<std::string> merchant_name{};
    uuids::uuid merchant_connector_id{};
    uuids::uuid attempt_id{};
    uuids::uuid connector_transaction_id{};
    uuids::uuid connector_refund_id{};
    std::int64_t amount{};
    std::int64_t net_amount{};
    std::optional<std::string> currency{};
    std::optional<std::string> surcharge_refund_amount{};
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
            core::behavior::Audit<MerchantConnectorWebhookManagement>::audit_metadata(),
            core::behavior::Query<MerchantConnectorWebhookManagement>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "value",
                    &MerchantConnectorWebhookManagement::value,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "code",
                    &MerchantConnectorWebhookManagement::code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "message",
                    &MerchantConnectorWebhookManagement::message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "scope",
                    &MerchantConnectorWebhookManagement::scope,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "event_type",
                    &MerchantConnectorWebhookManagement::event_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_webhook_id",
                    &MerchantConnectorWebhookManagement::connector_webhook_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "identifier",
                    &MerchantConnectorWebhookManagement::identifier,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "status",
                    &MerchantConnectorWebhookManagement::status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "error",
                    &MerchantConnectorWebhookManagement::error,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector",
                    &MerchantConnectorWebhookManagement::connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "webhooks",
                    &MerchantConnectorWebhookManagement::webhooks,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "webhook_registration_status",
                    &MerchantConnectorWebhookManagement::webhook_registration_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "error_code",
                    &MerchantConnectorWebhookManagement::error_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "error_message",
                    &MerchantConnectorWebhookManagement::error_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "secret_generation_status",
                    &MerchantConnectorWebhookManagement::secret_generation_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "secret_error",
                    &MerchantConnectorWebhookManagement::secret_error,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "scope_type",
                    &MerchantConnectorWebhookManagement::scope_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "requested",
                    &MerchantConnectorWebhookManagement::requested,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "results",
                    &MerchantConnectorWebhookManagement::results,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &MerchantConnectorWebhookManagement::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "count",
                    &MerchantConnectorWebhookManagement::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &MerchantConnectorWebhookManagement::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &MerchantConnectorWebhookManagement::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &MerchantConnectorWebhookManagement::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &MerchantConnectorWebhookManagement::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &MerchantConnectorWebhookManagement::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &MerchantConnectorWebhookManagement::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &MerchantConnectorWebhookManagement::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &MerchantConnectorWebhookManagement::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &MerchantConnectorWebhookManagement::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &MerchantConnectorWebhookManagement::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &MerchantConnectorWebhookManagement::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "amount",
                    &MerchantConnectorWebhookManagement::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &MerchantConnectorWebhookManagement::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "currency",
                    &MerchantConnectorWebhookManagement::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &MerchantConnectorWebhookManagement::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &MerchantConnectorWebhookManagement::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &MerchantConnectorWebhookManagement::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "email",
                    &MerchantConnectorWebhookManagement::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "name",
                    &MerchantConnectorWebhookManagement::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "phone",
                    &MerchantConnectorWebhookManagement::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &MerchantConnectorWebhookManagement::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "address",
                    &MerchantConnectorWebhookManagement::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "billing",
                    &MerchantConnectorWebhookManagement::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &MerchantConnectorWebhookManagement::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &MerchantConnectorWebhookManagement::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &MerchantConnectorWebhookManagement::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &MerchantConnectorWebhookManagement::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &MerchantConnectorWebhookManagement::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &MerchantConnectorWebhookManagement::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &MerchantConnectorWebhookManagement::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &MerchantConnectorWebhookManagement::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &MerchantConnectorWebhookManagement::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "connector_webhook_event_type_value";
    }
};

} // namespace app::dto::merchant_connector_webhook_management
