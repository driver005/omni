module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:payments;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::model::payments {

enum class Amount
{
    Value,
    Zero,
};

class AmountFilter
{
public:
    void set_start_amount(std::optional<std::int64_t> value)
    {
        start_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_start_amount() const noexcept
    {
        return start_amount;
    }

    void set_end_amount(std::optional<std::int64_t> value)
    {
        end_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_end_amount() const noexcept
    {
        return end_amount;
    }

    std::optional<std::int64_t> end_amount{};
    std::optional<std::int64_t> start_amount{};
};

class AttemptStatusValue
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

class AuthenticationStatusValue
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

class AuthenticationTypeValue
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

class AuthorizationStatusValue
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

class BillingDescriptorValue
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

class BillingFrequencyValue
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


enum class CalculationType
{
    Percentage,
    FlatAmount,
};

class CaptureMethodValue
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

class CaptureStatusValue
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

class CardBinValue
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

class CardDiscoveryValue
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

class CavvAlgorithmValue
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

class CryptoData
{
public:
    void set_pay_currency(std::optional<std::string> value)
    {
        pay_currency = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_pay_currency() const noexcept
    {
        return pay_currency;
    }

    void set_network(std::optional<std::string> value)
    {
        network = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network() const noexcept
    {
        return network;
    }

    std::optional<std::string> pay_currency{};
    std::optional<std::string> network{};
};

enum class Cryptogram
{
    Cavv,
};

class CtpServiceProviderValue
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

class CustomerAcceptanceValue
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

class CustomerDocumentDetailsValue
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

class CustomerPaymentMethodResponseItemValue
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

class DecoupledAuthenticationTypeValue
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

class DescriptionValue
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

enum class DeviceChannel
{
    App,
    Browser,
};

class DeviceDetails
{
public:
    void set_device_type(std::optional<std::string> value)
    {
        device_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_device_type() const noexcept
    {
        return device_type;
    }

    void set_device_brand(std::optional<std::string> value)
    {
        device_brand = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_device_brand() const noexcept
    {
        return device_brand;
    }

    void set_device_os(std::optional<std::string> value)
    {
        device_os = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_device_os() const noexcept
    {
        return device_os;
    }

    void set_device_display(std::optional<std::string> value)
    {
        device_display = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_device_display() const noexcept
    {
        return device_display;
    }

    std::optional<std::string> device_type{};
    std::optional<std::string> device_brand{};
    std::optional<std::string> device_os{};
    std::optional<std::string> device_display{};
};

class DiscountPercentageValue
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

class DisputeResponsePaymentsRetrieveValue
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

class EnableOvercaptureBoolValue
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

class EnablePartialAuthorizationBoolValue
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

class ErrorDetails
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

    void set_reason(std::optional<std::string> value)
    {
        reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_reason() const noexcept
    {
        return reason;
    }

    void set_unified_code(std::optional<std::string> value)
    {
        unified_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unified_code() const noexcept
    {
        return unified_code;
    }

    void set_unified_message(std::optional<std::string> value)
    {
        unified_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unified_message() const noexcept
    {
        return unified_message;
    }

    void set_network_advice_code(std::optional<std::string> value)
    {
        network_advice_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_advice_code() const noexcept
    {
        return network_advice_code;
    }

    void set_network_decline_code(std::optional<std::string> value)
    {
        network_decline_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_decline_code() const noexcept
    {
        return network_decline_code;
    }

    void set_network_error_message(std::optional<std::string> value)
    {
        network_error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_error_message() const noexcept
    {
        return network_error_message;
    }

    std::string code{};
    std::string message{};
    std::optional<std::string> reason{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<std::string> network_advice_code{};
    std::optional<std::string> network_decline_code{};
    std::optional<std::string> network_error_message{};
};

class ExemptionIndicatorValue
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

class ExtendedAuthorizationAppliedBoolValue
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

class ExtendedCardInfoResponse
{
public:
    void set_payload(std::string value)
    {
        payload = std::move(value);
    }

    [[nodiscard]] const std::string& get_payload() const noexcept
    {
        return payload;
    }

    std::string payload{};
};

class FingerprintTypeValue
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

class FrmMessage
{
public:
    void set_frm_name(std::string value)
    {
        frm_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_frm_name() const noexcept
    {
        return frm_name;
    }

    void set_frm_transaction_id(std::optional<std::string> value)
    {
        frm_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_frm_transaction_id() const noexcept
    {
        return frm_transaction_id;
    }

    void set_frm_transaction_type(std::optional<std::string> value)
    {
        frm_transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_frm_transaction_type() const noexcept
    {
        return frm_transaction_type;
    }

    void set_frm_status(std::optional<std::string> value)
    {
        frm_status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_frm_status() const noexcept
    {
        return frm_status;
    }

    void set_frm_score(std::optional<std::int32_t> value)
    {
        frm_score = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int32_t>& get_frm_score() const noexcept
    {
        return frm_score;
    }

    void set_frm_reason(std::optional<serde::Value> value)
    {
        frm_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_frm_reason() const noexcept
    {
        return frm_reason;
    }

    void set_frm_error(std::optional<std::string> value)
    {
        frm_error = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_frm_error() const noexcept
    {
        return frm_error;
    }

    std::string frm_name{};
    std::optional<std::string> frm_transaction_id{};
    std::optional<std::string> frm_transaction_type{};
    std::optional<std::string> frm_status{};
    std::optional<std::int32_t> frm_score{};
    std::optional<serde::Value> frm_reason{};
    std::optional<std::string> frm_error{};
};

class GlobalAttemptIdValue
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

class GlobalCustomerIdValue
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

class GlobalPaymentMethodIdValue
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


enum class GpaySessionTokenResponse
{
    ThirdPartyResponse,
    GooglePaySession,
};

class HyperswitchVaultData
{
public:
    void set_sdk_authorization(std::string value)
    {
        sdk_authorization = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_authorization() const noexcept
    {
        return sdk_authorization;
    }

    std::string sdk_authorization{};
};

enum class IframeData
{
    ThreedsInvokeAndCompleteAutorize,
};

class InitiatorValue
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

class InstallmentDataValue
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

class InstallmentOptionValue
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

enum class IntegrationType
{
    Client,
    Server,
};

class InternalVaultSessionDetails
{
public:
    void set_sdk_authorization(std::string value)
    {
        sdk_authorization = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_authorization() const noexcept
    {
        return sdk_authorization;
    }

    std::string sdk_authorization{};
};

class IpAddrValue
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

class KlarnaSdkPaymentMethod
{
public:
    void set_payment_type(std::optional<std::string> value)
    {
        payment_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_type() const noexcept
    {
        return payment_type;
    }

    std::optional<std::string> payment_type{};
};

class KlarnaSdkPaymentMethodResponse
{
public:
    void set_payment_type(std::optional<std::string> value)
    {
        payment_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_type() const noexcept
    {
        return payment_type;
    }

    std::optional<std::string> payment_type{};
};

class KlarnaSessionTokenResponse
{
public:
    void set_session_token(std::string value)
    {
        session_token = std::move(value);
    }

    [[nodiscard]] const std::string& get_session_token() const noexcept
    {
        return session_token;
    }

    void set_session_id(std::string value)
    {
        session_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_session_id() const noexcept
    {
        return session_id;
    }

    std::string session_token{};
    std::string session_id{};
};

enum class MandateType
{
    SingleUse,
    MultiUse,
};

class ManualUpdateIntentStatusValue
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

class MaskedRecipientDetailsValue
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

class MitCategoryValue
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

class MitExemptionRequestValue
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


enum class MobilePaymentConsent
{
    ConsentRequired,
    ConsentNotRequired,
    ConsentOptional,
};

enum class MobilePaymentData
{
    DirectCarrierBilling,
};

class NetellerData
{
public:
};

class NetworkDetails
{
public:
    void set_network_advice_code(std::optional<std::string> value)
    {
        network_advice_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_advice_code() const noexcept
    {
        return network_advice_code;
    }

    std::optional<std::string> network_advice_code{};
};

class NetworkTokenValue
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


enum class NextActionType
{
    RedirectToUrl,
    DisplayQrCode,
    InvokeSdkClient,
    TriggerApi,
    DisplayBankTransferInformation,
    DisplayWaitScreen,
    CollectOtp,
    RedirectInsidePopup,
    InvokeUpiIntentSdk,
    InvokeUpiQrFlow,
};

class NonZeroU8Value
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

class NullObject
{
public:
};

class OfferSelection
{
public:
    void set_offer_quote_ids(std::vector<std::string> value)
    {
        offer_quote_ids = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_offer_quote_ids() const noexcept
    {
        return offer_quote_ids;
    }

    std::vector<std::string> offer_quote_ids{};
};

enum class OpenBankingData
{
    OpenBankingPIS,
};

class OpenBankingSessionToken
{
public:
    void set_open_banking_session_token(std::string value)
    {
        open_banking_session_token = std::move(value);
    }

    [[nodiscard]] const std::string& get_open_banking_session_token() const noexcept
    {
        return open_banking_session_token;
    }

    std::string open_banking_session_token{};
};

class OptionalEncryptableEmailValue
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

class OptionalEncryptableSecretStringValue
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

class OvercaptureEnabledBoolValue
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

class PMBalanceCheckFailureResponse
{
public:
    void set_error(std::string value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::string& get_error() const noexcept
    {
        return error;
    }

    std::string error{};
};

class PageOffsetValue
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

class PageSizeValue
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

class PartnerMerchantIdentifierDetailsValue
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

enum class PayLaterData
{
    KlarnaRedirect,
    KlarnaSdk,
    AffirmRedirect,
    AfterpayClearpayRedirect,
    PayBrightRedirect,
    FlexitiRedirect,
    WalleyRedirect,
    AlmaRedirect,
    AtomeRedirect,
    BreadpayRedirect,
    PayjustnowRedirect,
};


enum class PaymentAllowanceType
{
    Exact,
    Partial,
    Flexible,
};

class PaymentChannelValue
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

class PaymentExperienceValue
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

enum class PaymentIdType
{
    PaymentIntentId,
    ConnectorTransactionId,
    PaymentAttemptId,
};

class PaymentLinkBackgroundImageConfigValue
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

class PaymentLinkConfigRequestValue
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

class PaymentLinkDetailsLayoutValue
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

class PaymentLinkResponse
{
public:
    void set_link(std::string value)
    {
        link = std::move(value);
    }

    [[nodiscard]] const std::string& get_link() const noexcept
    {
        return link;
    }

    void set_secure_link(std::optional<std::string> value)
    {
        secure_link = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_secure_link() const noexcept
    {
        return secure_link;
    }

    void set_payment_link_id(std::string value)
    {
        payment_link_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_link_id() const noexcept
    {
        return payment_link_id;
    }

    std::string link{};
    std::optional<std::string> secure_link{};
    std::string payment_link_id{};
};

class PaymentLinkSdkLabelTypeValue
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

class PaymentLinkShowSdkTermsValue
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

enum class PaymentLinkStatus
{
    Active,
    Expired,
};

class PaymentLinkTransactionDetailsValue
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

class PaymentMethodListResultValue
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

class PaymentMethodStatusValue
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

class PaymentMethodSubtypeSpecificDataValue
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

class PaymentMethodsConfigValue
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

enum class PaymentOp
{
    Create,
    Update,
    Confirm,
};

class PaymentReferenceIdValue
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

class PaymentsAggregateResponse
{
public:
    void set_status_with_count(std::unordered_map<std::string, std::int64_t> value)
    {
        status_with_count = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::int64_t>&
    get_status_with_count() const noexcept
    {
        return status_with_count;
    }

    std::unordered_map<std::string, std::int64_t> status_with_count{};
};

class PaymentsStatusRequest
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

    void set_expand_attempts(bool value)
    {
        expand_attempts = std::move(value);
    }

    [[nodiscard]] const bool& get_expand_attempts() const noexcept
    {
        return expand_attempts;
    }

    void set_param(std::optional<std::string> value)
    {
        param = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_param() const noexcept
    {
        return param;
    }

    void set_return_raw_connector_response(std::optional<bool> value)
    {
        return_raw_connector_response = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_return_raw_connector_response() const noexcept
    {
        return return_raw_connector_response;
    }

    bool force_sync{};
    bool expand_attempts{};
    std::optional<std::string> param{};
    std::optional<bool> return_raw_connector_response{};
};

class PayseraData
{
public:
};

class PollConfig
{
public:
    void set_delay_in_secs(std::uint16_t value)
    {
        delay_in_secs = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_delay_in_secs() const noexcept
    {
        return delay_in_secs;
    }

    void set_frequency(std::uint16_t value)
    {
        frequency = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_frequency() const noexcept
    {
        return frequency;
    }

    std::uint16_t delay_in_secs{};
    std::uint16_t frequency{};
};

class PollConfigResponse
{
public:
    void set_poll_id(std::string value)
    {
        poll_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_poll_id() const noexcept
    {
        return poll_id;
    }

    void set_delay_in_secs(std::int8_t value)
    {
        delay_in_secs = std::move(value);
    }

    [[nodiscard]] const std::int8_t& get_delay_in_secs() const noexcept
    {
        return delay_in_secs;
    }

    void set_frequency(std::int8_t value)
    {
        frequency = std::move(value);
    }

    [[nodiscard]] const std::int8_t& get_frequency() const noexcept
    {
        return frequency;
    }

    std::string poll_id{};
    std::int8_t delay_in_secs{};
    std::int8_t frequency{};
};

class ProcessorPaymentTokenValue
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

class ProductTypeValue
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


enum class RealTimePaymentData
{
    Fps,
    DuitNow,
    PromptPay,
    VietQr,
    Qris,
};

class RecommendedActionValue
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

class RecordAttemptErrorDetails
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

    void set_network_advice_code(std::optional<std::string> value)
    {
        network_advice_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_advice_code() const noexcept
    {
        return network_advice_code;
    }

    void set_network_decline_code(std::optional<std::string> value)
    {
        network_decline_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_decline_code() const noexcept
    {
        return network_decline_code;
    }

    void set_network_error_message(std::optional<std::string> value)
    {
        network_error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_error_message() const noexcept
    {
        return network_error_message;
    }

    std::string code{};
    std::string message{};
    std::optional<std::string> network_advice_code{};
    std::optional<std::string> network_decline_code{};
    std::optional<std::string> network_error_message{};
};

class RecoveryNextRetryValue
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

enum class RecoveryPaymentsCreateResponse
{
    Recorded,
    Accepted,
};

class RecoveryStatusValue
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

class RecoveryTransactionStatusValue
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

class RecurringDetailsValue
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

class RefundResponseValue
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

class RequestExtendedAuthorizationBoolValue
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

class RequiredFieldInfoValue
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

class RetrievePaymentLinkRequest
{
public:
    void set_client_secret(std::optional<std::string> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    std::optional<std::string> client_secret{};
};

class RevolutPayData
{
public:
};

class Revolv3Data
{
public:
    void set_processor(std::optional<std::string> value)
    {
        processor = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_processor() const noexcept
    {
        return processor;
    }

    std::optional<std::string> processor{};
};

class RoutingApproachValue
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

class RoutingIdValue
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


enum class SdkType
{
    DefaultSdk,
    SplitSdk,
    LimitedSdk,
    BrowserSdk,
    ShellSdk,
};

class SdkUpiUriInformation
{
public:
    void set_sdk_uri(std::string value)
    {
        sdk_uri = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_uri() const noexcept
    {
        return sdk_uri;
    }

    std::string sdk_uri{};
};

class SemanticVersionValue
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

enum class SessionToken
{
    GooglePay,
    SamsungPay,
    Klarna,
    Paypal,
    ApplePay,
    OpenBanking,
    Paze,
    ClickToPay,
    AmazonPay,
    NoSessionTokenReceived,
};

enum class SessionTokensResult
{
    Success,
    Failed,
};

class SkrillData
{
public:
};

class SofortBilling
{
public:
    void set_billing_country(std::string value)
    {
        billing_country = std::move(value);
    }

    [[nodiscard]] const std::string& get_billing_country() const noexcept
    {
        return billing_country;
    }

    std::string billing_country{};
};

enum class SortBy
{
    Asc,
    Desc,
};

class StatementDescriptorValue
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

class SurchargeCalculationOverrideValue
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

class SurchargeErrorDetailsValue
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

class SwishQrData
{
public:
};

class TaxCalculationOverrideValue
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

enum class ThreeDsCompletionIndicator
{
    Success,
    Failure,
    NotAvailable,
};

enum class ThreeDsMethodData
{
    AcsThreeDsMethodData,
};

class TimeRangeValue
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

class TokenizationValue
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

class TransactionStatusValue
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

class UpiAdditionalDataValue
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

enum class UpiData
{
    UpiCollect,
    UpiIntent,
    UpiQr,
};

enum class UpiSource
{
    UpiCc,
    UpiCl,
    UpiAccount,
    UpiCcCl,
    UpiPpi,
    UpiVoucher,
};

class UrlDetails
{
public:
    void set_url(std::string value)
    {
        url = std::move(value);
    }

    [[nodiscard]] const std::string& get_url() const noexcept
    {
        return url;
    }

    void set_method(std::string value)
    {
        method = std::move(value);
    }

    [[nodiscard]] const std::string& get_method() const noexcept
    {
        return method;
    }

    std::string url{};
    std::string method{};
};


enum class VaultDetailsResponse
{
    Hyperswitch,
    Vgs,
};

enum class VaultSessionDetails
{
    Vgs,
    HyperswitchVault,
};

enum class VoucherData
{
    Boleto,
    Efecty,
    PagoEfectivo,
    RedCompra,
    RedPagos,
    Alfamart,
    Indomaret,
    Oxxo,
    SevenEleven,
    Lawson,
    MiniStop,
    FamilyMart,
    Seicomart,
    PayEasy,
};

enum class WalletResponseData
{
    ApplePay,
    GooglePay,
    SamsungPay,
    Paypal,
};

class WeChatPay
{
public:
};

class AchBillingDetails
{
public:
    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    std::optional<EmailValue> email{};
};

class AchTransfer
{
public:
    void set_account_number(SecretValue value)
    {
        account_number = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_account_number() const noexcept
    {
        return account_number;
    }

    void set_bank_name(std::string value)
    {
        bank_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_bank_name() const noexcept
    {
        return bank_name;
    }

    void set_routing_number(SecretValue value)
    {
        routing_number = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_routing_number() const noexcept
    {
        return routing_number;
    }

    void set_swift_code(SecretValue value)
    {
        swift_code = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_swift_code() const noexcept
    {
        return swift_code;
    }

    SecretValue account_number{};
    std::string bank_name{};
    SecretValue routing_number{};
    SecretValue swift_code{};
};

class AdditionalNetworkTokenInfo
{
public:
    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_bank_code(std::optional<std::string> value)
    {
        bank_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bank_code() const noexcept
    {
        return bank_code;
    }

    void set_last4(std::optional<std::string> value)
    {
        last4 = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_last4() const noexcept
    {
        return last4;
    }

    void set_token_isin(std::optional<std::string> value)
    {
        token_isin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_token_isin() const noexcept
    {
        return token_isin;
    }

    void set_token_exp_month(std::optional<SecretValue> value)
    {
        token_exp_month = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_token_exp_month() const noexcept
    {
        return token_exp_month;
    }

    void set_token_exp_year(std::optional<SecretValue> value)
    {
        token_exp_year = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_token_exp_year() const noexcept
    {
        return token_exp_year;
    }

    void set_card_holder_name(std::optional<SecretValue> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_par(std::optional<SecretValue> value)
    {
        par = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_par() const noexcept
    {
        return par;
    }

    std::optional<std::string> card_issuer{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> bank_code{};
    std::optional<std::string> last4{};
    std::optional<std::string> token_isin{};
    std::optional<SecretValue> token_exp_month{};
    std::optional<SecretValue> token_exp_year{};
    std::optional<SecretValue> card_holder_name{};
    std::optional<SecretValue> par{};
};

class AlfamartVoucherData
{
public:
    void set_first_name(std::optional<SecretValue> value)
    {
        first_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_first_name() const noexcept
    {
        return first_name;
    }

    void set_last_name(std::optional<SecretValue> value)
    {
        last_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_last_name() const noexcept
    {
        return last_name;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    std::optional<SecretValue> first_name{};
    std::optional<SecretValue> last_name{};
    std::optional<EmailValue> email{};
};

class AmountDetails
{
public:
    void set_order_amount(Amount value)
    {
        order_amount = std::move(value);
    }

    [[nodiscard]] const Amount& get_order_amount() const noexcept
    {
        return order_amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_skip_external_tax_calculation(TaxCalculationOverrideValue value)
    {
        skip_external_tax_calculation = std::move(value);
    }

    [[nodiscard]] const TaxCalculationOverrideValue&
    get_skip_external_tax_calculation() const noexcept
    {
        return skip_external_tax_calculation;
    }

    void set_skip_surcharge_calculation(SurchargeCalculationOverrideValue value)
    {
        skip_surcharge_calculation = std::move(value);
    }

    [[nodiscard]] const SurchargeCalculationOverrideValue&
    get_skip_surcharge_calculation() const noexcept
    {
        return skip_surcharge_calculation;
    }

    void set_surcharge_amount(std::optional<MinorUnitValue> value)
    {
        surcharge_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_surcharge_amount() const noexcept
    {
        return surcharge_amount;
    }

    void set_tax_on_surcharge(std::optional<MinorUnitValue> value)
    {
        tax_on_surcharge = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_tax_on_surcharge() const noexcept
    {
        return tax_on_surcharge;
    }

    Amount order_amount{};
    CurrencyValue currency{};
    std::optional<MinorUnitValue> shipping_cost{};
    std::optional<MinorUnitValue> order_tax_amount{};
    TaxCalculationOverrideValue skip_external_tax_calculation{};
    SurchargeCalculationOverrideValue skip_surcharge_calculation{};
    std::optional<MinorUnitValue> surcharge_amount{};
    std::optional<MinorUnitValue> tax_on_surcharge{};
};

class AmountDetailsResponse
{
public:
    void set_order_amount(MinorUnitValue value)
    {
        order_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_order_amount() const noexcept
    {
        return order_amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_external_tax_calculation(TaxCalculationOverrideValue value)
    {
        external_tax_calculation = std::move(value);
    }

    [[nodiscard]] const TaxCalculationOverrideValue& get_external_tax_calculation() const noexcept
    {
        return external_tax_calculation;
    }

    void set_surcharge_calculation(SurchargeCalculationOverrideValue value)
    {
        surcharge_calculation = std::move(value);
    }

    [[nodiscard]] const SurchargeCalculationOverrideValue&
    get_surcharge_calculation() const noexcept
    {
        return surcharge_calculation;
    }

    void set_surcharge_amount(std::optional<MinorUnitValue> value)
    {
        surcharge_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_surcharge_amount() const noexcept
    {
        return surcharge_amount;
    }

    void set_tax_on_surcharge(std::optional<MinorUnitValue> value)
    {
        tax_on_surcharge = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_tax_on_surcharge() const noexcept
    {
        return tax_on_surcharge;
    }

    void set_amount_captured(std::optional<MinorUnitValue> value)
    {
        amount_captured = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_captured() const noexcept
    {
        return amount_captured;
    }

    MinorUnitValue order_amount{};
    CurrencyValue currency{};
    std::optional<MinorUnitValue> shipping_cost{};
    std::optional<MinorUnitValue> order_tax_amount{};
    TaxCalculationOverrideValue external_tax_calculation{};
    SurchargeCalculationOverrideValue surcharge_calculation{};
    std::optional<MinorUnitValue> surcharge_amount{};
    std::optional<MinorUnitValue> tax_on_surcharge{};
    std::optional<MinorUnitValue> amount_captured{};
};

class AmountDetailsSetter
{
public:
    void set_order_amount(Amount value)
    {
        order_amount = std::move(value);
    }

    [[nodiscard]] const Amount& get_order_amount() const noexcept
    {
        return order_amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_skip_external_tax_calculation(TaxCalculationOverrideValue value)
    {
        skip_external_tax_calculation = std::move(value);
    }

    [[nodiscard]] const TaxCalculationOverrideValue&
    get_skip_external_tax_calculation() const noexcept
    {
        return skip_external_tax_calculation;
    }

    void set_skip_surcharge_calculation(SurchargeCalculationOverrideValue value)
    {
        skip_surcharge_calculation = std::move(value);
    }

    [[nodiscard]] const SurchargeCalculationOverrideValue&
    get_skip_surcharge_calculation() const noexcept
    {
        return skip_surcharge_calculation;
    }

    void set_surcharge_amount(std::optional<MinorUnitValue> value)
    {
        surcharge_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_surcharge_amount() const noexcept
    {
        return surcharge_amount;
    }

    void set_tax_on_surcharge(std::optional<MinorUnitValue> value)
    {
        tax_on_surcharge = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_tax_on_surcharge() const noexcept
    {
        return tax_on_surcharge;
    }

    Amount order_amount{};
    CurrencyValue currency{};
    std::optional<MinorUnitValue> shipping_cost{};
    std::optional<MinorUnitValue> order_tax_amount{};
    TaxCalculationOverrideValue skip_external_tax_calculation{};
    SurchargeCalculationOverrideValue skip_surcharge_calculation{};
    std::optional<MinorUnitValue> surcharge_amount{};
    std::optional<MinorUnitValue> tax_on_surcharge{};
};

class AmountDetailsUpdate
{
public:
    void set_order_amount(std::optional<Amount> value)
    {
        order_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<Amount>& get_order_amount() const noexcept
    {
        return order_amount;
    }

    void set_currency(std::optional<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_skip_external_tax_calculation(std::optional<TaxCalculationOverrideValue> value)
    {
        skip_external_tax_calculation = std::move(value);
    }

    [[nodiscard]] const std::optional<TaxCalculationOverrideValue>&
    get_skip_external_tax_calculation() const noexcept
    {
        return skip_external_tax_calculation;
    }

    void set_skip_surcharge_calculation(std::optional<SurchargeCalculationOverrideValue> value)
    {
        skip_surcharge_calculation = std::move(value);
    }

    [[nodiscard]] const std::optional<SurchargeCalculationOverrideValue>&
    get_skip_surcharge_calculation() const noexcept
    {
        return skip_surcharge_calculation;
    }

    void set_surcharge_amount(std::optional<MinorUnitValue> value)
    {
        surcharge_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_surcharge_amount() const noexcept
    {
        return surcharge_amount;
    }

    void set_tax_on_surcharge(std::optional<MinorUnitValue> value)
    {
        tax_on_surcharge = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_tax_on_surcharge() const noexcept
    {
        return tax_on_surcharge;
    }

    std::optional<Amount> order_amount{};
    std::optional<CurrencyValue> currency{};
    std::optional<MinorUnitValue> shipping_cost{};
    std::optional<MinorUnitValue> order_tax_amount{};
    std::optional<TaxCalculationOverrideValue> skip_external_tax_calculation{};
    std::optional<SurchargeCalculationOverrideValue> skip_surcharge_calculation{};
    std::optional<MinorUnitValue> surcharge_amount{};
    std::optional<MinorUnitValue> tax_on_surcharge{};
};

class ApiNetworkErrorDetails
{
public:
    void set_name(std::optional<CardNetworkValue> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_name() const noexcept
    {
        return name;
    }

    void set_advice_code(std::optional<std::string> value)
    {
        advice_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_advice_code() const noexcept
    {
        return advice_code;
    }

    void set_advice_message(std::optional<std::string> value)
    {
        advice_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_advice_message() const noexcept
    {
        return advice_message;
    }

    std::optional<CardNetworkValue> name{};
    std::optional<std::string> advice_code{};
    std::optional<std::string> advice_message{};
};

class ApiUnifiedErrorDetails
{
public:
    void set_category(std::optional<std::string> value)
    {
        category = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_category() const noexcept
    {
        return category;
    }

    void set_message(std::optional<std::string> value)
    {
        message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_message() const noexcept
    {
        return message;
    }

    void set_standardised_code(std::optional<StandardisedCodeValue> value)
    {
        standardised_code = std::move(value);
    }

    [[nodiscard]] const std::optional<StandardisedCodeValue>& get_standardised_code() const noexcept
    {
        return standardised_code;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_user_guidance_message(std::optional<std::string> value)
    {
        user_guidance_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_user_guidance_message() const noexcept
    {
        return user_guidance_message;
    }

    void set_recommended_action(std::optional<RecommendedActionValue> value)
    {
        recommended_action = std::move(value);
    }

    [[nodiscard]] const std::optional<RecommendedActionValue>&
    get_recommended_action() const noexcept
    {
        return recommended_action;
    }

    std::optional<std::string> category{};
    std::optional<std::string> message{};
    std::optional<StandardisedCodeValue> standardised_code{};
    std::optional<std::string> description{};
    std::optional<std::string> user_guidance_message{};
    std::optional<RecommendedActionValue> recommended_action{};
};

class AppliedOffer
{
public:
    void set_offer_engine_merchant_id(std::string value)
    {
        offer_engine_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_offer_engine_merchant_id() const noexcept
    {
        return offer_engine_merchant_id;
    }

    void set_offer_engine_txn_id(std::string value)
    {
        offer_engine_txn_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_offer_engine_txn_id() const noexcept
    {
        return offer_engine_txn_id;
    }

    void set_offer_id(std::string value)
    {
        offer_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_offer_id() const noexcept
    {
        return offer_id;
    }

    void set_offer_amount(MinorUnitValue value)
    {
        offer_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_offer_amount() const noexcept
    {
        return offer_amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    std::string offer_engine_merchant_id{};
    std::string offer_engine_txn_id{};
    std::string offer_id{};
    MinorUnitValue offer_amount{};
    CurrencyValue currency{};
};

class AuthenticationForStartResponse
{
public:
    void set_authentication(UrlDetails value)
    {
        authentication = std::move(value);
    }

    [[nodiscard]] const UrlDetails& get_authentication() const noexcept
    {
        return authentication;
    }

    UrlDetails authentication{};
};

class BrowserInformation
{
public:
    void set_color_depth(std::optional<std::uint8_t> value)
    {
        color_depth = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint8_t>& get_color_depth() const noexcept
    {
        return color_depth;
    }

    void set_java_enabled(std::optional<bool> value)
    {
        java_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_java_enabled() const noexcept
    {
        return java_enabled;
    }

    void set_java_script_enabled(std::optional<bool> value)
    {
        java_script_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_java_script_enabled() const noexcept
    {
        return java_script_enabled;
    }

    void set_language(std::optional<std::string> value)
    {
        language = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_language() const noexcept
    {
        return language;
    }

    void set_screen_height(std::optional<std::uint32_t> value)
    {
        screen_height = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_screen_height() const noexcept
    {
        return screen_height;
    }

    void set_screen_width(std::optional<std::uint32_t> value)
    {
        screen_width = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_screen_width() const noexcept
    {
        return screen_width;
    }

    void set_time_zone(std::optional<std::int32_t> value)
    {
        time_zone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int32_t>& get_time_zone() const noexcept
    {
        return time_zone;
    }

    void set_ip_address(std::optional<IpAddrValue> value)
    {
        ip_address = std::move(value);
    }

    [[nodiscard]] const std::optional<IpAddrValue>& get_ip_address() const noexcept
    {
        return ip_address;
    }

    void set_accept_header(std::optional<std::string> value)
    {
        accept_header = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_accept_header() const noexcept
    {
        return accept_header;
    }

    void set_user_agent(std::optional<std::string> value)
    {
        user_agent = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_user_agent() const noexcept
    {
        return user_agent;
    }

    void set_os_type(std::optional<std::string> value)
    {
        os_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_os_type() const noexcept
    {
        return os_type;
    }

    void set_os_version(std::optional<std::string> value)
    {
        os_version = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_os_version() const noexcept
    {
        return os_version;
    }

    void set_device_model(std::optional<std::string> value)
    {
        device_model = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_device_model() const noexcept
    {
        return device_model;
    }

    void set_accept_language(std::optional<std::string> value)
    {
        accept_language = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_accept_language() const noexcept
    {
        return accept_language;
    }

    void set_referer(std::optional<std::string> value)
    {
        referer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_referer() const noexcept
    {
        return referer;
    }

    std::optional<std::uint8_t> color_depth{};
    std::optional<bool> java_enabled{};
    std::optional<bool> java_script_enabled{};
    std::optional<std::string> language{};
    std::optional<std::uint32_t> screen_height{};
    std::optional<std::uint32_t> screen_width{};
    std::optional<std::int32_t> time_zone{};
    std::optional<IpAddrValue> ip_address{};
    std::optional<std::string> accept_header{};
    std::optional<std::string> user_agent{};
    std::optional<std::string> os_type{};
    std::optional<std::string> os_version{};
    std::optional<std::string> device_model{};
    std::optional<std::string> accept_language{};
    std::optional<std::string> referer{};
};

class CaptureResponse
{
public:
    void set_capture_id(std::string value)
    {
        capture_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_capture_id() const noexcept
    {
        return capture_id;
    }

    void set_status(CaptureStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const CaptureStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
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

    void set_connector(std::string value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector() const noexcept
    {
        return connector;
    }

    void set_authorized_attempt_id(std::string value)
    {
        authorized_attempt_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_authorized_attempt_id() const noexcept
    {
        return authorized_attempt_id;
    }

    void set_connector_capture_id(std::optional<std::string> value)
    {
        connector_capture_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_capture_id() const noexcept
    {
        return connector_capture_id;
    }

    void set_capture_sequence(std::int16_t value)
    {
        capture_sequence = std::move(value);
    }

    [[nodiscard]] const std::int16_t& get_capture_sequence() const noexcept
    {
        return capture_sequence;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_reason(std::optional<std::string> value)
    {
        error_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_reason() const noexcept
    {
        return error_reason;
    }

    void set_reference_id(std::optional<std::string> value)
    {
        reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_reference_id() const noexcept
    {
        return reference_id;
    }

    std::string capture_id{};
    CaptureStatusValue status{};
    MinorUnitValue amount{};
    std::optional<CurrencyValue> currency{};
    std::string connector{};
    std::string authorized_attempt_id{};
    std::optional<std::string> connector_capture_id{};
    std::int16_t capture_sequence{};
    std::optional<std::string> error_message{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_reason{};
    std::optional<std::string> reference_id{};
};

class CardResponse
{
public:
    void set_last4(std::optional<std::string> value)
    {
        last4 = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_last4() const noexcept
    {
        return last4;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_subtype(std::optional<std::string> value)
    {
        card_subtype = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_subtype() const noexcept
    {
        return card_subtype;
    }

    void set_card_segment_type(std::optional<CardSegmentTypeValue> value)
    {
        card_segment_type = std::move(value);
    }

    [[nodiscard]] const std::optional<CardSegmentTypeValue>& get_card_segment_type() const noexcept
    {
        return card_segment_type;
    }

    void set_funding_source(std::optional<FundingSourceValue> value)
    {
        funding_source = std::move(value);
    }

    [[nodiscard]] const std::optional<FundingSourceValue>& get_funding_source() const noexcept
    {
        return funding_source;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_card_isin(std::optional<std::string> value)
    {
        card_isin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_isin() const noexcept
    {
        return card_isin;
    }

    void set_card_extended_bin(std::optional<std::string> value)
    {
        card_extended_bin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_extended_bin() const noexcept
    {
        return card_extended_bin;
    }

    void set_card_exp_month(std::optional<SecretValue> value)
    {
        card_exp_month = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_exp_month() const noexcept
    {
        return card_exp_month;
    }

    void set_card_exp_year(std::optional<SecretValue> value)
    {
        card_exp_year = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_exp_year() const noexcept
    {
        return card_exp_year;
    }

    void set_card_holder_name(std::optional<SecretValue> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_payment_checks(std::optional<serde::Value> value)
    {
        payment_checks = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_payment_checks() const noexcept
    {
        return payment_checks;
    }

    void set_authentication_data(std::optional<serde::Value> value)
    {
        authentication_data = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_authentication_data() const noexcept
    {
        return authentication_data;
    }

    void set_auth_code(std::optional<std::string> value)
    {
        auth_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_auth_code() const noexcept
    {
        return auth_code;
    }

    std::optional<std::string> last4{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_subtype{};
    std::optional<CardSegmentTypeValue> card_segment_type{};
    std::optional<FundingSourceValue> funding_source{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_issuer{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> card_isin{};
    std::optional<std::string> card_extended_bin{};
    std::optional<SecretValue> card_exp_month{};
    std::optional<SecretValue> card_exp_year{};
    std::optional<SecretValue> card_holder_name{};
    std::optional<serde::Value> payment_checks{};
    std::optional<serde::Value> authentication_data{};
    std::optional<std::string> auth_code{};
};

class CartesBancairesParams
{
public:
    void set_cavv_algorithm(CavvAlgorithmValue value)
    {
        cavv_algorithm = std::move(value);
    }

    [[nodiscard]] const CavvAlgorithmValue& get_cavv_algorithm() const noexcept
    {
        return cavv_algorithm;
    }

    void set_cb_exemption(std::string value)
    {
        cb_exemption = std::move(value);
    }

    [[nodiscard]] const std::string& get_cb_exemption() const noexcept
    {
        return cb_exemption;
    }

    void set_cb_score(std::int32_t value)
    {
        cb_score = std::move(value);
    }

    [[nodiscard]] const std::int32_t& get_cb_score() const noexcept
    {
        return cb_score;
    }

    CavvAlgorithmValue cavv_algorithm{};
    std::string cb_exemption{};
    std::int32_t cb_score{};
};

class ClickToPaySessionResponse
{
public:
    void set_dpa_id(std::string value)
    {
        dpa_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_dpa_id() const noexcept
    {
        return dpa_id;
    }

    void set_dpa_name(std::string value)
    {
        dpa_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_dpa_name() const noexcept
    {
        return dpa_name;
    }

    void set_locale(std::string value)
    {
        locale = std::move(value);
    }

    [[nodiscard]] const std::string& get_locale() const noexcept
    {
        return locale;
    }

    void set_card_brands(std::vector<CardNetworkValue> value)
    {
        card_brands = std::move(value);
    }

    [[nodiscard]] const std::vector<CardNetworkValue>& get_card_brands() const noexcept
    {
        return card_brands;
    }

    void set_acquirer_bin(std::string value)
    {
        acquirer_bin = std::move(value);
    }

    [[nodiscard]] const std::string& get_acquirer_bin() const noexcept
    {
        return acquirer_bin;
    }

    void set_acquirer_merchant_id(std::string value)
    {
        acquirer_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_acquirer_merchant_id() const noexcept
    {
        return acquirer_merchant_id;
    }

    void set_merchant_category_code(std::optional<std::string> value)
    {
        merchant_category_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_category_code() const noexcept
    {
        return merchant_category_code;
    }

    void set_merchant_country_code(std::string value)
    {
        merchant_country_code = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_country_code() const noexcept
    {
        return merchant_country_code;
    }

    void set_transaction_amount(StringMajorUnitValue value)
    {
        transaction_amount = std::move(value);
    }

    [[nodiscard]] const StringMajorUnitValue& get_transaction_amount() const noexcept
    {
        return transaction_amount;
    }

    void set_transaction_currency_code(CurrencyValue value)
    {
        transaction_currency_code = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_transaction_currency_code() const noexcept
    {
        return transaction_currency_code;
    }

    void set_phone_number(std::optional<SecretValue> value)
    {
        phone_number = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_phone_number() const noexcept
    {
        return phone_number;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_provider(std::optional<CtpServiceProviderValue> value)
    {
        provider = std::move(value);
    }

    [[nodiscard]] const std::optional<CtpServiceProviderValue>& get_provider() const noexcept
    {
        return provider;
    }

    void set_dpa_client_id(std::optional<std::string> value)
    {
        dpa_client_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_dpa_client_id() const noexcept
    {
        return dpa_client_id;
    }

    std::string dpa_id{};
    std::string dpa_name{};
    std::string locale{};
    std::vector<CardNetworkValue> card_brands{};
    std::string acquirer_bin{};
    std::string acquirer_merchant_id{};
    std::optional<std::string> merchant_category_code{};
    std::string merchant_country_code{};
    StringMajorUnitValue transaction_amount{};
    CurrencyValue transaction_currency_code{};
    std::optional<SecretValue> phone_number{};
    std::optional<EmailValue> email{};
    std::optional<std::string> phone_country_code{};
    std::optional<CtpServiceProviderValue> provider{};
    std::optional<std::string> dpa_client_id{};
};

class CryptoResponse
{
public:
    void set_details(std::optional<CryptoData> value)
    {
        details = std::move(value);
    }

    [[nodiscard]] const std::optional<CryptoData>& get_details() const noexcept
    {
        return details;
    }

    std::optional<CryptoData> details{};
};

class CtpServiceDetails
{
public:
    void set_merchant_transaction_id(std::optional<std::string> value)
    {
        merchant_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_transaction_id() const noexcept
    {
        return merchant_transaction_id;
    }

    void set_correlation_id(std::optional<std::string> value)
    {
        correlation_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_correlation_id() const noexcept
    {
        return correlation_id;
    }

    void set_x_src_flow_id(std::optional<std::string> value)
    {
        x_src_flow_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_x_src_flow_id() const noexcept
    {
        return x_src_flow_id;
    }

    void set_provider(std::optional<CtpServiceProviderValue> value)
    {
        provider = std::move(value);
    }

    [[nodiscard]] const std::optional<CtpServiceProviderValue>& get_provider() const noexcept
    {
        return provider;
    }

    void set_encrypted_payload(std::optional<SecretValue> value)
    {
        encrypted_payload = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_encrypted_payload() const noexcept
    {
        return encrypted_payload;
    }

    std::optional<std::string> merchant_transaction_id{};
    std::optional<std::string> correlation_id{};
    std::optional<std::string> x_src_flow_id{};
    std::optional<CtpServiceProviderValue> provider{};
    std::optional<SecretValue> encrypted_payload{};
};

class CustomerDetails
{
public:
    void set_id(std::optional<CustomerIdValue> value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_id() const noexcept
    {
        return id;
    }

    void set_name(std::optional<SecretValue> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_name() const noexcept
    {
        return name;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_phone(std::optional<SecretValue> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_phone() const noexcept
    {
        return phone;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_tax_registration_id(std::optional<SecretValue> value)
    {
        tax_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_tax_registration_id() const noexcept
    {
        return tax_registration_id;
    }

    void set_document_details(std::optional<CustomerDocumentDetailsValue> value)
    {
        document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetailsValue>&
    get_document_details() const noexcept
    {
        return document_details;
    }

    void set_date_of_birth(std::optional<SecretValue> value)
    {
        date_of_birth = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_date_of_birth() const noexcept
    {
        return date_of_birth;
    }

    std::optional<SecretValue> name{};
    std::optional<EmailValue> email{};
    std::optional<SecretValue> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<SecretValue> tax_registration_id{};
    std::optional<CustomerDocumentDetailsValue> document_details{};
    std::optional<SecretValue> date_of_birth{};
    std::optional<CustomerIdValue> id{};
};

class CustomerDetailsResponse
{
public:
    void set_id(std::optional<CustomerIdValue> value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_id() const noexcept
    {
        return id;
    }

    void set_name(std::optional<SecretValue> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_name() const noexcept
    {
        return name;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_phone(std::optional<SecretValue> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_phone() const noexcept
    {
        return phone;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_customer_document_details(std::optional<CustomerDocumentDetailsValue> value)
    {
        customer_document_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDocumentDetailsValue>&
    get_customer_document_details() const noexcept
    {
        return customer_document_details;
    }

    std::optional<SecretValue> name{};
    std::optional<EmailValue> email{};
    std::optional<SecretValue> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<CustomerDocumentDetailsValue> customer_document_details{};
    std::optional<CustomerIdValue> id{};
};

class DDCData
{
public:
    void set_iframe_url(UrlValue value)
    {
        iframe_url = std::move(value);
    }

    [[nodiscard]] const UrlValue& get_iframe_url() const noexcept
    {
        return iframe_url;
    }

    void set_timeout_ms(std::optional<std::int32_t> value)
    {
        timeout_ms = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int32_t>& get_timeout_ms() const noexcept
    {
        return timeout_ms;
    }

    UrlValue iframe_url{};
    std::optional<std::int32_t> timeout_ms{};
};

class DisplayAmountOnSdk
{
public:
    void set_net_amount(StringMajorUnitValue value)
    {
        net_amount = std::move(value);
    }

    [[nodiscard]] const StringMajorUnitValue& get_net_amount() const noexcept
    {
        return net_amount;
    }

    void set_order_tax_amount(std::optional<StringMajorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<StringMajorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_shipping_cost(std::optional<StringMajorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<StringMajorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    StringMajorUnitValue net_amount{};
    std::optional<StringMajorUnitValue> order_tax_amount{};
    std::optional<StringMajorUnitValue> shipping_cost{};
};

class DocumentDetails
{
public:
    void set_document_type(DocumentKindValue value)
    {
        document_type = std::move(value);
    }

    [[nodiscard]] const DocumentKindValue& get_document_type() const noexcept
    {
        return document_type;
    }

    void set_document_number(SecretValue value)
    {
        document_number = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_document_number() const noexcept
    {
        return document_number;
    }

    DocumentKindValue document_type{};
    SecretValue document_number{};
};

class DokuBillingDetails
{
public:
    void set_first_name(std::optional<SecretValue> value)
    {
        first_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_first_name() const noexcept
    {
        return first_name;
    }

    void set_last_name(std::optional<SecretValue> value)
    {
        last_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_last_name() const noexcept
    {
        return last_name;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    std::optional<SecretValue> first_name{};
    std::optional<SecretValue> last_name{};
    std::optional<EmailValue> email{};
};

class EligibilityAmountDetails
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

    void set_net_amount(MinorUnitValue value)
    {
        net_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_net_amount() const noexcept
    {
        return net_amount;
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
    MinorUnitValue net_amount{};
    CurrencyValue currency{};
};

class EligibilityCard
{
public:
    void set_card_number(CardNumberValue value)
    {
        card_number = std::move(value);
    }

    [[nodiscard]] const CardNumberValue& get_card_number() const noexcept
    {
        return card_number;
    }

    void set_card_exp_month(std::optional<SecretValue> value)
    {
        card_exp_month = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_exp_month() const noexcept
    {
        return card_exp_month;
    }

    void set_card_exp_year(std::optional<SecretValue> value)
    {
        card_exp_year = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_exp_year() const noexcept
    {
        return card_exp_year;
    }

    void set_card_cvc(std::optional<SecretValue> value)
    {
        card_cvc = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_cvc() const noexcept
    {
        return card_cvc;
    }

    void set_card_holder_name(std::optional<SecretValue> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_card_issuing_country_code(std::optional<std::string> value)
    {
        card_issuing_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country_code() const noexcept
    {
        return card_issuing_country_code;
    }

    void set_bank_code(std::optional<std::string> value)
    {
        bank_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bank_code() const noexcept
    {
        return bank_code;
    }

    void set_nick_name(std::optional<SecretValue> value)
    {
        nick_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_nick_name() const noexcept
    {
        return nick_name;
    }

    CardNumberValue card_number{};
    std::optional<SecretValue> card_exp_month{};
    std::optional<SecretValue> card_exp_year{};
    std::optional<SecretValue> card_cvc{};
    std::optional<SecretValue> card_holder_name{};
    std::optional<std::string> card_issuer{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> card_issuing_country_code{};
    std::optional<std::string> bank_code{};
    std::optional<SecretValue> nick_name{};
};

class EligibilityCardBin
{
public:
    void set_card_bin(CardBinValue value)
    {
        card_bin = std::move(value);
    }

    [[nodiscard]] const CardBinValue& get_card_bin() const noexcept
    {
        return card_bin;
    }

    CardBinValue card_bin{};
};

class EligibleOffer
{
public:
    void set_offer_quote_id(std::string value)
    {
        offer_quote_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_offer_quote_id() const noexcept
    {
        return offer_quote_id;
    }

    void set_offer_amount(MinorUnitValue value)
    {
        offer_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_offer_amount() const noexcept
    {
        return offer_amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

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

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    std::string offer_quote_id{};
    MinorUnitValue offer_amount{};
    CurrencyValue currency{};
    std::string code{};
    std::optional<std::string> title{};
    std::optional<std::string> description{};
};

class EncryptableAddressDetails
{
public:
    void set_line1(OptionalEncryptableSecretStringValue value)
    {
        line1 = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue& get_line1() const noexcept
    {
        return line1;
    }

    void set_line2(OptionalEncryptableSecretStringValue value)
    {
        line2 = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue& get_line2() const noexcept
    {
        return line2;
    }

    void set_line3(OptionalEncryptableSecretStringValue value)
    {
        line3 = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue& get_line3() const noexcept
    {
        return line3;
    }

    void set_state(OptionalEncryptableSecretStringValue value)
    {
        state = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue& get_state() const noexcept
    {
        return state;
    }

    void set_zip(OptionalEncryptableSecretStringValue value)
    {
        zip = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue& get_zip() const noexcept
    {
        return zip;
    }

    void set_first_name(OptionalEncryptableSecretStringValue value)
    {
        first_name = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue& get_first_name() const noexcept
    {
        return first_name;
    }

    void set_last_name(OptionalEncryptableSecretStringValue value)
    {
        last_name = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue& get_last_name() const noexcept
    {
        return last_name;
    }

    void set_phone_number(OptionalEncryptableSecretStringValue value)
    {
        phone_number = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableSecretStringValue& get_phone_number() const noexcept
    {
        return phone_number;
    }

    void set_email(OptionalEncryptableEmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableEmailValue& get_email() const noexcept
    {
        return email;
    }

    OptionalEncryptableSecretStringValue line1{};
    OptionalEncryptableSecretStringValue line2{};
    OptionalEncryptableSecretStringValue line3{};
    OptionalEncryptableSecretStringValue state{};
    OptionalEncryptableSecretStringValue zip{};
    OptionalEncryptableSecretStringValue first_name{};
    OptionalEncryptableSecretStringValue last_name{};
    OptionalEncryptableSecretStringValue phone_number{};
    OptionalEncryptableEmailValue email{};
};

class ExtendedCardInfo
{
public:
    void set_card_number(CardNumberValue value)
    {
        card_number = std::move(value);
    }

    [[nodiscard]] const CardNumberValue& get_card_number() const noexcept
    {
        return card_number;
    }

    void set_card_exp_month(SecretValue value)
    {
        card_exp_month = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_card_exp_month() const noexcept
    {
        return card_exp_month;
    }

    void set_card_exp_year(SecretValue value)
    {
        card_exp_year = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_card_exp_year() const noexcept
    {
        return card_exp_year;
    }

    void set_card_holder_name(std::optional<SecretValue> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_card_cvc(SecretValue value)
    {
        card_cvc = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_card_cvc() const noexcept
    {
        return card_cvc;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_bank_code(std::optional<std::string> value)
    {
        bank_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bank_code() const noexcept
    {
        return bank_code;
    }

    CardNumberValue card_number{};
    SecretValue card_exp_month{};
    SecretValue card_exp_year{};
    std::optional<SecretValue> card_holder_name{};
    SecretValue card_cvc{};
    std::optional<std::string> card_issuer{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> bank_code{};
};

class ExternalAuthenticationDetailsResponse
{
public:
    void set_authentication_flow(std::optional<DecoupledAuthenticationTypeValue> value)
    {
        authentication_flow = std::move(value);
    }

    [[nodiscard]] const std::optional<DecoupledAuthenticationTypeValue>&
    get_authentication_flow() const noexcept
    {
        return authentication_flow;
    }

    void set_electronic_commerce_indicator(std::optional<std::string> value)
    {
        electronic_commerce_indicator = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_electronic_commerce_indicator() const noexcept
    {
        return electronic_commerce_indicator;
    }

    void set_status(AuthenticationStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const AuthenticationStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_ds_transaction_id(std::optional<std::string> value)
    {
        ds_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_ds_transaction_id() const noexcept
    {
        return ds_transaction_id;
    }

    void set_version(std::optional<std::string> value)
    {
        version = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_version() const noexcept
    {
        return version;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_challenge_cancel_code(std::optional<std::string> value)
    {
        challenge_cancel_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_challenge_cancel_code() const noexcept
    {
        return challenge_cancel_code;
    }

    void set_trans_status_reason(std::optional<std::string> value)
    {
        trans_status_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_trans_status_reason() const noexcept
    {
        return trans_status_reason;
    }

    std::optional<DecoupledAuthenticationTypeValue> authentication_flow{};
    std::optional<std::string> electronic_commerce_indicator{};
    AuthenticationStatusValue status{};
    std::optional<std::string> ds_transaction_id{};
    std::optional<std::string> version{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<std::string> challenge_cancel_code{};
    std::optional<std::string> trans_status_reason{};
};

class FlexibleAmountDetails
{
public:
    void set_min_value(std::optional<StringMajorUnitValue> value)
    {
        min_value = std::move(value);
    }

    [[nodiscard]] const std::optional<StringMajorUnitValue>& get_min_value() const noexcept
    {
        return min_value;
    }

    void set_max_value(std::optional<StringMajorUnitValue> value)
    {
        max_value = std::move(value);
    }

    [[nodiscard]] const std::optional<StringMajorUnitValue>& get_max_value() const noexcept
    {
        return max_value;
    }

    void set_value_type(std::optional<CalculationType> value)
    {
        value_type = std::move(value);
    }

    [[nodiscard]] const std::optional<CalculationType>& get_value_type() const noexcept
    {
        return value_type;
    }

    std::optional<StringMajorUnitValue> min_value{};
    std::optional<StringMajorUnitValue> max_value{};
    std::optional<CalculationType> value_type{};
};

class HyperswitchVaultSessionDetails
{
public:
    void set_sdk_authorization(SecretValue value)
    {
        sdk_authorization = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_sdk_authorization() const noexcept
    {
        return sdk_authorization;
    }

    SecretValue sdk_authorization{};
};

class ImmediateExpirationTime
{
public:
    void set_time(std::uint32_t value)
    {
        time = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_time() const noexcept
    {
        return time;
    }

    void set_pix_key(std::optional<PixKeyValue> value)
    {
        pix_key = std::move(value);
    }

    [[nodiscard]] const std::optional<PixKeyValue>& get_pix_key() const noexcept
    {
        return pix_key;
    }

    std::uint32_t time{};
    std::optional<PixKeyValue> pix_key{};
};

class IncrementalAuthorizationResponse
{
public:
    void set_authorization_id(std::string value)
    {
        authorization_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_authorization_id() const noexcept
    {
        return authorization_id;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_status(AuthorizationStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const AuthorizationStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_previously_authorized_amount(MinorUnitValue value)
    {
        previously_authorized_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_previously_authorized_amount() const noexcept
    {
        return previously_authorized_amount;
    }

    std::string authorization_id{};
    MinorUnitValue amount{};
    AuthorizationStatusValue status{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    MinorUnitValue previously_authorized_amount{};
};

class IndomaretVoucherData
{
public:
    void set_first_name(std::optional<SecretValue> value)
    {
        first_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_first_name() const noexcept
    {
        return first_name;
    }

    void set_last_name(std::optional<SecretValue> value)
    {
        last_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_last_name() const noexcept
    {
        return last_name;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    std::optional<SecretValue> first_name{};
    std::optional<SecretValue> last_name{};
    std::optional<EmailValue> email{};
};

class InstallmentDetails
{
public:
    void set_max_partial_payments(std::optional<std::uint32_t> value)
    {
        max_partial_payments = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_max_partial_payments() const noexcept
    {
        return max_partial_payments;
    }

    void set_value_type(std::optional<CalculationType> value)
    {
        value_type = std::move(value);
    }

    [[nodiscard]] const std::optional<CalculationType>& get_value_type() const noexcept
    {
        return value_type;
    }

    std::optional<std::uint32_t> max_partial_payments{};
    std::optional<CalculationType> value_type{};
};

class InstallmentRequest
{
public:
    void set_number_of_installments(NonZeroU8Value value)
    {
        number_of_installments = std::move(value);
    }

    [[nodiscard]] const NonZeroU8Value& get_number_of_installments() const noexcept
    {
        return number_of_installments;
    }

    void set_billing_frequency(BillingFrequencyValue value)
    {
        billing_frequency = std::move(value);
    }

    [[nodiscard]] const BillingFrequencyValue& get_billing_frequency() const noexcept
    {
        return billing_frequency;
    }

    NonZeroU8Value number_of_installments{};
    BillingFrequencyValue billing_frequency{};
};

class JCSVoucherData
{
public:
    void set_first_name(std::optional<SecretValue> value)
    {
        first_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_first_name() const noexcept
    {
        return first_name;
    }

    void set_last_name(std::optional<SecretValue> value)
    {
        last_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_last_name() const noexcept
    {
        return last_name;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_phone_number(std::optional<std::string> value)
    {
        phone_number = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_number() const noexcept
    {
        return phone_number;
    }

    std::optional<SecretValue> first_name{};
    std::optional<SecretValue> last_name{};
    std::optional<EmailValue> email{};
    std::optional<std::string> phone_number{};
};

class ListMethodsForPaymentsRequest
{
public:
    void set_client_secret(std::optional<std::string> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_accepted_countries(std::optional<std::vector<CountryAlpha2Value>> value)
    {
        accepted_countries = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CountryAlpha2Value>>&
    get_accepted_countries() const noexcept
    {
        return accepted_countries;
    }

    void set_amount(std::optional<MinorUnitValue> value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount() const noexcept
    {
        return amount;
    }

    void set_accepted_currencies(std::optional<std::vector<CurrencyValue>> value)
    {
        accepted_currencies = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CurrencyValue>>&
    get_accepted_currencies() const noexcept
    {
        return accepted_currencies;
    }

    void set_recurring_enabled(std::optional<bool> value)
    {
        recurring_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_recurring_enabled() const noexcept
    {
        return recurring_enabled;
    }

    void set_card_networks(std::optional<std::vector<CardNetworkValue>> value)
    {
        card_networks = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardNetworkValue>>&
    get_card_networks() const noexcept
    {
        return card_networks;
    }

    void set_limit(std::optional<std::int64_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_limit() const noexcept
    {
        return limit;
    }

    std::optional<std::string> client_secret{};
    std::optional<std::vector<CountryAlpha2Value>> accepted_countries{};
    std::optional<MinorUnitValue> amount{};
    std::optional<std::vector<CurrencyValue>> accepted_currencies{};
    std::optional<bool> recurring_enabled{};
    std::optional<std::vector<CardNetworkValue>> card_networks{};
    std::optional<std::int64_t> limit{};
};

class MandateAmountData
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

    void set_start_date(std::optional<PrimitiveDateTimeValue> value)
    {
        start_date = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_start_date() const noexcept
    {
        return start_date;
    }

    void set_end_date(std::optional<PrimitiveDateTimeValue> value)
    {
        end_date = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_end_date() const noexcept
    {
        return end_date;
    }

    void set_metadata(std::optional<SecretSerdeValueValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::optional<PrimitiveDateTimeValue> start_date{};
    std::optional<PrimitiveDateTimeValue> end_date{};
    std::optional<SecretSerdeValueValue> metadata{};
};

class MandateData
{
public:
    void set_update_mandate_id(std::optional<std::string> value)
    {
        update_mandate_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_update_mandate_id() const noexcept
    {
        return update_mandate_id;
    }

    void set_customer_acceptance(std::optional<CustomerAcceptanceValue> value)
    {
        customer_acceptance = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAcceptanceValue>&
    get_customer_acceptance() const noexcept
    {
        return customer_acceptance;
    }

    void set_mandate_type(std::optional<MandateType> value)
    {
        mandate_type = std::move(value);
    }

    [[nodiscard]] const std::optional<MandateType>& get_mandate_type() const noexcept
    {
        return mandate_type;
    }

    std::optional<std::string> update_mandate_id{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};
    std::optional<MandateType> mandate_type{};
};

class MifinityData
{
public:
    void set_date_of_birth(SecretValue value)
    {
        date_of_birth = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_date_of_birth() const noexcept
    {
        return date_of_birth;
    }

    void set_language_preference(std::optional<std::string> value)
    {
        language_preference = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_language_preference() const noexcept
    {
        return language_preference;
    }

    SecretValue date_of_birth{};
    std::optional<std::string> language_preference{};
};

class MobilePaymentNextStepData
{
public:
    void set_consent_data_required(MobilePaymentConsent value)
    {
        consent_data_required = std::move(value);
    }

    [[nodiscard]] const MobilePaymentConsent& get_consent_data_required() const noexcept
    {
        return consent_data_required;
    }

    MobilePaymentConsent consent_data_required{};
};

class MobilePaymentResponse
{
public:
    void set_details(std::optional<MobilePaymentData> value)
    {
        details = std::move(value);
    }

    [[nodiscard]] const std::optional<MobilePaymentData>& get_details() const noexcept
    {
        return details;
    }

    std::optional<MobilePaymentData> details{};
};

class MultibancoBillingDetails
{
public:
    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    std::optional<EmailValue> email{};
};

class MultibancoTransferInstructions
{
public:
    void set_reference(SecretValue value)
    {
        reference = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_reference() const noexcept
    {
        return reference;
    }

    void set_entity(std::string value)
    {
        entity = std::move(value);
    }

    [[nodiscard]] const std::string& get_entity() const noexcept
    {
        return entity;
    }

    SecretValue reference{};
    std::string entity{};
};

class NetworkTokenData
{
public:
    void set_network_token(NetworkTokenValue value)
    {
        network_token = std::move(value);
    }

    [[nodiscard]] const NetworkTokenValue& get_network_token() const noexcept
    {
        return network_token;
    }

    void set_token_exp_month(SecretValue value)
    {
        token_exp_month = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_token_exp_month() const noexcept
    {
        return token_exp_month;
    }

    void set_token_exp_year(SecretValue value)
    {
        token_exp_year = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_token_exp_year() const noexcept
    {
        return token_exp_year;
    }

    void set_token_cryptogram(SecretValue value)
    {
        token_cryptogram = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_token_cryptogram() const noexcept
    {
        return token_cryptogram;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_bank_code(std::optional<std::string> value)
    {
        bank_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bank_code() const noexcept
    {
        return bank_code;
    }

    void set_card_holder_name(std::optional<SecretValue> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_nick_name(std::optional<SecretValue> value)
    {
        nick_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_nick_name() const noexcept
    {
        return nick_name;
    }

    void set_eci(std::optional<std::string> value)
    {
        eci = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_eci() const noexcept
    {
        return eci;
    }

    void set_par(std::optional<SecretValue> value)
    {
        par = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_par() const noexcept
    {
        return par;
    }

    NetworkTokenValue network_token{};
    SecretValue token_exp_month{};
    SecretValue token_exp_year{};
    SecretValue token_cryptogram{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> bank_code{};
    std::optional<SecretValue> card_holder_name{};
    std::optional<std::string> card_issuer{};
    std::optional<SecretValue> nick_name{};
    std::optional<std::string> eci{};
    std::optional<SecretValue> par{};
};

class NetworkTokenResponse
{
public:
    void set_last4(std::optional<std::string> value)
    {
        last4 = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_last4() const noexcept
    {
        return last4;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_token_isin(std::optional<std::string> value)
    {
        token_isin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_token_isin() const noexcept
    {
        return token_isin;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_token_exp_month(std::optional<SecretValue> value)
    {
        token_exp_month = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_token_exp_month() const noexcept
    {
        return token_exp_month;
    }

    void set_token_exp_year(std::optional<SecretValue> value)
    {
        token_exp_year = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_token_exp_year() const noexcept
    {
        return token_exp_year;
    }

    void set_card_holder_name(std::optional<SecretValue> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_par(std::optional<SecretValue> value)
    {
        par = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_par() const noexcept
    {
        return par;
    }

    std::optional<std::string> last4{};
    std::optional<std::string> card_type{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> token_isin{};
    std::optional<std::string> card_issuer{};
    std::optional<std::string> card_issuing_country{};
    std::optional<SecretValue> token_exp_month{};
    std::optional<SecretValue> token_exp_year{};
    std::optional<SecretValue> card_holder_name{};
    std::optional<SecretValue> par{};
};

class OpenBankingResponse
{
public:
    void set_details(std::optional<OpenBankingData> value)
    {
        details = std::move(value);
    }

    [[nodiscard]] const std::optional<OpenBankingData>& get_details() const noexcept
    {
        return details;
    }

    std::optional<OpenBankingData> details{};
};

class OrderDetailsWithAmount
{
public:
    void set_product_name(std::string value)
    {
        product_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_product_name() const noexcept
    {
        return product_name;
    }

    void set_quantity(std::uint16_t value)
    {
        quantity = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_quantity() const noexcept
    {
        return quantity;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_tax_rate(std::optional<double> value)
    {
        tax_rate = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_tax_rate() const noexcept
    {
        return tax_rate;
    }

    void set_total_tax_amount(std::optional<MinorUnitValue> value)
    {
        total_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_total_tax_amount() const noexcept
    {
        return total_tax_amount;
    }

    void set_requires_shipping(std::optional<bool> value)
    {
        requires_shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_requires_shipping() const noexcept
    {
        return requires_shipping;
    }

    void set_product_img_link(std::optional<std::string> value)
    {
        product_img_link = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_product_img_link() const noexcept
    {
        return product_img_link;
    }

    void set_product_id(std::optional<std::string> value)
    {
        product_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_product_id() const noexcept
    {
        return product_id;
    }

    void set_category(std::optional<std::string> value)
    {
        category = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_category() const noexcept
    {
        return category;
    }

    void set_sub_category(std::optional<std::string> value)
    {
        sub_category = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_sub_category() const noexcept
    {
        return sub_category;
    }

    void set_brand(std::optional<std::string> value)
    {
        brand = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_brand() const noexcept
    {
        return brand;
    }

    void set_product_type(std::optional<ProductTypeValue> value)
    {
        product_type = std::move(value);
    }

    [[nodiscard]] const std::optional<ProductTypeValue>& get_product_type() const noexcept
    {
        return product_type;
    }

    void set_product_tax_code(std::optional<std::string> value)
    {
        product_tax_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_product_tax_code() const noexcept
    {
        return product_tax_code;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_sku(std::optional<std::string> value)
    {
        sku = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_sku() const noexcept
    {
        return sku;
    }

    void set_upc(std::optional<std::string> value)
    {
        upc = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_upc() const noexcept
    {
        return upc;
    }

    void set_commodity_code(std::optional<std::string> value)
    {
        commodity_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_commodity_code() const noexcept
    {
        return commodity_code;
    }

    void set_unit_of_measure(std::optional<std::string> value)
    {
        unit_of_measure = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unit_of_measure() const noexcept
    {
        return unit_of_measure;
    }

    void set_total_amount(std::optional<MinorUnitValue> value)
    {
        total_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_total_amount() const noexcept
    {
        return total_amount;
    }

    void set_discount_name(std::optional<std::string> value)
    {
        discount_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_discount_name() const noexcept
    {
        return discount_name;
    }

    void set_unit_discount_amount(std::optional<MinorUnitValue> value)
    {
        unit_discount_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_unit_discount_amount() const noexcept
    {
        return unit_discount_amount;
    }

    void set_discount_percentage(std::optional<DiscountPercentageValue> value)
    {
        discount_percentage = std::move(value);
    }

    [[nodiscard]] const std::optional<DiscountPercentageValue>&
    get_discount_percentage() const noexcept
    {
        return discount_percentage;
    }

    void set_discount_type(std::optional<std::string> value)
    {
        discount_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_discount_type() const noexcept
    {
        return discount_type;
    }

    std::string product_name{};
    std::uint16_t quantity{};
    MinorUnitValue amount{};
    std::optional<double> tax_rate{};
    std::optional<MinorUnitValue> total_tax_amount{};
    std::optional<bool> requires_shipping{};
    std::optional<std::string> product_img_link{};
    std::optional<std::string> product_id{};
    std::optional<std::string> category{};
    std::optional<std::string> sub_category{};
    std::optional<std::string> brand{};
    std::optional<ProductTypeValue> product_type{};
    std::optional<std::string> product_tax_code{};
    std::optional<std::string> description{};
    std::optional<std::string> sku{};
    std::optional<std::string> upc{};
    std::optional<std::string> commodity_code{};
    std::optional<std::string> unit_of_measure{};
    std::optional<MinorUnitValue> total_amount{};
    std::optional<std::string> discount_name{};
    std::optional<MinorUnitValue> unit_discount_amount{};
    std::optional<DiscountPercentageValue> discount_percentage{};
    std::optional<std::string> discount_type{};
};

class OrderDetailsWithStringAmount
{
public:
    void set_product_name(std::string value)
    {
        product_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_product_name() const noexcept
    {
        return product_name;
    }

    void set_quantity(std::uint16_t value)
    {
        quantity = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_quantity() const noexcept
    {
        return quantity;
    }

    void set_amount(StringMajorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const StringMajorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_product_img_link(std::optional<std::string> value)
    {
        product_img_link = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_product_img_link() const noexcept
    {
        return product_img_link;
    }

    std::string product_name{};
    std::uint16_t quantity{};
    StringMajorUnitValue amount{};
    std::optional<std::string> product_img_link{};
};

class PMBalanceCheckSuccessResponse
{
public:
    void set_balance(MinorUnitValue value)
    {
        balance = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_balance() const noexcept
    {
        return balance;
    }

    void set_applicable_amount(MinorUnitValue value)
    {
        applicable_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_applicable_amount() const noexcept
    {
        return applicable_amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    MinorUnitValue balance{};
    MinorUnitValue applicable_amount{};
    CurrencyValue currency{};
};

class PaylaterResponse
{
public:
    void set_klarna_sdk(std::optional<KlarnaSdkPaymentMethodResponse> value)
    {
        klarna_sdk = std::move(value);
    }

    [[nodiscard]] const std::optional<KlarnaSdkPaymentMethodResponse>&
    get_klarna_sdk() const noexcept
    {
        return klarna_sdk;
    }

    std::optional<KlarnaSdkPaymentMethodResponse> klarna_sdk{};
};

class PaymentAmountDetailsResponse
{
public:
    void set_order_amount(MinorUnitValue value)
    {
        order_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_order_amount() const noexcept
    {
        return order_amount;
    }

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_external_tax_calculation(TaxCalculationOverrideValue value)
    {
        external_tax_calculation = std::move(value);
    }

    [[nodiscard]] const TaxCalculationOverrideValue& get_external_tax_calculation() const noexcept
    {
        return external_tax_calculation;
    }

    void set_surcharge_calculation(SurchargeCalculationOverrideValue value)
    {
        surcharge_calculation = std::move(value);
    }

    [[nodiscard]] const SurchargeCalculationOverrideValue&
    get_surcharge_calculation() const noexcept
    {
        return surcharge_calculation;
    }

    void set_surcharge_amount(std::optional<MinorUnitValue> value)
    {
        surcharge_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_surcharge_amount() const noexcept
    {
        return surcharge_amount;
    }

    void set_tax_on_surcharge(std::optional<MinorUnitValue> value)
    {
        tax_on_surcharge = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_tax_on_surcharge() const noexcept
    {
        return tax_on_surcharge;
    }

    void set_net_amount(MinorUnitValue value)
    {
        net_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_net_amount() const noexcept
    {
        return net_amount;
    }

    void set_amount_to_capture(std::optional<MinorUnitValue> value)
    {
        amount_to_capture = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_to_capture() const noexcept
    {
        return amount_to_capture;
    }

    void set_amount_capturable(MinorUnitValue value)
    {
        amount_capturable = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount_capturable() const noexcept
    {
        return amount_capturable;
    }

    void set_amount_captured(std::optional<MinorUnitValue> value)
    {
        amount_captured = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_captured() const noexcept
    {
        return amount_captured;
    }

    MinorUnitValue order_amount{};
    CurrencyValue currency{};
    std::optional<MinorUnitValue> shipping_cost{};
    std::optional<MinorUnitValue> order_tax_amount{};
    TaxCalculationOverrideValue external_tax_calculation{};
    SurchargeCalculationOverrideValue surcharge_calculation{};
    std::optional<MinorUnitValue> surcharge_amount{};
    std::optional<MinorUnitValue> tax_on_surcharge{};
    MinorUnitValue net_amount{};
    std::optional<MinorUnitValue> amount_to_capture{};
    MinorUnitValue amount_capturable{};
    std::optional<MinorUnitValue> amount_captured{};
};

class PaymentAttemptAmountDetails
{
public:
    void set_net_amount(MinorUnitValue value)
    {
        net_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_net_amount() const noexcept
    {
        return net_amount;
    }

    void set_amount_to_capture(std::optional<MinorUnitValue> value)
    {
        amount_to_capture = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_to_capture() const noexcept
    {
        return amount_to_capture;
    }

    void set_surcharge_amount(std::optional<MinorUnitValue> value)
    {
        surcharge_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_surcharge_amount() const noexcept
    {
        return surcharge_amount;
    }

    void set_tax_on_surcharge(std::optional<MinorUnitValue> value)
    {
        tax_on_surcharge = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_tax_on_surcharge() const noexcept
    {
        return tax_on_surcharge;
    }

    void set_amount_capturable(MinorUnitValue value)
    {
        amount_capturable = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount_capturable() const noexcept
    {
        return amount_capturable;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_amount_captured(std::optional<MinorUnitValue> value)
    {
        amount_captured = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_captured() const noexcept
    {
        return amount_captured;
    }

    MinorUnitValue net_amount{};
    std::optional<MinorUnitValue> amount_to_capture{};
    std::optional<MinorUnitValue> surcharge_amount{};
    std::optional<MinorUnitValue> tax_on_surcharge{};
    MinorUnitValue amount_capturable{};
    std::optional<MinorUnitValue> shipping_cost{};
    std::optional<MinorUnitValue> order_tax_amount{};
    std::optional<MinorUnitValue> amount_captured{};
};

class PaymentAttemptListRequest
{
public:
    void set_payment_intent_id(GlobalPaymentIdValue value)
    {
        payment_intent_id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_payment_intent_id() const noexcept
    {
        return payment_intent_id;
    }

    GlobalPaymentIdValue payment_intent_id{};
};

class PaymentCreatePaymentLinkConfig
{
public:
    void set_theme_config(PaymentLinkConfigRequestValue value)
    {
        theme_config = std::move(value);
    }

    [[nodiscard]] const PaymentLinkConfigRequestValue& get_theme_config() const noexcept
    {
        return theme_config;
    }

    PaymentLinkConfigRequestValue theme_config{};
};

class PaymentLinkInitiateRequest
{
public:
    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    MerchantIdValue merchant_id{};
    PaymentIdValue payment_id{};
};

class PaymentLinkListConstraints
{
public:
    void set_limit(PageSizeValue value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const PageSizeValue& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(PageOffsetValue value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const PageOffsetValue& get_offset() const noexcept
    {
        return offset;
    }

    void set_time_range(std::optional<TimeRangeValue> value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeRangeValue>& get_time_range() const noexcept
    {
        return time_range;
    }

    PageOffsetValue offset{};
    PageSizeValue limit{};
    std::optional<TimeRangeValue> time_range{};
};

enum class PaymentLinkStatusWrap
{
    PaymentLinkStatus,
    IntentStatus,
};

class PaymentListFilters
{
public:
    void set_connector(std::vector<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_currency(std::vector<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::vector<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_status(std::vector<IntentStatusValue> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::vector<IntentStatusValue>& get_status() const noexcept
    {
        return status;
    }

    void set_payment_method(std::vector<PaymentMethodValue> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentMethodValue>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::vector<PaymentMethodTypeValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentMethodTypeValue>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_authentication_type(std::vector<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::vector<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    std::vector<std::string> connector{};
    std::vector<CurrencyValue> currency{};
    std::vector<IntentStatusValue> status{};
    std::vector<PaymentMethodValue> payment_method{};
    std::vector<PaymentMethodTypeValue> payment_method_type{};
    std::vector<AuthenticationTypeValue> authentication_type{};
};

class PaymentListFiltersV2
{
public:
    void set_connector(
        std::unordered_map<std::string, std::vector<MerchantConnectorInfoValue>> value
    )
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::vector<MerchantConnectorInfoValue>>&
    get_connector() const noexcept
    {
        return connector;
    }

    void set_currency(std::vector<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::vector<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_status(std::vector<IntentStatusValue> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::vector<IntentStatusValue>& get_status() const noexcept
    {
        return status;
    }

    void set_payment_method(
        std::unordered_map<std::string, std::vector<PaymentMethodTypeValue>> value
    )
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::vector<PaymentMethodTypeValue>>&
    get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_authentication_type(std::vector<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::vector<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_card_network(std::vector<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::vector<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_discovery(std::vector<CardDiscoveryValue> value)
    {
        card_discovery = std::move(value);
    }

    [[nodiscard]] const std::vector<CardDiscoveryValue>& get_card_discovery() const noexcept
    {
        return card_discovery;
    }

    std::unordered_map<std::string, std::vector<MerchantConnectorInfoValue>> connector{};
    std::vector<CurrencyValue> currency{};
    std::vector<IntentStatusValue> status{};
    std::unordered_map<std::string, std::vector<PaymentMethodTypeValue>> payment_method{};
    std::vector<AuthenticationTypeValue> authentication_type{};
    std::vector<CardNetworkValue> card_network{};
    std::vector<CardDiscoveryValue> card_discovery{};
};

class PaymentMethodTokenizationDetails
{
public:
    void set_payment_method_id(std::string value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    void set_payment_method_status(PaymentMethodStatusValue value)
    {
        payment_method_status = std::move(value);
    }

    [[nodiscard]] const PaymentMethodStatusValue& get_payment_method_status() const noexcept
    {
        return payment_method_status;
    }

    void set_psp_tokenization(bool value)
    {
        psp_tokenization = std::move(value);
    }

    [[nodiscard]] const bool& get_psp_tokenization() const noexcept
    {
        return psp_tokenization;
    }

    void set_network_tokenization(bool value)
    {
        network_tokenization = std::move(value);
    }

    [[nodiscard]] const bool& get_network_tokenization() const noexcept
    {
        return network_tokenization;
    }

    void set_network_transaction_id(std::optional<std::string> value)
    {
        network_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_transaction_id() const noexcept
    {
        return network_transaction_id;
    }

    void set_network_transaction_link_id(std::optional<std::string> value)
    {
        network_transaction_link_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_transaction_link_id() const noexcept
    {
        return network_transaction_link_id;
    }

    void set_is_eligible_for_mit_payment(bool value)
    {
        is_eligible_for_mit_payment = std::move(value);
    }

    [[nodiscard]] const bool& get_is_eligible_for_mit_payment() const noexcept
    {
        return is_eligible_for_mit_payment;
    }

    std::string payment_method_id{};
    PaymentMethodStatusValue payment_method_status{};
    bool psp_tokenization{};
    bool network_tokenization{};
    std::optional<std::string> network_transaction_id{};
    std::optional<std::string> network_transaction_link_id{};
    bool is_eligible_for_mit_payment{};
};

class PaymentProcessingDetails
{
public:
    void set_payment_processing_certificate(SecretValue value)
    {
        payment_processing_certificate = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_payment_processing_certificate() const noexcept
    {
        return payment_processing_certificate;
    }

    void set_payment_processing_certificate_key(SecretValue value)
    {
        payment_processing_certificate_key = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_payment_processing_certificate_key() const noexcept
    {
        return payment_processing_certificate_key;
    }

    SecretValue payment_processing_certificate{};
    SecretValue payment_processing_certificate_key{};
};

class PaymentRetrieveBody
{
public:
    void set_merchant_id(std::optional<MerchantIdValue> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_force_sync(std::optional<bool> value)
    {
        force_sync = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_force_sync() const noexcept
    {
        return force_sync;
    }

    void set_client_secret(std::optional<std::string> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_expand_captures(std::optional<bool> value)
    {
        expand_captures = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_expand_captures() const noexcept
    {
        return expand_captures;
    }

    void set_expand_attempts(std::optional<bool> value)
    {
        expand_attempts = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_expand_attempts() const noexcept
    {
        return expand_attempts;
    }

    void set_all_keys_required(std::optional<bool> value)
    {
        all_keys_required = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_all_keys_required() const noexcept
    {
        return all_keys_required;
    }

    std::optional<MerchantIdValue> merchant_id{};
    std::optional<bool> force_sync{};
    std::optional<std::string> client_secret{};
    std::optional<bool> expand_captures{};
    std::optional<bool> expand_attempts{};
    std::optional<bool> all_keys_required{};
};

class PaymentRetrieveBodyWithCredentials
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_id(std::optional<MerchantIdValue> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_force_sync(std::optional<bool> value)
    {
        force_sync = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_force_sync() const noexcept
    {
        return force_sync;
    }

    void set_merchant_connector_details(std::optional<MerchantConnectorDetailsWrapValue> value)
    {
        merchant_connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorDetailsWrapValue>&
    get_merchant_connector_details() const noexcept
    {
        return merchant_connector_details;
    }

    PaymentIdValue payment_id{};
    std::optional<MerchantIdValue> merchant_id{};
    std::optional<bool> force_sync{};
    std::optional<MerchantConnectorDetailsWrapValue> merchant_connector_details{};
};

class PaymentSurchargeDetailsResponse
{
public:
    void set_surcharge_amount(MinorUnitValue value)
    {
        surcharge_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_surcharge_amount() const noexcept
    {
        return surcharge_amount;
    }

    void set_tax_amount(std::optional<MinorUnitValue> value)
    {
        tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_tax_amount() const noexcept
    {
        return tax_amount;
    }

    void set_surcharge_percentage(std::optional<double> value)
    {
        surcharge_percentage = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_surcharge_percentage() const noexcept
    {
        return surcharge_percentage;
    }

    void set_error_details(std::optional<SurchargeErrorDetailsValue> value)
    {
        error_details = std::move(value);
    }

    [[nodiscard]] const std::optional<SurchargeErrorDetailsValue>&
    get_error_details() const noexcept
    {
        return error_details;
    }

    MinorUnitValue surcharge_amount{};
    std::optional<MinorUnitValue> tax_amount{};
    std::optional<double> surcharge_percentage{};
    std::optional<SurchargeErrorDetailsValue> error_details{};
};

class PaymentsApproveRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    PaymentIdValue payment_id{};
};

class PaymentsExtendAuthorizationRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    PaymentIdValue payment_id{};
};

class PaymentsExternalAuthenticationResponse
{
public:
    void set_transaction_status(TransactionStatusValue value)
    {
        transaction_status = std::move(value);
    }

    [[nodiscard]] const TransactionStatusValue& get_transaction_status() const noexcept
    {
        return transaction_status;
    }

    void set_acs_url(std::optional<std::string> value)
    {
        acs_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acs_url() const noexcept
    {
        return acs_url;
    }

    void set_challenge_request(std::optional<std::string> value)
    {
        challenge_request = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_challenge_request() const noexcept
    {
        return challenge_request;
    }

    void set_challenge_request_key(std::optional<std::string> value)
    {
        challenge_request_key = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_challenge_request_key() const noexcept
    {
        return challenge_request_key;
    }

    void set_acs_reference_number(std::optional<std::string> value)
    {
        acs_reference_number = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acs_reference_number() const noexcept
    {
        return acs_reference_number;
    }

    void set_acs_trans_id(std::optional<std::string> value)
    {
        acs_trans_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acs_trans_id() const noexcept
    {
        return acs_trans_id;
    }

    void set_three_dsserver_trans_id(std::optional<std::string> value)
    {
        three_dsserver_trans_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_three_dsserver_trans_id() const noexcept
    {
        return three_dsserver_trans_id;
    }

    void set_acs_signed_content(std::optional<std::string> value)
    {
        acs_signed_content = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acs_signed_content() const noexcept
    {
        return acs_signed_content;
    }

    void set_three_ds_requestor_url(std::string value)
    {
        three_ds_requestor_url = std::move(value);
    }

    [[nodiscard]] const std::string& get_three_ds_requestor_url() const noexcept
    {
        return three_ds_requestor_url;
    }

    void set_three_ds_requestor_app_url(std::optional<std::string> value)
    {
        three_ds_requestor_app_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_three_ds_requestor_app_url() const noexcept
    {
        return three_ds_requestor_app_url;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    TransactionStatusValue transaction_status{};
    std::optional<std::string> acs_url{};
    std::optional<std::string> challenge_request{};
    std::optional<std::string> challenge_request_key{};
    std::optional<std::string> acs_reference_number{};
    std::optional<std::string> acs_trans_id{};
    std::optional<std::string> three_dsserver_trans_id{};
    std::optional<std::string> acs_signed_content{};
    std::string three_ds_requestor_url{};
    std::optional<std::string> three_ds_requestor_app_url{};
    std::optional<std::string> error_message{};
};

class PaymentsGetIntentRequest
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
    }

    GlobalPaymentIdValue id{};
};

class PaymentsManualStatusUpdateEligibleStatusesResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_eligible_statuses(std::vector<ManualUpdateIntentStatusValue> value)
    {
        eligible_statuses = std::move(value);
    }

    [[nodiscard]] const std::vector<ManualUpdateIntentStatusValue>&
    get_eligible_statuses() const noexcept
    {
        return eligible_statuses;
    }

    PaymentIdValue payment_id{};
    std::vector<ManualUpdateIntentStatusValue> eligible_statuses{};
};

class PaymentsManualStatusUpdateRequest
{
public:
    void set_intent_status(ManualUpdateIntentStatusValue value)
    {
        intent_status = std::move(value);
    }

    [[nodiscard]] const ManualUpdateIntentStatusValue& get_intent_status() const noexcept
    {
        return intent_status;
    }

    ManualUpdateIntentStatusValue intent_status{};
};

class PaymentsManualStatusUpdateResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_attempt_id(std::string value)
    {
        attempt_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_attempt_id() const noexcept
    {
        return attempt_id;
    }

    void set_intent_status(IntentStatusValue value)
    {
        intent_status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_intent_status() const noexcept
    {
        return intent_status;
    }

    void set_attempt_status(AttemptStatusValue value)
    {
        attempt_status = std::move(value);
    }

    [[nodiscard]] const AttemptStatusValue& get_attempt_status() const noexcept
    {
        return attempt_status;
    }

    PaymentIdValue payment_id{};
    std::string attempt_id{};
    IntentStatusValue intent_status{};
    AttemptStatusValue attempt_status{};
};

class PaymentsManualUpdateRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_attempt_id(std::string value)
    {
        attempt_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_attempt_id() const noexcept
    {
        return attempt_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_attempt_status(std::optional<AttemptStatusValue> value)
    {
        attempt_status = std::move(value);
    }

    [[nodiscard]] const std::optional<AttemptStatusValue>& get_attempt_status() const noexcept
    {
        return attempt_status;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_error_reason(std::optional<std::string> value)
    {
        error_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_reason() const noexcept
    {
        return error_reason;
    }

    void set_connector_transaction_id(std::optional<std::string> value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_amount_capturable(std::optional<MinorUnitValue> value)
    {
        amount_capturable = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_capturable() const noexcept
    {
        return amount_capturable;
    }

    void set_update_amount_captured(std::optional<bool> value)
    {
        update_amount_captured = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_update_amount_captured() const noexcept
    {
        return update_amount_captured;
    }

    void set_amount_captured(std::optional<MinorUnitValue> value)
    {
        amount_captured = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_captured() const noexcept
    {
        return amount_captured;
    }

    PaymentIdValue payment_id{};
    std::string attempt_id{};
    MerchantIdValue merchant_id{};
    std::optional<AttemptStatusValue> attempt_status{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<std::string> error_reason{};
    std::optional<std::string> connector_transaction_id{};
    std::optional<MinorUnitValue> amount_capturable{};
    std::optional<bool> update_amount_captured{};
    std::optional<MinorUnitValue> amount_captured{};
};

class PaymentsManualUpdateResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_attempt_id(std::string value)
    {
        attempt_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_attempt_id() const noexcept
    {
        return attempt_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_attempt_status(AttemptStatusValue value)
    {
        attempt_status = std::move(value);
    }

    [[nodiscard]] const AttemptStatusValue& get_attempt_status() const noexcept
    {
        return attempt_status;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_error_reason(std::optional<std::string> value)
    {
        error_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_reason() const noexcept
    {
        return error_reason;
    }

    void set_connector_transaction_id(std::optional<std::string> value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_amount_capturable(std::optional<MinorUnitValue> value)
    {
        amount_capturable = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_capturable() const noexcept
    {
        return amount_capturable;
    }

    void set_amount_captured(std::optional<MinorUnitValue> value)
    {
        amount_captured = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_captured() const noexcept
    {
        return amount_captured;
    }

    PaymentIdValue payment_id{};
    std::string attempt_id{};
    MerchantIdValue merchant_id{};
    AttemptStatusValue attempt_status{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<std::string> error_reason{};
    std::optional<std::string> connector_transaction_id{};
    std::optional<MinorUnitValue> amount_capturable{};
    std::optional<MinorUnitValue> amount_captured{};
};

class PaymentsPostCaptureVoidSyncTrackingData
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    PaymentIdValue payment_id{};
    MerchantIdValue merchant_id{};
};

class PaymentsPostSessionTokensRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_payment_method_type(PaymentMethodTypeValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodTypeValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method(PaymentMethodValue value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method() const noexcept
    {
        return payment_method;
    }

    PaymentIdValue payment_id{};
    std::optional<SecretValue> client_secret{};
    PaymentMethodTypeValue payment_method_type{};
    PaymentMethodValue payment_method{};
};

class PaymentsRejectRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    PaymentIdValue payment_id{};
};

class PaymentsResponseForm
{
public:
    void set_transaction_id(std::string value)
    {
        transaction_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_transaction_id() const noexcept
    {
        return transaction_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_order_id(std::string value)
    {
        order_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_order_id() const noexcept
    {
        return order_id;
    }

    std::string transaction_id{};
    MerchantIdValue merchant_id{};
    std::string order_id{};
};

class PaymentsRetrieveRequest
{
public:
    void set_resource_id(PaymentIdType value)
    {
        resource_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdType& get_resource_id() const noexcept
    {
        return resource_id;
    }

    void set_merchant_id(std::optional<MerchantIdValue> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_force_sync(bool value)
    {
        force_sync = std::move(value);
    }

    [[nodiscard]] const bool& get_force_sync() const noexcept
    {
        return force_sync;
    }

    void set_param(std::optional<std::string> value)
    {
        param = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_param() const noexcept
    {
        return param;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_merchant_connector_details(std::optional<MerchantConnectorDetailsWrapValue> value)
    {
        merchant_connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorDetailsWrapValue>&
    get_merchant_connector_details() const noexcept
    {
        return merchant_connector_details;
    }

    void set_client_secret(std::optional<std::string> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_expand_captures(std::optional<bool> value)
    {
        expand_captures = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_expand_captures() const noexcept
    {
        return expand_captures;
    }

    void set_expand_attempts(std::optional<bool> value)
    {
        expand_attempts = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_expand_attempts() const noexcept
    {
        return expand_attempts;
    }

    void set_all_keys_required(std::optional<bool> value)
    {
        all_keys_required = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_all_keys_required() const noexcept
    {
        return all_keys_required;
    }

    PaymentIdType resource_id{};
    std::optional<MerchantIdValue> merchant_id{};
    bool force_sync{};
    std::optional<std::string> param{};
    std::optional<std::string> connector{};
    std::optional<MerchantConnectorDetailsWrapValue> merchant_connector_details{};
    std::optional<std::string> client_secret{};
    std::optional<bool> expand_captures{};
    std::optional<bool> expand_attempts{};
    std::optional<bool> all_keys_required{};
};

class PaymentsSessionRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_client_secret(std::optional<std::string> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_wallets(std::vector<PaymentMethodTypeValue> value)
    {
        wallets = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentMethodTypeValue>& get_wallets() const noexcept
    {
        return wallets;
    }

    void set_merchant_connector_details(std::optional<MerchantConnectorDetailsWrapValue> value)
    {
        merchant_connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorDetailsWrapValue>&
    get_merchant_connector_details() const noexcept
    {
        return merchant_connector_details;
    }

    PaymentIdValue payment_id{};
    std::optional<std::string> client_secret{};
    std::vector<PaymentMethodTypeValue> wallets{};
    std::optional<MerchantConnectorDetailsWrapValue> merchant_connector_details{};
};

class PaymentsSessionResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_client_secret(SecretValue value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_session_token(std::vector<SessionToken> value)
    {
        session_token = std::move(value);
    }

    [[nodiscard]] const std::vector<SessionToken>& get_session_token() const noexcept
    {
        return session_token;
    }

    void set_vault_details(std::optional<VaultDetailsResponse> value)
    {
        vault_details = std::move(value);
    }

    [[nodiscard]] const std::optional<VaultDetailsResponse>& get_vault_details() const noexcept
    {
        return vault_details;
    }

    PaymentIdValue payment_id{};
    SecretValue client_secret{};
    std::vector<SessionToken> session_token{};
    std::optional<VaultDetailsResponse> vault_details{};
};

class PaymentsStartRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_attempt_id(std::string value)
    {
        attempt_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_attempt_id() const noexcept
    {
        return attempt_id;
    }

    PaymentIdValue payment_id{};
    MerchantIdValue merchant_id{};
    std::string attempt_id{};
};

class PlatformPaymentListFilters
{
public:
    void set_connector(
        std::unordered_map<std::string, std::vector<MerchantConnectorInfoValue>> value
    )
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::vector<MerchantConnectorInfoValue>>&
    get_connector() const noexcept
    {
        return connector;
    }

    void set_currency(std::vector<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::vector<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_status(std::vector<IntentStatusValue> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::vector<IntentStatusValue>& get_status() const noexcept
    {
        return status;
    }

    void set_payment_method(
        std::unordered_map<std::string, std::vector<PaymentMethodTypeValue>> value
    )
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::vector<PaymentMethodTypeValue>>&
    get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_authentication_type(std::vector<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::vector<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_card_network(std::vector<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::vector<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_discovery(std::vector<CardDiscoveryValue> value)
    {
        card_discovery = std::move(value);
    }

    [[nodiscard]] const std::vector<CardDiscoveryValue>& get_card_discovery() const noexcept
    {
        return card_discovery;
    }

    std::unordered_map<std::string, std::vector<MerchantConnectorInfoValue>> connector{};
    std::vector<CurrencyValue> currency{};
    std::vector<IntentStatusValue> status{};
    std::unordered_map<std::string, std::vector<PaymentMethodTypeValue>> payment_method{};
    std::vector<AuthenticationTypeValue> authentication_type{};
    std::vector<CardNetworkValue> card_network{};
    std::vector<CardDiscoveryValue> card_discovery{};
};

class ProxyCardData
{
public:
    void set_card_number(SecretValue value)
    {
        card_number = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_card_number() const noexcept
    {
        return card_number;
    }

    void set_card_exp_month(SecretValue value)
    {
        card_exp_month = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_card_exp_month() const noexcept
    {
        return card_exp_month;
    }

    void set_card_exp_year(SecretValue value)
    {
        card_exp_year = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_card_exp_year() const noexcept
    {
        return card_exp_year;
    }

    void set_card_holder_name(std::optional<SecretValue> value)
    {
        card_holder_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_holder_name() const noexcept
    {
        return card_holder_name;
    }

    void set_card_cvc(SecretValue value)
    {
        card_cvc = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_card_cvc() const noexcept
    {
        return card_cvc;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_type(std::optional<std::string> value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_type() const noexcept
    {
        return card_type;
    }

    void set_card_issuing_country(std::optional<std::string> value)
    {
        card_issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuing_country() const noexcept
    {
        return card_issuing_country;
    }

    void set_bank_code(std::optional<std::string> value)
    {
        bank_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bank_code() const noexcept
    {
        return bank_code;
    }

    void set_nick_name(std::optional<SecretValue> value)
    {
        nick_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_nick_name() const noexcept
    {
        return nick_name;
    }

    void set_bin_number(std::optional<std::string> value)
    {
        bin_number = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bin_number() const noexcept
    {
        return bin_number;
    }

    void set_last_four(std::optional<std::string> value)
    {
        last_four = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_last_four() const noexcept
    {
        return last_four;
    }

    SecretValue card_number{};
    SecretValue card_exp_month{};
    SecretValue card_exp_year{};
    std::optional<SecretValue> card_holder_name{};
    SecretValue card_cvc{};
    std::optional<std::string> card_issuer{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> bank_code{};
    std::optional<SecretValue> nick_name{};
    std::optional<std::string> bin_number{};
    std::optional<std::string> last_four{};
};

class RealTimePaymentDataResponse
{
public:
    void set_details(std::optional<RealTimePaymentData> value)
    {
        details = std::move(value);
    }

    [[nodiscard]] const std::optional<RealTimePaymentData>& get_details() const noexcept
    {
        return details;
    }

    std::optional<RealTimePaymentData> details{};
};

class RecoveryPaymentsResponse
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_intent_status(IntentStatusValue value)
    {
        intent_status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_intent_status() const noexcept
    {
        return intent_status;
    }

    void set_merchant_reference_id(std::optional<PaymentReferenceIdValue> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentReferenceIdValue>&
    get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    IntentStatusValue intent_status{};
    std::optional<PaymentReferenceIdValue> merchant_reference_id{};
    GlobalPaymentIdValue id{};
};

class RecoveryRequestAccepted
{
public:
    void set_merchant_reference_id(PaymentReferenceIdValue value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const PaymentReferenceIdValue& get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_connector_transaction_id(std::string value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    PaymentReferenceIdValue merchant_reference_id{};
    std::string connector_transaction_id{};
};

class RecoveryRetryWebhookDetails
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_merchant_reference_id(PaymentReferenceIdValue value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const PaymentReferenceIdValue& get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_next_retry(RecoveryNextRetryValue value)
    {
        next_retry = std::move(value);
    }

    [[nodiscard]] const RecoveryNextRetryValue& get_next_retry() const noexcept
    {
        return next_retry;
    }

    PaymentReferenceIdValue merchant_reference_id{};
    RecoveryNextRetryValue next_retry{};
    GlobalPaymentIdValue id{};
};

class RequestSurchargeDetails
{
public:
    void set_surcharge_amount(MinorUnitValue value)
    {
        surcharge_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_surcharge_amount() const noexcept
    {
        return surcharge_amount;
    }

    void set_tax_amount(std::optional<MinorUnitValue> value)
    {
        tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_tax_amount() const noexcept
    {
        return tax_amount;
    }

    void set_surcharge_percentage(std::optional<double> value)
    {
        surcharge_percentage = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_surcharge_percentage() const noexcept
    {
        return surcharge_percentage;
    }

    MinorUnitValue surcharge_amount{};
    std::optional<MinorUnitValue> tax_amount{};
    std::optional<double> surcharge_percentage{};
};

class ResponsePaymentMethodTypesForPayments
{
public:
    void set_payment_method_type(PaymentMethodValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(PaymentMethodTypeValue value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const PaymentMethodTypeValue& get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_payment_experience(std::optional<std::vector<PaymentExperienceValue>> value)
    {
        payment_experience = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentExperienceValue>>&
    get_payment_experience() const noexcept
    {
        return payment_experience;
    }

    void set_extra_information(std::optional<PaymentMethodSubtypeSpecificDataValue> value)
    {
        extra_information = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodSubtypeSpecificDataValue>&
    get_extra_information() const noexcept
    {
        return extra_information;
    }

    void set_required_fields(std::vector<RequiredFieldInfoValue> value)
    {
        required_fields = std::move(value);
    }

    [[nodiscard]] const std::vector<RequiredFieldInfoValue>& get_required_fields() const noexcept
    {
        return required_fields;
    }

    void set_surcharge_details(std::optional<SurchargeDetailsResponseValue> value)
    {
        surcharge_details = std::move(value);
    }

    [[nodiscard]] const std::optional<SurchargeDetailsResponseValue>&
    get_surcharge_details() const noexcept
    {
        return surcharge_details;
    }

    PaymentMethodValue payment_method_type{};
    PaymentMethodTypeValue payment_method_subtype{};
    std::optional<std::vector<PaymentExperienceValue>> payment_experience{};
    std::optional<PaymentMethodSubtypeSpecificDataValue> extra_information{};
    std::vector<RequiredFieldInfoValue> required_fields{};
    std::optional<SurchargeDetailsResponseValue> surcharge_details{};
};

class RetrievePaymentLinkResponse
{
public:
    void set_payment_link_id(std::string value)
    {
        payment_link_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_link_id() const noexcept
    {
        return payment_link_id;
    }

    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_processor_merchant_id(std::optional<MerchantIdValue> value)
    {
        processor_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_processor_merchant_id() const noexcept
    {
        return processor_merchant_id;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_link_to_pay(std::string value)
    {
        link_to_pay = std::move(value);
    }

    [[nodiscard]] const std::string& get_link_to_pay() const noexcept
    {
        return link_to_pay;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_created_at(PrimitiveDateTimeValue value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_expiry(std::optional<PrimitiveDateTimeValue> value)
    {
        expiry = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_expiry() const noexcept
    {
        return expiry;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_status(PaymentLinkStatus value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const PaymentLinkStatus& get_status() const noexcept
    {
        return status;
    }

    void set_currency(std::optional<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_secure_link(std::optional<std::string> value)
    {
        secure_link = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_secure_link() const noexcept
    {
        return secure_link;
    }

    std::string payment_link_id{};
    PaymentIdValue payment_id{};
    MerchantIdValue merchant_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    std::optional<ProfileIdValue> profile_id{};
    std::string link_to_pay{};
    MinorUnitValue amount{};
    std::optional<PrimitiveDateTimeValue> expiry{};
    std::optional<std::string> description{};
    PaymentLinkStatus status{};
    std::optional<CurrencyValue> currency{};
    std::optional<std::string> secure_link{};
    PrimitiveDateTimeValue created_at{};
};

class RewardData
{
public:
    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    MerchantIdValue merchant_id{};
};

class ScheduledExpirationTime
{
public:
    void set_date(PrimitiveDateTimeValue value)
    {
        date = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_date() const noexcept
    {
        return date;
    }

    void set_validity_after_expiration(std::optional<std::uint32_t> value)
    {
        validity_after_expiration = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_validity_after_expiration() const noexcept
    {
        return validity_after_expiration;
    }

    void set_pix_key(std::optional<PixKeyValue> value)
    {
        pix_key = std::move(value);
    }

    [[nodiscard]] const std::optional<PixKeyValue>& get_pix_key() const noexcept
    {
        return pix_key;
    }

    PrimitiveDateTimeValue date{};
    std::optional<std::uint32_t> validity_after_expiration{};
    std::optional<PixKeyValue> pix_key{};
};

class SdkInformation
{
public:
    void set_sdk_app_id(std::string value)
    {
        sdk_app_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_app_id() const noexcept
    {
        return sdk_app_id;
    }

    void set_sdk_enc_data(std::string value)
    {
        sdk_enc_data = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_enc_data() const noexcept
    {
        return sdk_enc_data;
    }

    void set_sdk_ephem_pub_key(std::unordered_map<std::string, std::string> value)
    {
        sdk_ephem_pub_key = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::string>&
    get_sdk_ephem_pub_key() const noexcept
    {
        return sdk_ephem_pub_key;
    }

    void set_sdk_trans_id(std::string value)
    {
        sdk_trans_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_trans_id() const noexcept
    {
        return sdk_trans_id;
    }

    void set_sdk_reference_number(std::string value)
    {
        sdk_reference_number = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_reference_number() const noexcept
    {
        return sdk_reference_number;
    }

    void set_sdk_max_timeout(std::uint8_t value)
    {
        sdk_max_timeout = std::move(value);
    }

    [[nodiscard]] const std::uint8_t& get_sdk_max_timeout() const noexcept
    {
        return sdk_max_timeout;
    }

    void set_sdk_type(std::optional<SdkType> value)
    {
        sdk_type = std::move(value);
    }

    [[nodiscard]] const std::optional<SdkType>& get_sdk_type() const noexcept
    {
        return sdk_type;
    }

    void set_device_details(std::optional<DeviceDetails> value)
    {
        device_details = std::move(value);
    }

    [[nodiscard]] const std::optional<DeviceDetails>& get_device_details() const noexcept
    {
        return device_details;
    }

    std::string sdk_app_id{};
    std::string sdk_enc_data{};
    std::unordered_map<std::string, std::string> sdk_ephem_pub_key{};
    std::string sdk_trans_id{};
    std::string sdk_reference_number{};
    std::uint8_t sdk_max_timeout{};
    std::optional<SdkType> sdk_type{};
    std::optional<DeviceDetails> device_details{};
};

class SdkNextActionData
{
public:
    void set_next_action(NextActionCall value)
    {
        next_action = std::move(value);
    }

    [[nodiscard]] const NextActionCall& get_next_action() const noexcept
    {
        return next_action;
    }

    void set_order_id(std::optional<std::string> value)
    {
        order_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_order_id() const noexcept
    {
        return order_id;
    }

    NextActionCall next_action{};
    std::optional<std::string> order_id{};
};

class SepaAndBacsBillingDetails
{
public:
    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_name(std::optional<SecretValue> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_name() const noexcept
    {
        return name;
    }

    std::optional<EmailValue> email{};
    std::optional<SecretValue> name{};
};

class SingleUseMandate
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

    MinorUnitValue amount{};
    CurrencyValue currency{};
};

enum class SortOn
{
    Amount,
    AttemptCount,
    Created,
    Modified,
};

class ThreeDsData
{
public:
    void set_three_ds_authentication_url(SecretValue value)
    {
        three_ds_authentication_url = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_three_ds_authentication_url() const noexcept
    {
        return three_ds_authentication_url;
    }

    void set_three_ds_authorize_url(SecretValue value)
    {
        three_ds_authorize_url = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_three_ds_authorize_url() const noexcept
    {
        return three_ds_authorize_url;
    }

    void set_three_ds_method_details(ThreeDsMethodData value)
    {
        three_ds_method_details = std::move(value);
    }

    [[nodiscard]] const ThreeDsMethodData& get_three_ds_method_details() const noexcept
    {
        return three_ds_method_details;
    }

    void set_poll_config(PollConfigResponse value)
    {
        poll_config = std::move(value);
    }

    [[nodiscard]] const PollConfigResponse& get_poll_config() const noexcept
    {
        return poll_config;
    }

    void set_message_version(std::optional<std::string> value)
    {
        message_version = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_message_version() const noexcept
    {
        return message_version;
    }

    void set_directory_server_id(std::optional<std::string> value)
    {
        directory_server_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_directory_server_id() const noexcept
    {
        return directory_server_id;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_three_ds_connector(std::optional<std::string> value)
    {
        three_ds_connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_three_ds_connector() const noexcept
    {
        return three_ds_connector;
    }

    SecretValue three_ds_authentication_url{};
    SecretValue three_ds_authorize_url{};
    ThreeDsMethodData three_ds_method_details{};
    PollConfigResponse poll_config{};
    std::optional<std::string> message_version{};
    std::optional<std::string> directory_server_id{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> three_ds_connector{};
};

enum class ThreeDsMethodKey
{
    ThreeDsMethodData,
    JWT,
};

class UpiCollectData
{
public:
    void set_vpa_id(std::optional<SecretValue> value)
    {
        vpa_id = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_vpa_id() const noexcept
    {
        return vpa_id;
    }

    void set_upi_source(std::optional<UpiSource> value)
    {
        upi_source = std::move(value);
    }

    [[nodiscard]] const std::optional<UpiSource>& get_upi_source() const noexcept
    {
        return upi_source;
    }

    std::optional<SecretValue> vpa_id{};
    std::optional<UpiSource> upi_source{};
};

class UpiIntentData
{
public:
    void set_upi_source(std::optional<UpiSource> value)
    {
        upi_source = std::move(value);
    }

    [[nodiscard]] const std::optional<UpiSource>& get_upi_source() const noexcept
    {
        return upi_source;
    }

    void set_app_name(std::optional<std::string> value)
    {
        app_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_app_name() const noexcept
    {
        return app_name;
    }

    std::optional<UpiSource> upi_source{};
    std::optional<std::string> app_name{};
};

class UpiQrData
{
public:
    void set_upi_source(std::optional<UpiSource> value)
    {
        upi_source = std::move(value);
    }

    [[nodiscard]] const std::optional<UpiSource>& get_upi_source() const noexcept
    {
        return upi_source;
    }

    std::optional<UpiSource> upi_source{};
};

class UpiResponse
{
public:
    void set_details(std::optional<UpiAdditionalDataValue> value)
    {
        details = std::move(value);
    }

    [[nodiscard]] const std::optional<UpiAdditionalDataValue>& get_details() const noexcept
    {
        return details;
    }

    std::optional<UpiAdditionalDataValue> details{};
};

class VaultDetails
{
public:
    void set_internal_vault(std::optional<InternalVaultSessionDetails> value)
    {
        internal_vault = std::move(value);
    }

    [[nodiscard]] const std::optional<InternalVaultSessionDetails>&
    get_internal_vault() const noexcept
    {
        return internal_vault;
    }

    void set_external_vault_details(std::optional<VaultSessionDetails> value)
    {
        external_vault_details = std::move(value);
    }

    [[nodiscard]] const std::optional<VaultSessionDetails>&
    get_external_vault_details() const noexcept
    {
        return external_vault_details;
    }

    std::optional<InternalVaultSessionDetails> internal_vault{};
    std::optional<VaultSessionDetails> external_vault_details{};
};

class VgsSessionDetails
{
public:
    void set_external_vault_id(SecretValue value)
    {
        external_vault_id = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_external_vault_id() const noexcept
    {
        return external_vault_id;
    }

    void set_sdk_env(std::string value)
    {
        sdk_env = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_env() const noexcept
    {
        return sdk_env;
    }

    SecretValue external_vault_id{};
    std::string sdk_env{};
};

class VgsVaultData
{
public:
    void set_vault_id(SecretValue value)
    {
        vault_id = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_vault_id() const noexcept
    {
        return vault_id;
    }

    void set_environment(std::string value)
    {
        environment = std::move(value);
    }

    [[nodiscard]] const std::string& get_environment() const noexcept
    {
        return environment;
    }

    SecretValue vault_id{};
    std::string environment{};
};

class VoucherNextStepData
{
public:
    void set_entry_date(std::optional<std::string> value)
    {
        entry_date = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_entry_date() const noexcept
    {
        return entry_date;
    }

    void set_expires_at(std::optional<std::int64_t> value)
    {
        expires_at = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_expires_at() const noexcept
    {
        return expires_at;
    }

    void set_expiry_date(std::optional<PrimitiveDateTimeValue> value)
    {
        expiry_date = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_expiry_date() const noexcept
    {
        return expiry_date;
    }

    void set_reference(std::string value)
    {
        reference = std::move(value);
    }

    [[nodiscard]] const std::string& get_reference() const noexcept
    {
        return reference;
    }

    void set_download_url(std::optional<UrlValue> value)
    {
        download_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_download_url() const noexcept
    {
        return download_url;
    }

    void set_instructions_url(std::optional<UrlValue> value)
    {
        instructions_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_instructions_url() const noexcept
    {
        return instructions_url;
    }

    void set_digitable_line(std::optional<SecretValue> value)
    {
        digitable_line = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_digitable_line() const noexcept
    {
        return digitable_line;
    }

    void set_barcode(std::optional<SecretValue> value)
    {
        barcode = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_barcode() const noexcept
    {
        return barcode;
    }

    void set_qr_code_url(std::optional<UrlValue> value)
    {
        qr_code_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_qr_code_url() const noexcept
    {
        return qr_code_url;
    }

    void set_raw_qr_data(std::optional<std::string> value)
    {
        raw_qr_data = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_raw_qr_data() const noexcept
    {
        return raw_qr_data;
    }

    std::optional<std::string> entry_date{};
    std::optional<std::int64_t> expires_at{};
    std::optional<PrimitiveDateTimeValue> expiry_date{};
    std::string reference{};
    std::optional<UrlValue> download_url{};
    std::optional<UrlValue> instructions_url{};
    std::optional<SecretValue> digitable_line{};
    std::optional<SecretValue> barcode{};
    std::optional<UrlValue> qr_code_url{};
    std::optional<std::string> raw_qr_data{};
};

class VoucherResponse
{
public:
    void set_details(std::optional<VoucherData> value)
    {
        details = std::move(value);
    }

    [[nodiscard]] const std::optional<VoucherData>& get_details() const noexcept
    {
        return details;
    }

    std::optional<VoucherData> details{};
};

class WaitScreenInstructions
{
public:
    void set_display_from_timestamp(std::int64_t value)
    {
        display_from_timestamp = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_display_from_timestamp() const noexcept
    {
        return display_from_timestamp;
    }

    void set_display_to_timestamp(std::optional<std::int64_t> value)
    {
        display_to_timestamp = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_display_to_timestamp() const noexcept
    {
        return display_to_timestamp;
    }

    void set_poll_config(std::optional<PollConfig> value)
    {
        poll_config = std::move(value);
    }

    [[nodiscard]] const std::optional<PollConfig>& get_poll_config() const noexcept
    {
        return poll_config;
    }

    std::int64_t display_from_timestamp{};
    std::optional<std::int64_t> display_to_timestamp{};
    std::optional<PollConfig> poll_config{};
};

class WalletResponse
{
public:
    void set_details(std::optional<WalletResponseData> value)
    {
        details = std::move(value);
    }

    [[nodiscard]] const std::optional<WalletResponseData>& get_details() const noexcept
    {
        return details;
    }

    std::optional<WalletResponseData> details{};
};

class AddressDetailsWithPhone
{
public:
    void set_address(std::optional<AddressDetails> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressDetails>& get_address() const noexcept
    {
        return address;
    }

    void set_phone_number(std::optional<SecretValue> value)
    {
        phone_number = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_phone_number() const noexcept
    {
        return phone_number;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    std::optional<AddressDetails> address{};
    std::optional<SecretValue> phone_number{};
    std::optional<EmailValue> email{};
};

class ApiIssuerErrorDetails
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

    void set_network_details(std::optional<ApiNetworkErrorDetails> value)
    {
        network_details = std::move(value);
    }

    [[nodiscard]] const std::optional<ApiNetworkErrorDetails>& get_network_details() const noexcept
    {
        return network_details;
    }

    std::optional<std::string> code{};
    std::optional<std::string> message{};
    std::optional<ApiNetworkErrorDetails> network_details{};
};

class EligibilityOfferDetails
{
public:
    void set_uplifted_offer_quote_ids(std::vector<std::string> value)
    {
        uplifted_offer_quote_ids = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_uplifted_offer_quote_ids() const noexcept
    {
        return uplifted_offer_quote_ids;
    }

    void set_eligible_offers(std::vector<EligibleOffer> value)
    {
        eligible_offers = std::move(value);
    }

    [[nodiscard]] const std::vector<EligibleOffer>& get_eligible_offers() const noexcept
    {
        return eligible_offers;
    }

    std::vector<std::string> uplifted_offer_quote_ids{};
    std::vector<EligibleOffer> eligible_offers{};
};

class MandateValidationFields
{
public:
    void set_recurring_details(std::optional<RecurringDetailsValue> value)
    {
        recurring_details = std::move(value);
    }

    [[nodiscard]] const std::optional<RecurringDetailsValue>& get_recurring_details() const noexcept
    {
        return recurring_details;
    }

    void set_confirm(std::optional<bool> value)
    {
        confirm = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_confirm() const noexcept
    {
        return confirm;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_mandate_data(std::optional<MandateData> value)
    {
        mandate_data = std::move(value);
    }

    [[nodiscard]] const std::optional<MandateData>& get_mandate_data() const noexcept
    {
        return mandate_data;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_off_session(std::optional<bool> value)
    {
        off_session = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_off_session() const noexcept
    {
        return off_session;
    }

    std::optional<RecurringDetailsValue> recurring_details{};
    std::optional<bool> confirm{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<MandateData> mandate_data{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<bool> off_session{};
};

class NetworkParams
{
public:
    void set_cartes_bancaires(std::optional<CartesBancairesParams> value)
    {
        cartes_bancaires = std::move(value);
    }

    [[nodiscard]] const std::optional<CartesBancairesParams>& get_cartes_bancaires() const noexcept
    {
        return cartes_bancaires;
    }

    std::optional<CartesBancairesParams> cartes_bancaires{};
};

enum class NextActionData
{
    RedirectToUrl,
    RedirectInsidePopup,
    DisplayBankTransferInformation,
    ThirdPartySdkSessionToken,
    QrCodeInformation,
    FetchQrCodeInformation,
    InvokeUpiIntentSdk,
    InvokeUpiQrFlow,
    DisplayVoucherInformation,
    WaitScreenInformation,
    ThreeDsInvoke,
    InvokeSdkClient,
    CollectOtp,
    InvokeHiddenIframe,
    InvokeDdc,
};

class Order
{
public:
    void set_on(SortOn value)
    {
        on = std::move(value);
    }

    [[nodiscard]] const SortOn& get_on() const noexcept
    {
        return on;
    }

    void set_by(SortBy value)
    {
        by = std::move(value);
    }

    [[nodiscard]] const SortBy& get_by() const noexcept
    {
        return by;
    }

    SortOn on{};
    SortBy by{};
};

class PaymentLinkDetails
{
public:
    void set_amount(StringMajorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const StringMajorUnitValue& get_amount() const noexcept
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

    void set_pub_key(std::string value)
    {
        pub_key = std::move(value);
    }

    [[nodiscard]] const std::string& get_pub_key() const noexcept
    {
        return pub_key;
    }

    void set_client_secret(std::string value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::string& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_session_expiry(PrimitiveDateTimeValue value)
    {
        session_expiry = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_session_expiry() const noexcept
    {
        return session_expiry;
    }

    void set_merchant_logo(std::string value)
    {
        merchant_logo = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_logo() const noexcept
    {
        return merchant_logo;
    }

    void set_return_url(std::string value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::string& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_merchant_name(std::string value)
    {
        merchant_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_name() const noexcept
    {
        return merchant_name;
    }

    void set_order_details(std::optional<std::vector<OrderDetailsWithStringAmount>> value)
    {
        order_details = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<OrderDetailsWithStringAmount>>&
    get_order_details() const noexcept
    {
        return order_details;
    }

    void set_max_items_visible_after_collapse(std::int8_t value)
    {
        max_items_visible_after_collapse = std::move(value);
    }

    [[nodiscard]] const std::int8_t& get_max_items_visible_after_collapse() const noexcept
    {
        return max_items_visible_after_collapse;
    }

    void set_theme(std::string value)
    {
        theme = std::move(value);
    }

    [[nodiscard]] const std::string& get_theme() const noexcept
    {
        return theme;
    }

    void set_merchant_description(std::optional<std::string> value)
    {
        merchant_description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_description() const noexcept
    {
        return merchant_description;
    }

    void set_sdk_layout(std::string value)
    {
        sdk_layout = std::move(value);
    }

    [[nodiscard]] const std::string& get_sdk_layout() const noexcept
    {
        return sdk_layout;
    }

    void set_display_sdk_only(bool value)
    {
        display_sdk_only = std::move(value);
    }

    [[nodiscard]] const bool& get_display_sdk_only() const noexcept
    {
        return display_sdk_only;
    }

    void set_hide_card_nickname_field(bool value)
    {
        hide_card_nickname_field = std::move(value);
    }

    [[nodiscard]] const bool& get_hide_card_nickname_field() const noexcept
    {
        return hide_card_nickname_field;
    }

    void set_show_card_form_by_default(bool value)
    {
        show_card_form_by_default = std::move(value);
    }

    [[nodiscard]] const bool& get_show_card_form_by_default() const noexcept
    {
        return show_card_form_by_default;
    }

    void set_locale(std::optional<std::string> value)
    {
        locale = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_locale() const noexcept
    {
        return locale;
    }

    void set_transaction_details(
        std::optional<std::vector<PaymentLinkTransactionDetailsValue>> value
    )
    {
        transaction_details = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentLinkTransactionDetailsValue>>&
    get_transaction_details() const noexcept
    {
        return transaction_details;
    }

    void set_background_image(std::optional<PaymentLinkBackgroundImageConfigValue> value)
    {
        background_image = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkBackgroundImageConfigValue>&
    get_background_image() const noexcept
    {
        return background_image;
    }

    void set_details_layout(std::optional<PaymentLinkDetailsLayoutValue> value)
    {
        details_layout = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkDetailsLayoutValue>&
    get_details_layout() const noexcept
    {
        return details_layout;
    }

    void set_branding_visibility(std::optional<bool> value)
    {
        branding_visibility = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_branding_visibility() const noexcept
    {
        return branding_visibility;
    }

    void set_payment_button_text(std::optional<std::string> value)
    {
        payment_button_text = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_button_text() const noexcept
    {
        return payment_button_text;
    }

    void set_skip_status_screen(std::optional<bool> value)
    {
        skip_status_screen = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_skip_status_screen() const noexcept
    {
        return skip_status_screen;
    }

    void set_custom_message_for_card_terms(std::optional<std::string> value)
    {
        custom_message_for_card_terms = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_custom_message_for_card_terms() const noexcept
    {
        return custom_message_for_card_terms;
    }

    void set_custom_message_for_payment_method_types(std::optional<PaymentMethodsConfigValue> value)
    {
        custom_message_for_payment_method_types = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodsConfigValue>&
    get_custom_message_for_payment_method_types() const noexcept
    {
        return custom_message_for_payment_method_types;
    }

    void set_payment_button_colour(std::optional<std::string> value)
    {
        payment_button_colour = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_button_colour() const noexcept
    {
        return payment_button_colour;
    }

    void set_payment_button_text_colour(std::optional<std::string> value)
    {
        payment_button_text_colour = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_button_text_colour() const noexcept
    {
        return payment_button_text_colour;
    }

    void set_background_colour(std::optional<std::string> value)
    {
        background_colour = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_background_colour() const noexcept
    {
        return background_colour;
    }

    void set_sdk_ui_rules(
        std::optional<std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>
            value
    )
    {
        sdk_ui_rules = std::move(value);
    }

    [[nodiscard]] const std::optional<
        std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>&
    get_sdk_ui_rules() const noexcept
    {
        return sdk_ui_rules;
    }

    void set_status(IntentStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_enable_button_only_on_form_ready(bool value)
    {
        enable_button_only_on_form_ready = std::move(value);
    }

    [[nodiscard]] const bool& get_enable_button_only_on_form_ready() const noexcept
    {
        return enable_button_only_on_form_ready;
    }

    void set_payment_form_header_text(std::optional<std::string> value)
    {
        payment_form_header_text = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_form_header_text() const noexcept
    {
        return payment_form_header_text;
    }

    void set_payment_form_label_type(std::optional<PaymentLinkSdkLabelTypeValue> value)
    {
        payment_form_label_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkSdkLabelTypeValue>&
    get_payment_form_label_type() const noexcept
    {
        return payment_form_label_type;
    }

    void set_show_card_terms(std::optional<PaymentLinkShowSdkTermsValue> value)
    {
        show_card_terms = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkShowSdkTermsValue>&
    get_show_card_terms() const noexcept
    {
        return show_card_terms;
    }

    void set_is_setup_mandate_flow(std::optional<bool> value)
    {
        is_setup_mandate_flow = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_setup_mandate_flow() const noexcept
    {
        return is_setup_mandate_flow;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_setup_future_usage_applied(std::optional<FutureUsageValue> value)
    {
        setup_future_usage_applied = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>&
    get_setup_future_usage_applied() const noexcept
    {
        return setup_future_usage_applied;
    }

    void set_color_icon_card_cvc_error(std::optional<std::string> value)
    {
        color_icon_card_cvc_error = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_color_icon_card_cvc_error() const noexcept
    {
        return color_icon_card_cvc_error;
    }

    void set_show_merchant_name(std::optional<bool> value)
    {
        show_merchant_name = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_show_merchant_name() const noexcept
    {
        return show_merchant_name;
    }

    void set_payment_methods_separator_text(std::optional<std::string> value)
    {
        payment_methods_separator_text = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_payment_methods_separator_text() const noexcept
    {
        return payment_methods_separator_text;
    }

    StringMajorUnitValue amount{};
    CurrencyValue currency{};
    std::string pub_key{};
    std::string client_secret{};
    PaymentIdValue payment_id{};
    PrimitiveDateTimeValue session_expiry{};
    std::string merchant_logo{};
    std::string return_url{};
    std::string merchant_name{};
    std::optional<std::vector<OrderDetailsWithStringAmount>> order_details{};
    std::int8_t max_items_visible_after_collapse{};
    std::string theme{};
    std::optional<std::string> merchant_description{};
    std::string sdk_layout{};
    bool display_sdk_only{};
    bool hide_card_nickname_field{};
    bool show_card_form_by_default{};
    std::optional<std::string> locale{};
    std::optional<std::vector<PaymentLinkTransactionDetailsValue>> transaction_details{};
    std::optional<PaymentLinkBackgroundImageConfigValue> background_image{};
    std::optional<PaymentLinkDetailsLayoutValue> details_layout{};
    std::optional<bool> branding_visibility{};
    std::optional<std::string> payment_button_text{};
    std::optional<bool> skip_status_screen{};
    std::optional<std::string> custom_message_for_card_terms{};
    std::optional<PaymentMethodsConfigValue> custom_message_for_payment_method_types{};
    std::optional<std::string> payment_button_colour{};
    std::optional<std::string> payment_button_text_colour{};
    std::optional<std::string> background_colour{};
    std::optional<std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>
        sdk_ui_rules{};
    IntentStatusValue status{};
    bool enable_button_only_on_form_ready{};
    std::optional<std::string> payment_form_header_text{};
    std::optional<PaymentLinkSdkLabelTypeValue> payment_form_label_type{};
    std::optional<PaymentLinkShowSdkTermsValue> show_card_terms{};
    std::optional<bool> is_setup_mandate_flow{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<FutureUsageValue> setup_future_usage_applied{};
    std::optional<std::string> color_icon_card_cvc_error{};
    std::optional<bool> show_merchant_name{};
    std::optional<std::string> payment_methods_separator_text{};
};

class PaymentLinkListResponse
{
public:
    void set_size(std::size_t value)
    {
        size = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_size() const noexcept
    {
        return size;
    }

    void set_total_count(std::int64_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_total_count() const noexcept
    {
        return total_count;
    }

    void set_data(std::vector<RetrievePaymentLinkResponse> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<RetrievePaymentLinkResponse>& get_data() const noexcept
    {
        return data;
    }

    std::size_t size{};
    std::int64_t total_count{};
    std::vector<RetrievePaymentLinkResponse> data{};
};

class PaymentLinkStatusDetails
{
public:
    void set_amount(StringMajorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const StringMajorUnitValue& get_amount() const noexcept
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

    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_logo(std::string value)
    {
        merchant_logo = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_logo() const noexcept
    {
        return merchant_logo;
    }

    void set_merchant_name(std::string value)
    {
        merchant_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_name() const noexcept
    {
        return merchant_name;
    }

    void set_created(PrimitiveDateTimeValue value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created() const noexcept
    {
        return created;
    }

    void set_status(PaymentLinkStatusWrap value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const PaymentLinkStatusWrap& get_status() const noexcept
    {
        return status;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_redirect(bool value)
    {
        redirect = std::move(value);
    }

    [[nodiscard]] const bool& get_redirect() const noexcept
    {
        return redirect;
    }

    void set_theme(std::string value)
    {
        theme = std::move(value);
    }

    [[nodiscard]] const std::string& get_theme() const noexcept
    {
        return theme;
    }

    void set_return_url(std::string value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::string& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_locale(std::optional<std::string> value)
    {
        locale = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_locale() const noexcept
    {
        return locale;
    }

    void set_transaction_details(
        std::optional<std::vector<PaymentLinkTransactionDetailsValue>> value
    )
    {
        transaction_details = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentLinkTransactionDetailsValue>>&
    get_transaction_details() const noexcept
    {
        return transaction_details;
    }

    void set_unified_code(std::optional<std::string> value)
    {
        unified_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unified_code() const noexcept
    {
        return unified_code;
    }

    void set_unified_message(std::optional<std::string> value)
    {
        unified_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unified_message() const noexcept
    {
        return unified_message;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_setup_future_usage_applied(std::optional<FutureUsageValue> value)
    {
        setup_future_usage_applied = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>&
    get_setup_future_usage_applied() const noexcept
    {
        return setup_future_usage_applied;
    }

    void set_redirect_delay_seconds(std::optional<std::uint32_t> value)
    {
        redirect_delay_seconds = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_redirect_delay_seconds() const noexcept
    {
        return redirect_delay_seconds;
    }

    StringMajorUnitValue amount{};
    CurrencyValue currency{};
    PaymentIdValue payment_id{};
    std::string merchant_logo{};
    std::string merchant_name{};
    PrimitiveDateTimeValue created{};
    PaymentLinkStatusWrap status{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    bool redirect{};
    std::string theme{};
    std::string return_url{};
    std::optional<std::string> locale{};
    std::optional<std::vector<PaymentLinkTransactionDetailsValue>> transaction_details{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<FutureUsageValue> setup_future_usage_applied{};
    std::optional<std::uint32_t> redirect_delay_seconds{};
};

class PaymentListConstraints
{
public:
    void set_payment_id(std::optional<GlobalPaymentIdValue> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalPaymentIdValue>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_customer_id(std::optional<GlobalCustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalCustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_starting_after(std::optional<GlobalPaymentIdValue> value)
    {
        starting_after = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalPaymentIdValue>& get_starting_after() const noexcept
    {
        return starting_after;
    }

    void set_ending_before(std::optional<GlobalPaymentIdValue> value)
    {
        ending_before = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalPaymentIdValue>& get_ending_before() const noexcept
    {
        return ending_before;
    }

    void set_limit(PageSizeValue value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const PageSizeValue& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(PageOffsetValue value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const PageOffsetValue& get_offset() const noexcept
    {
        return offset;
    }

    void set_created(std::optional<PrimitiveDateTimeValue> value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created() const noexcept
    {
        return created;
    }

    void set_created_lt(std::optional<PrimitiveDateTimeValue> value)
    {
        created_lt = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_lt() const noexcept
    {
        return created_lt;
    }

    void set_created_gt(std::optional<PrimitiveDateTimeValue> value)
    {
        created_gt = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_gt() const noexcept
    {
        return created_gt;
    }

    void set_created_lte(std::optional<PrimitiveDateTimeValue> value)
    {
        created_lte = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_lte() const noexcept
    {
        return created_lte;
    }

    void set_created_gte(std::optional<PrimitiveDateTimeValue> value)
    {
        created_gte = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created_gte() const noexcept
    {
        return created_gte;
    }

    void set_start_amount(std::optional<std::int64_t> value)
    {
        start_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_start_amount() const noexcept
    {
        return start_amount;
    }

    void set_end_amount(std::optional<std::int64_t> value)
    {
        end_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_end_amount() const noexcept
    {
        return end_amount;
    }

    void set_connector(std::optional<std::vector<ConnectorValue>> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<ConnectorValue>>& get_connector() const noexcept
    {
        return connector;
    }

    void set_currency(std::optional<std::vector<CurrencyValue>> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CurrencyValue>>& get_currency() const noexcept
    {
        return currency;
    }

    void set_status(std::optional<std::vector<IntentStatusValue>> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<IntentStatusValue>>& get_status() const noexcept
    {
        return status;
    }

    void set_payment_method_type(std::optional<std::vector<PaymentMethodValue>> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentMethodValue>>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(std::optional<std::vector<PaymentMethodTypeValue>> value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentMethodTypeValue>>&
    get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_authentication_type(std::optional<std::vector<AuthenticationTypeValue>> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<AuthenticationTypeValue>>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_merchant_connector_id(
        std::optional<std::vector<MerchantConnectorAccountIdValue>> value
    )
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<MerchantConnectorAccountIdValue>>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_order_on(SortOn value)
    {
        order_on = std::move(value);
    }

    [[nodiscard]] const SortOn& get_order_on() const noexcept
    {
        return order_on;
    }

    void set_order_by(SortBy value)
    {
        order_by = std::move(value);
    }

    [[nodiscard]] const SortBy& get_order_by() const noexcept
    {
        return order_by;
    }

    void set_card_network(std::optional<std::vector<CardNetworkValue>> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardNetworkValue>>&
    get_card_network() const noexcept
    {
        return card_network;
    }

    void set_merchant_order_reference_id(std::optional<std::string> value)
    {
        merchant_order_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_order_reference_id() const noexcept
    {
        return merchant_order_reference_id;
    }

    std::optional<GlobalPaymentIdValue> payment_id{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<GlobalCustomerIdValue> customer_id{};
    std::optional<GlobalPaymentIdValue> starting_after{};
    std::optional<GlobalPaymentIdValue> ending_before{};
    std::optional<PrimitiveDateTimeValue> created{};
    std::optional<PrimitiveDateTimeValue> created_lt{};
    std::optional<PrimitiveDateTimeValue> created_gt{};
    std::optional<PrimitiveDateTimeValue> created_lte{};
    std::optional<PrimitiveDateTimeValue> created_gte{};
    std::optional<std::vector<ConnectorValue>> connector{};
    std::optional<std::vector<CurrencyValue>> currency{};
    std::optional<std::vector<IntentStatusValue>> status{};
    std::optional<std::vector<PaymentMethodValue>> payment_method_type{};
    std::optional<std::vector<PaymentMethodTypeValue>> payment_method_subtype{};
    std::optional<std::vector<AuthenticationTypeValue>> authentication_type{};
    std::optional<std::vector<MerchantConnectorAccountIdValue>> merchant_connector_id{};
    SortOn order_on{};
    SortBy order_by{};
    std::optional<std::vector<CardNetworkValue>> card_network{};
    std::optional<std::string> merchant_order_reference_id{};
    PageOffsetValue offset{};
    PageSizeValue limit{};
    std::optional<std::int64_t> end_amount{};
    std::optional<std::int64_t> start_amount{};
};

class PaymentMethodListResponseForPayments
{
public:
    void set_payment_methods_enabled(std::vector<ResponsePaymentMethodTypesForPayments> value)
    {
        payment_methods_enabled = std::move(value);
    }

    [[nodiscard]] const std::vector<ResponsePaymentMethodTypesForPayments>&
    get_payment_methods_enabled() const noexcept
    {
        return payment_methods_enabled;
    }

    void set_customer_payment_methods(
        std::optional<std::vector<CustomerPaymentMethodResponseItemValue>> value
    )
    {
        customer_payment_methods = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CustomerPaymentMethodResponseItemValue>>&
    get_customer_payment_methods() const noexcept
    {
        return customer_payment_methods;
    }

    std::vector<ResponsePaymentMethodTypesForPayments> payment_methods_enabled{};
    std::optional<std::vector<CustomerPaymentMethodResponseItemValue>> customer_payment_methods{};
};

class PaymentsCaptureResponse
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_status(IntentStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount(PaymentAmountDetailsResponse value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const PaymentAmountDetailsResponse& get_amount() const noexcept
    {
        return amount;
    }

    IntentStatusValue status{};
    PaymentAmountDetailsResponse amount{};
    GlobalPaymentIdValue id{};
};

class PaymentsDynamicTaxCalculationResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_net_amount(MinorUnitValue value)
    {
        net_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_net_amount() const noexcept
    {
        return net_amount;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_display_amount(DisplayAmountOnSdk value)
    {
        display_amount = std::move(value);
    }

    [[nodiscard]] const DisplayAmountOnSdk& get_display_amount() const noexcept
    {
        return display_amount;
    }

    PaymentIdValue payment_id{};
    MinorUnitValue net_amount{};
    std::optional<MinorUnitValue> order_tax_amount{};
    std::optional<MinorUnitValue> shipping_cost{};
    DisplayAmountOnSdk display_amount{};
};

class PaymentsEligibilityCheckResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_sdk_next_action(SdkNextAction value)
    {
        sdk_next_action = std::move(value);
    }

    [[nodiscard]] const SdkNextAction& get_sdk_next_action() const noexcept
    {
        return sdk_next_action;
    }

    PaymentIdValue payment_id{};
    SdkNextAction sdk_next_action{};
};

class PaymentsExternalAuthenticationRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_sdk_information(std::optional<SdkInformation> value)
    {
        sdk_information = std::move(value);
    }

    [[nodiscard]] const std::optional<SdkInformation>& get_sdk_information() const noexcept
    {
        return sdk_information;
    }

    void set_device_channel(DeviceChannel value)
    {
        device_channel = std::move(value);
    }

    [[nodiscard]] const DeviceChannel& get_device_channel() const noexcept
    {
        return device_channel;
    }

    void set_threeds_method_comp_ind(ThreeDsCompletionIndicator value)
    {
        threeds_method_comp_ind = std::move(value);
    }

    [[nodiscard]] const ThreeDsCompletionIndicator& get_threeds_method_comp_ind() const noexcept
    {
        return threeds_method_comp_ind;
    }

    PaymentIdValue payment_id{};
    std::optional<SecretValue> client_secret{};
    std::optional<SdkInformation> sdk_information{};
    DeviceChannel device_channel{};
    ThreeDsCompletionIndicator threeds_method_comp_ind{};
};

class PaymentsListResponseItem
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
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

    void set_customer_id(std::optional<GlobalCustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalCustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_payment_method_id(std::optional<GlobalPaymentMethodIdValue> value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalPaymentMethodIdValue>&
    get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    void set_status(IntentStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount(PaymentAmountDetailsResponse value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const PaymentAmountDetailsResponse& get_amount() const noexcept
    {
        return amount;
    }

    void set_created(PrimitiveDateTimeValue value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created() const noexcept
    {
        return created;
    }

    void set_payment_method_type(std::optional<PaymentMethodValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_customer(std::optional<CustomerDetailsResponse> value)
    {
        customer = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDetailsResponse>& get_customer() const noexcept
    {
        return customer;
    }

    void set_merchant_reference_id(std::optional<PaymentReferenceIdValue> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentReferenceIdValue>&
    get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_connector_payment_id(std::optional<std::string> value)
    {
        connector_payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_payment_id() const noexcept
    {
        return connector_payment_id;
    }

    void set_connector_response_reference_id(std::optional<std::string> value)
    {
        connector_response_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_connector_response_reference_id() const noexcept
    {
        return connector_response_reference_id;
    }

    void set_metadata(std::optional<SecretValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_attempt_count(std::int16_t value)
    {
        attempt_count = std::move(value);
    }

    [[nodiscard]] const std::int16_t& get_attempt_count() const noexcept
    {
        return attempt_count;
    }

    void set_error(std::optional<ErrorDetails> value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::optional<ErrorDetails>& get_error() const noexcept
    {
        return error;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    void set_order_details(std::optional<std::vector<SecretValue>> value)
    {
        order_details = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<SecretValue>>& get_order_details() const noexcept
    {
        return order_details;
    }

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_statement_descriptor(std::optional<StatementDescriptorValue> value)
    {
        statement_descriptor = std::move(value);
    }

    [[nodiscard]] const std::optional<StatementDescriptorValue>&
    get_statement_descriptor() const noexcept
    {
        return statement_descriptor;
    }

    void set_allowed_payment_method_types(std::optional<std::vector<PaymentMethodTypeValue>> value)
    {
        allowed_payment_method_types = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentMethodTypeValue>>&
    get_allowed_payment_method_types() const noexcept
    {
        return allowed_payment_method_types;
    }

    void set_authorization_count(std::optional<std::int32_t> value)
    {
        authorization_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int32_t>& get_authorization_count() const noexcept
    {
        return authorization_count;
    }

    void set_modified_at(std::optional<PrimitiveDateTimeValue> value)
    {
        modified_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_modified_at() const noexcept
    {
        return modified_at;
    }

    void set_is_split_payment(bool value)
    {
        is_split_payment = std::move(value);
    }

    [[nodiscard]] const bool& get_is_split_payment() const noexcept
    {
        return is_split_payment;
    }

    MerchantIdValue merchant_id{};
    ProfileIdValue profile_id{};
    std::optional<GlobalCustomerIdValue> customer_id{};
    std::optional<GlobalPaymentMethodIdValue> payment_method_id{};
    IntentStatusValue status{};
    PaymentAmountDetailsResponse amount{};
    PrimitiveDateTimeValue created{};
    std::optional<PaymentMethodValue> payment_method_type{};
    std::optional<PaymentMethodTypeValue> payment_method_subtype{};
    std::optional<std::string> connector{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    std::optional<CustomerDetailsResponse> customer{};
    std::optional<PaymentReferenceIdValue> merchant_reference_id{};
    std::optional<std::string> connector_payment_id{};
    std::optional<std::string> connector_response_reference_id{};
    std::optional<SecretValue> metadata{};
    std::optional<std::string> description{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::int16_t attempt_count{};
    std::optional<ErrorDetails> error{};
    std::optional<std::string> cancellation_reason{};
    std::optional<std::vector<SecretValue>> order_details{};
    std::optional<UrlValue> return_url{};
    std::optional<StatementDescriptorValue> statement_descriptor{};
    std::optional<std::vector<PaymentMethodTypeValue>> allowed_payment_method_types{};
    std::optional<std::int32_t> authorization_count{};
    std::optional<PrimitiveDateTimeValue> modified_at{};
    bool is_split_payment{};
    GlobalPaymentIdValue id{};
};

class PixAutomaticoMitData
{
public:
    void set_receiver_details(std::optional<SantanderPixAutomaticoReceiverDetails> value)
    {
        receiver_details = std::move(value);
    }

    [[nodiscard]] const std::optional<SantanderPixAutomaticoReceiverDetails>&
    get_receiver_details() const noexcept
    {
        return receiver_details;
    }

    void set_mandate_execution_date(std::optional<PrimitiveDateTimeValue> value)
    {
        mandate_execution_date = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_mandate_execution_date() const noexcept
    {
        return mandate_execution_date;
    }

    void set_auto_adjust_date(std::optional<bool> value)
    {
        auto_adjust_date = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_auto_adjust_date() const noexcept
    {
        return auto_adjust_date;
    }

    std::optional<SantanderPixAutomaticoReceiverDetails> receiver_details{};
    std::optional<PrimitiveDateTimeValue> mandate_execution_date{};
    std::optional<bool> auto_adjust_date{};
};

class PixAutomaticoPushData
{
public:
    void set_time(std::uint32_t value)
    {
        time = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_time() const noexcept
    {
        return time;
    }

    void set_retry_policy(std::optional<bool> value)
    {
        retry_policy = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_retry_policy() const noexcept
    {
        return retry_policy;
    }

    void set_mandate_details(std::optional<SantanderMandateDetails> value)
    {
        mandate_details = std::move(value);
    }

    [[nodiscard]] const std::optional<SantanderMandateDetails>& get_mandate_details() const noexcept
    {
        return mandate_details;
    }

    std::uint32_t time{};
    std::optional<bool> retry_policy{};
    std::optional<SantanderMandateDetails> mandate_details{};
};

class PixAutomaticoQrData
{
public:
    void set_retry_policy(std::optional<bool> value)
    {
        retry_policy = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_retry_policy() const noexcept
    {
        return retry_policy;
    }

    void set_mandate_details(std::optional<SantanderMandateDetails> value)
    {
        mandate_details = std::move(value);
    }

    [[nodiscard]] const std::optional<SantanderMandateDetails>& get_mandate_details() const noexcept
    {
        return mandate_details;
    }

    std::optional<bool> retry_policy{};
    std::optional<SantanderMandateDetails> mandate_details{};
};

class PlatformPaymentListItem
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_processor_merchant_id(std::optional<MerchantIdValue> value)
    {
        processor_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_processor_merchant_id() const noexcept
    {
        return processor_merchant_id;
    }

    void set_status(IntentStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_net_amount(std::optional<MinorUnitValue> value)
    {
        net_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_net_amount() const noexcept
    {
        return net_amount;
    }

    void set_amount_capturable(MinorUnitValue value)
    {
        amount_capturable = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount_capturable() const noexcept
    {
        return amount_capturable;
    }

    void set_state_metadata(std::optional<PaymentIntentStateMetadataValue> value)
    {
        state_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIntentStateMetadataValue>&
    get_state_metadata() const noexcept
    {
        return state_metadata;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_created(std::optional<PrimitiveDateTimeValue> value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created() const noexcept
    {
        return created;
    }

    void set_modified_at(std::optional<PrimitiveDateTimeValue> value)
    {
        modified_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_modified_at() const noexcept
    {
        return modified_at;
    }

    void set_currency(std::optional<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_order_details(std::optional<std::vector<SecretSerdeValueValue>> value)
    {
        order_details = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<SecretSerdeValueValue>>&
    get_order_details() const noexcept
    {
        return order_details;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_payment_method(std::optional<PaymentMethodValue> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_business_label(std::optional<std::string> value)
    {
        business_label = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_business_label() const noexcept
    {
        return business_label;
    }

    void set_business_country(std::optional<CountryAlpha2Value> value)
    {
        business_country = std::move(value);
    }

    [[nodiscard]] const std::optional<CountryAlpha2Value>& get_business_country() const noexcept
    {
        return business_country;
    }

    void set_business_sub_label(std::optional<std::string> value)
    {
        business_sub_label = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_business_sub_label() const noexcept
    {
        return business_sub_label;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_connector_transaction_id(std::optional<std::string> value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_attempt_count(std::int16_t value)
    {
        attempt_count = std::move(value);
    }

    [[nodiscard]] const std::int16_t& get_attempt_count() const noexcept
    {
        return attempt_count;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_merchant_order_reference_id(std::optional<std::string> value)
    {
        merchant_order_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_order_reference_id() const noexcept
    {
        return merchant_order_reference_id;
    }

    void set_metadata(std::optional<serde::Value> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_updated(std::optional<PrimitiveDateTimeValue> value)
    {
        updated = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_updated() const noexcept
    {
        return updated;
    }

    void set_extended_authorization_applied(
        std::optional<ExtendedAuthorizationAppliedBoolValue> value
    )
    {
        extended_authorization_applied = std::move(value);
    }

    [[nodiscard]] const std::optional<ExtendedAuthorizationAppliedBoolValue>&
    get_extended_authorization_applied() const noexcept
    {
        return extended_authorization_applied;
    }

    void set_extended_authorization_last_applied_at(std::optional<PrimitiveDateTimeValue> value)
    {
        extended_authorization_last_applied_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_extended_authorization_last_applied_at() const noexcept
    {
        return extended_authorization_last_applied_at;
    }

    void set_capture_before(std::optional<PrimitiveDateTimeValue> value)
    {
        capture_before = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_capture_before() const noexcept
    {
        return capture_before;
    }

    void set_card_discovery(std::optional<CardDiscoveryValue> value)
    {
        card_discovery = std::move(value);
    }

    [[nodiscard]] const std::optional<CardDiscoveryValue>& get_card_discovery() const noexcept
    {
        return card_discovery;
    }

    void set_mit_category(std::optional<MitCategoryValue> value)
    {
        mit_category = std::move(value);
    }

    [[nodiscard]] const std::optional<MitCategoryValue>& get_mit_category() const noexcept
    {
        return mit_category;
    }

    void set_tokenization(std::optional<TokenizationValue> value)
    {
        tokenization = std::move(value);
    }

    [[nodiscard]] const std::optional<TokenizationValue>& get_tokenization() const noexcept
    {
        return tokenization;
    }

    void set_force_3ds_challenge(std::optional<bool> value)
    {
        force_3ds_challenge = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_force_3ds_challenge() const noexcept
    {
        return force_3ds_challenge;
    }

    void set_force_3ds_challenge_trigger(std::optional<bool> value)
    {
        force_3ds_challenge_trigger = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_force_3ds_challenge_trigger() const noexcept
    {
        return force_3ds_challenge_trigger;
    }

    void set_issuer_error_code(std::optional<std::string> value)
    {
        issuer_error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_issuer_error_code() const noexcept
    {
        return issuer_error_code;
    }

    void set_issuer_error_message(std::optional<std::string> value)
    {
        issuer_error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_issuer_error_message() const noexcept
    {
        return issuer_error_message;
    }

    void set_is_iframe_redirection_enabled(std::optional<bool> value)
    {
        is_iframe_redirection_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_iframe_redirection_enabled() const noexcept
    {
        return is_iframe_redirection_enabled;
    }

    void set_payment_channel(std::optional<PaymentChannelValue> value)
    {
        payment_channel = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentChannelValue>& get_payment_channel() const noexcept
    {
        return payment_channel;
    }

    void set_enable_partial_authorization(std::optional<EnablePartialAuthorizationBoolValue> value)
    {
        enable_partial_authorization = std::move(value);
    }

    [[nodiscard]] const std::optional<EnablePartialAuthorizationBoolValue>&
    get_enable_partial_authorization() const noexcept
    {
        return enable_partial_authorization;
    }

    void set_enable_overcapture(std::optional<EnableOvercaptureBoolValue> value)
    {
        enable_overcapture = std::move(value);
    }

    [[nodiscard]] const std::optional<EnableOvercaptureBoolValue>&
    get_enable_overcapture() const noexcept
    {
        return enable_overcapture;
    }

    void set_is_overcapture_enabled(std::optional<OvercaptureEnabledBoolValue> value)
    {
        is_overcapture_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<OvercaptureEnabledBoolValue>&
    get_is_overcapture_enabled() const noexcept
    {
        return is_overcapture_enabled;
    }

    void set_network_details(std::optional<NetworkDetails> value)
    {
        network_details = std::move(value);
    }

    [[nodiscard]] const std::optional<NetworkDetails>& get_network_details() const noexcept
    {
        return network_details;
    }

    void set_is_stored_credential(std::optional<bool> value)
    {
        is_stored_credential = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_stored_credential() const noexcept
    {
        return is_stored_credential;
    }

    void set_request_extended_authorization(
        std::optional<RequestExtendedAuthorizationBoolValue> value
    )
    {
        request_extended_authorization = std::move(value);
    }

    [[nodiscard]] const std::optional<RequestExtendedAuthorizationBoolValue>&
    get_request_extended_authorization() const noexcept
    {
        return request_extended_authorization;
    }

    void set_billing_descriptor(std::optional<BillingDescriptorValue> value)
    {
        billing_descriptor = std::move(value);
    }

    [[nodiscard]] const std::optional<BillingDescriptorValue>&
    get_billing_descriptor() const noexcept
    {
        return billing_descriptor;
    }

    void set_partner_merchant_identifier_details(
        std::optional<PartnerMerchantIdentifierDetailsValue> value
    )
    {
        partner_merchant_identifier_details = std::move(value);
    }

    [[nodiscard]] const std::optional<PartnerMerchantIdentifierDetailsValue>&
    get_partner_merchant_identifier_details() const noexcept
    {
        return partner_merchant_identifier_details;
    }

    void set_installment_data(std::optional<InstallmentDataValue> value)
    {
        installment_data = std::move(value);
    }

    [[nodiscard]] const std::optional<InstallmentDataValue>& get_installment_data() const noexcept
    {
        return installment_data;
    }

    void set_sender_payment_instrument_id(std::optional<std::string> value)
    {
        sender_payment_instrument_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_sender_payment_instrument_id() const noexcept
    {
        return sender_payment_instrument_id;
    }

    void set_surcharge_details(std::optional<PaymentSurchargeDetailsResponse> value)
    {
        surcharge_details = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentSurchargeDetailsResponse>&
    get_surcharge_details() const noexcept
    {
        return surcharge_details;
    }

    void set_installment_options(std::optional<std::vector<InstallmentOptionValue>> value)
    {
        installment_options = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<InstallmentOptionValue>>&
    get_installment_options() const noexcept
    {
        return installment_options;
    }

    PaymentIdValue payment_id{};
    MerchantIdValue merchant_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    IntentStatusValue status{};
    MinorUnitValue amount{};
    std::optional<MinorUnitValue> net_amount{};
    MinorUnitValue amount_capturable{};
    std::optional<PaymentIntentStateMetadataValue> state_metadata{};
    std::optional<SecretValue> client_secret{};
    std::optional<PrimitiveDateTimeValue> created{};
    std::optional<PrimitiveDateTimeValue> modified_at{};
    std::optional<CurrencyValue> currency{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<std::string> description{};
    std::optional<std::vector<SecretSerdeValueValue>> order_details{};
    std::optional<std::string> connector{};
    std::optional<PaymentMethodValue> payment_method{};
    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<std::string> business_label{};
    std::optional<CountryAlpha2Value> business_country{};
    std::optional<std::string> business_sub_label{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<std::string> connector_transaction_id{};
    std::int16_t attempt_count{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    std::optional<std::string> merchant_order_reference_id{};
    std::optional<serde::Value> metadata{};
    std::optional<std::string> error_message{};
    std::optional<PrimitiveDateTimeValue> updated{};
    std::optional<ExtendedAuthorizationAppliedBoolValue> extended_authorization_applied{};
    std::optional<PrimitiveDateTimeValue> extended_authorization_last_applied_at{};
    std::optional<PrimitiveDateTimeValue> capture_before{};
    std::optional<CardDiscoveryValue> card_discovery{};
    std::optional<MitCategoryValue> mit_category{};
    std::optional<TokenizationValue> tokenization{};
    std::optional<bool> force_3ds_challenge{};
    std::optional<bool> force_3ds_challenge_trigger{};
    std::optional<std::string> issuer_error_code{};
    std::optional<std::string> issuer_error_message{};
    std::optional<bool> is_iframe_redirection_enabled{};
    std::optional<PaymentChannelValue> payment_channel{};
    std::optional<EnablePartialAuthorizationBoolValue> enable_partial_authorization{};
    std::optional<EnableOvercaptureBoolValue> enable_overcapture{};
    std::optional<OvercaptureEnabledBoolValue> is_overcapture_enabled{};
    std::optional<NetworkDetails> network_details{};
    std::optional<bool> is_stored_credential{};
    std::optional<RequestExtendedAuthorizationBoolValue> request_extended_authorization{};
    std::optional<BillingDescriptorValue> billing_descriptor{};
    std::optional<PartnerMerchantIdentifierDetailsValue> partner_merchant_identifier_details{};
    std::optional<InstallmentDataValue> installment_data{};
    std::optional<std::string> sender_payment_instrument_id{};
    std::optional<PaymentSurchargeDetailsResponse> surcharge_details{};
    std::optional<std::vector<InstallmentOptionValue>> installment_options{};
};

class RecoveryPaymentsListResponseItem
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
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

    void set_customer_id(std::optional<GlobalCustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalCustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_status(RecoveryStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const RecoveryStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount(PaymentAmountDetailsResponse value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const PaymentAmountDetailsResponse& get_amount() const noexcept
    {
        return amount;
    }

    void set_created(PrimitiveDateTimeValue value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created() const noexcept
    {
        return created;
    }

    void set_payment_method_type(std::optional<PaymentMethodValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_customer(std::optional<CustomerDetailsResponse> value)
    {
        customer = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDetailsResponse>& get_customer() const noexcept
    {
        return customer;
    }

    void set_merchant_reference_id(std::optional<PaymentReferenceIdValue> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentReferenceIdValue>&
    get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_attempt_count(std::int16_t value)
    {
        attempt_count = std::move(value);
    }

    [[nodiscard]] const std::int16_t& get_attempt_count() const noexcept
    {
        return attempt_count;
    }

    void set_error(std::optional<ErrorDetails> value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::optional<ErrorDetails>& get_error() const noexcept
    {
        return error;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    void set_modified_at(std::optional<PrimitiveDateTimeValue> value)
    {
        modified_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_modified_at() const noexcept
    {
        return modified_at;
    }

    void set_last_attempt_at(std::optional<PrimitiveDateTimeValue> value)
    {
        last_attempt_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_last_attempt_at() const noexcept
    {
        return last_attempt_at;
    }

    MerchantIdValue merchant_id{};
    ProfileIdValue profile_id{};
    std::optional<GlobalCustomerIdValue> customer_id{};
    RecoveryStatusValue status{};
    PaymentAmountDetailsResponse amount{};
    PrimitiveDateTimeValue created{};
    std::optional<PaymentMethodValue> payment_method_type{};
    std::optional<PaymentMethodTypeValue> payment_method_subtype{};
    std::optional<std::string> connector{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    std::optional<CustomerDetailsResponse> customer{};
    std::optional<PaymentReferenceIdValue> merchant_reference_id{};
    std::optional<std::string> description{};
    std::int16_t attempt_count{};
    std::optional<ErrorDetails> error{};
    std::optional<std::string> cancellation_reason{};
    std::optional<PrimitiveDateTimeValue> modified_at{};
    std::optional<PrimitiveDateTimeValue> last_attempt_at{};
    GlobalPaymentIdValue id{};
};

class ThirdPartySdkSessionResponse
{
public:
    void set_secrets(SecretInfoToInitiateSdk value)
    {
        secrets = std::move(value);
    }

    [[nodiscard]] const SecretInfoToInitiateSdk& get_secrets() const noexcept
    {
        return secrets;
    }

    SecretInfoToInitiateSdk secrets{};
};

class ExternalThreeDsData
{
public:
    void set_authentication_cryptogram(Cryptogram value)
    {
        authentication_cryptogram = std::move(value);
    }

    [[nodiscard]] const Cryptogram& get_authentication_cryptogram() const noexcept
    {
        return authentication_cryptogram;
    }

    void set_ds_trans_id(std::string value)
    {
        ds_trans_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_ds_trans_id() const noexcept
    {
        return ds_trans_id;
    }

    void set_version(SemanticVersionValue value)
    {
        version = std::move(value);
    }

    [[nodiscard]] const SemanticVersionValue& get_version() const noexcept
    {
        return version;
    }

    void set_eci(std::string value)
    {
        eci = std::move(value);
    }

    [[nodiscard]] const std::string& get_eci() const noexcept
    {
        return eci;
    }

    void set_transaction_status(TransactionStatusValue value)
    {
        transaction_status = std::move(value);
    }

    [[nodiscard]] const TransactionStatusValue& get_transaction_status() const noexcept
    {
        return transaction_status;
    }

    void set_exemption_indicator(std::optional<ExemptionIndicatorValue> value)
    {
        exemption_indicator = std::move(value);
    }

    [[nodiscard]] const std::optional<ExemptionIndicatorValue>&
    get_exemption_indicator() const noexcept
    {
        return exemption_indicator;
    }

    void set_network_params(std::optional<NetworkParams> value)
    {
        network_params = std::move(value);
    }

    [[nodiscard]] const std::optional<NetworkParams>& get_network_params() const noexcept
    {
        return network_params;
    }

    Cryptogram authentication_cryptogram{};
    std::string ds_trans_id{};
    SemanticVersionValue version{};
    std::string eci{};
    TransactionStatusValue transaction_status{};
    std::optional<ExemptionIndicatorValue> exemption_indicator{};
    std::optional<NetworkParams> network_params{};
};

class PaymentErrorDetails
{
public:
    void set_unified_details(std::optional<ApiUnifiedErrorDetails> value)
    {
        unified_details = std::move(value);
    }

    [[nodiscard]] const std::optional<ApiUnifiedErrorDetails>& get_unified_details() const noexcept
    {
        return unified_details;
    }

    void set_issuer_details(std::optional<ApiIssuerErrorDetails> value)
    {
        issuer_details = std::move(value);
    }

    [[nodiscard]] const std::optional<ApiIssuerErrorDetails>& get_issuer_details() const noexcept
    {
        return issuer_details;
    }

    void set_connector_details(std::optional<ApiConnectorErrorDetails> value)
    {
        connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<ApiConnectorErrorDetails>&
    get_connector_details() const noexcept
    {
        return connector_details;
    }

    std::optional<ApiUnifiedErrorDetails> unified_details{};
    std::optional<ApiIssuerErrorDetails> issuer_details{};
    std::optional<ApiConnectorErrorDetails> connector_details{};
};

enum class PaymentLinkData
{
    PaymentLinkDetails,
    PaymentLinkStatusDetails,
};

class PaymentListFilterConstraints
{
public:
    void set_query(std::optional<std::string> value)
    {
        query = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_query() const noexcept
    {
        return query;
    }

    void set_payment_id(std::optional<PaymentIdValue> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIdValue>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_limit(PageSizeValue value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const PageSizeValue& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(PageOffsetValue value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const PageOffsetValue& get_offset() const noexcept
    {
        return offset;
    }

    void set_amount_filter(std::optional<AmountFilter> value)
    {
        amount_filter = std::move(value);
    }

    [[nodiscard]] const std::optional<AmountFilter>& get_amount_filter() const noexcept
    {
        return amount_filter;
    }

    void set_time_range(std::optional<TimeRangeValue> value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeRangeValue>& get_time_range() const noexcept
    {
        return time_range;
    }

    void set_connector(std::optional<std::vector<ConnectorValue>> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<ConnectorValue>>& get_connector() const noexcept
    {
        return connector;
    }

    void set_currency(std::optional<std::vector<CurrencyValue>> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CurrencyValue>>& get_currency() const noexcept
    {
        return currency;
    }

    void set_status(std::optional<std::vector<IntentStatusValue>> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<IntentStatusValue>>& get_status() const noexcept
    {
        return status;
    }

    void set_payment_method(std::optional<std::vector<PaymentMethodValue>> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentMethodValue>>&
    get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::optional<std::vector<PaymentMethodTypeValue>> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentMethodTypeValue>>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_authentication_type(std::optional<std::vector<AuthenticationTypeValue>> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<AuthenticationTypeValue>>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_merchant_connector_id(
        std::optional<std::vector<MerchantConnectorAccountIdValue>> value
    )
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<MerchantConnectorAccountIdValue>>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_order(Order value)
    {
        order = std::move(value);
    }

    [[nodiscard]] const Order& get_order() const noexcept
    {
        return order;
    }

    void set_card_network(std::optional<std::vector<CardNetworkValue>> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardNetworkValue>>&
    get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_last_4(std::optional<std::vector<std::string>> value)
    {
        card_last_4 = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_card_last_4() const noexcept
    {
        return card_last_4;
    }

    void set_active_attempt_id(std::optional<std::vector<std::string>> value)
    {
        active_attempt_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>&
    get_active_attempt_id() const noexcept
    {
        return active_attempt_id;
    }

    void set_card_issuer(std::optional<std::vector<std::string>> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_routing_approach(std::optional<std::vector<RoutingApproachValue>> value)
    {
        routing_approach = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<RoutingApproachValue>>&
    get_routing_approach() const noexcept
    {
        return routing_approach;
    }

    void set_refunds_status(std::optional<std::vector<std::string>> value)
    {
        refunds_status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_refunds_status() const noexcept
    {
        return refunds_status;
    }

    void set_dispute_status(std::optional<std::vector<std::string>> value)
    {
        dispute_status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_dispute_status() const noexcept
    {
        return dispute_status;
    }

    void set_client_source(std::optional<std::vector<std::string>> value)
    {
        client_source = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_client_source() const noexcept
    {
        return client_source;
    }

    void set_client_version(std::optional<std::vector<std::string>> value)
    {
        client_version = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_client_version() const noexcept
    {
        return client_version;
    }

    void set_first_attempt(std::optional<std::vector<bool>> value)
    {
        first_attempt = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<bool>>& get_first_attempt() const noexcept
    {
        return first_attempt;
    }

    void set_merchant_order_reference_id(std::optional<std::string> value)
    {
        merchant_order_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_order_reference_id() const noexcept
    {
        return merchant_order_reference_id;
    }

    void set_card_discovery(std::optional<std::vector<CardDiscoveryValue>> value)
    {
        card_discovery = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardDiscoveryValue>>&
    get_card_discovery() const noexcept
    {
        return card_discovery;
    }

    void set_customer_email(std::optional<EmailValue> value)
    {
        customer_email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_customer_email() const noexcept
    {
        return customer_email;
    }

    std::optional<std::string> query{};
    std::optional<PaymentIdValue> payment_id{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<std::vector<ConnectorValue>> connector{};
    std::optional<std::vector<CurrencyValue>> currency{};
    std::optional<std::vector<IntentStatusValue>> status{};
    std::optional<std::vector<PaymentMethodValue>> payment_method{};
    std::optional<std::vector<PaymentMethodTypeValue>> payment_method_type{};
    std::optional<std::vector<AuthenticationTypeValue>> authentication_type{};
    std::optional<std::vector<MerchantConnectorAccountIdValue>> merchant_connector_id{};
    Order order{};
    std::optional<std::vector<CardNetworkValue>> card_network{};
    std::optional<std::vector<std::string>> card_last_4{};
    std::optional<std::vector<std::string>> active_attempt_id{};
    std::optional<std::vector<std::string>> card_issuer{};
    std::optional<std::vector<RoutingApproachValue>> routing_approach{};
    std::optional<std::vector<std::string>> refunds_status{};
    std::optional<std::vector<std::string>> dispute_status{};
    std::optional<std::vector<std::string>> client_source{};
    std::optional<std::vector<std::string>> client_version{};
    std::optional<std::vector<bool>> first_attempt{};
    std::optional<std::string> merchant_order_reference_id{};
    std::optional<std::vector<CardDiscoveryValue>> card_discovery{};
    std::optional<EmailValue> customer_email{};
    PageOffsetValue offset{};
    PageSizeValue limit{};
    std::optional<AmountFilter> amount_filter{};
    std::optional<TimeRangeValue> time_range{};
};

class PaymentListResponse
{
public:
    void set_count(std::size_t value)
    {
        count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_count() const noexcept
    {
        return count;
    }

    void set_total_count(std::int64_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_total_count() const noexcept
    {
        return total_count;
    }

    void set_data(std::vector<PaymentsListResponseItem> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentsListResponseItem>& get_data() const noexcept
    {
        return data;
    }

    std::size_t count{};
    std::int64_t total_count{};
    std::vector<PaymentsListResponseItem> data{};
};

class PaymentsCancelPostCaptureRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    void set_payment_method_data(std::optional<PaymentMethodData> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodData>& get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    PaymentIdValue payment_id{};
    std::optional<std::string> cancellation_reason{};
    std::optional<PaymentMethodData> payment_method_data{};
};

class PaymentsCancelRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    void set_merchant_connector_details(std::optional<MerchantConnectorDetailsWrapValue> value)
    {
        merchant_connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorDetailsWrapValue>&
    get_merchant_connector_details() const noexcept
    {
        return merchant_connector_details;
    }

    void set_all_keys_required(std::optional<bool> value)
    {
        all_keys_required = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_all_keys_required() const noexcept
    {
        return all_keys_required;
    }

    void set_payment_method_data(std::optional<PaymentMethodData> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodData>& get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    PaymentIdValue payment_id{};
    std::optional<std::string> cancellation_reason{};
    std::optional<MerchantConnectorDetailsWrapValue> merchant_connector_details{};
    std::optional<bool> all_keys_required{};
    std::optional<PaymentMethodData> payment_method_data{};
};

class PaymentsCaptureRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_id(std::optional<MerchantIdValue> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_amount_to_capture(std::optional<MinorUnitValue> value)
    {
        amount_to_capture = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_to_capture() const noexcept
    {
        return amount_to_capture;
    }

    void set_refund_uncaptured_amount(std::optional<bool> value)
    {
        refund_uncaptured_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_refund_uncaptured_amount() const noexcept
    {
        return refund_uncaptured_amount;
    }

    void set_statement_descriptor_suffix(std::optional<std::string> value)
    {
        statement_descriptor_suffix = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_statement_descriptor_suffix() const noexcept
    {
        return statement_descriptor_suffix;
    }

    void set_statement_descriptor_prefix(std::optional<std::string> value)
    {
        statement_descriptor_prefix = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_statement_descriptor_prefix() const noexcept
    {
        return statement_descriptor_prefix;
    }

    void set_merchant_connector_details(std::optional<MerchantConnectorDetailsWrapValue> value)
    {
        merchant_connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorDetailsWrapValue>&
    get_merchant_connector_details() const noexcept
    {
        return merchant_connector_details;
    }

    void set_all_keys_required(std::optional<bool> value)
    {
        all_keys_required = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_all_keys_required() const noexcept
    {
        return all_keys_required;
    }

    void set_payment_method_data(std::optional<PaymentMethodData> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodData>& get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_feature_metadata(std::optional<CaptureFeatureMetadataValue> value)
    {
        feature_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureFeatureMetadataValue>&
    get_feature_metadata() const noexcept
    {
        return feature_metadata;
    }

    PaymentIdValue payment_id{};
    std::optional<MerchantIdValue> merchant_id{};
    std::optional<MinorUnitValue> amount_to_capture{};
    std::optional<bool> refund_uncaptured_amount{};
    std::optional<std::string> statement_descriptor_suffix{};
    std::optional<std::string> statement_descriptor_prefix{};
    std::optional<MerchantConnectorDetailsWrapValue> merchant_connector_details{};
    std::optional<bool> all_keys_required{};
    std::optional<PaymentMethodData> payment_method_data{};
    std::optional<CaptureFeatureMetadataValue> feature_metadata{};
};

class PaymentsCompleteAuthorizeRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_threeds_method_comp_ind(std::optional<ThreeDsCompletionIndicator> value)
    {
        threeds_method_comp_ind = std::move(value);
    }

    [[nodiscard]] const std::optional<ThreeDsCompletionIndicator>&
    get_threeds_method_comp_ind() const noexcept
    {
        return threeds_method_comp_ind;
    }

    PaymentIdValue payment_id{};
    std::optional<Address> shipping{};
    std::optional<SecretValue> client_secret{};
    std::optional<ThreeDsCompletionIndicator> threeds_method_comp_ind{};
};

class PaymentsCreateIntentRequest
{
public:
    void set_amount_details(AmountDetails value)
    {
        amount_details = std::move(value);
    }

    [[nodiscard]] const AmountDetails& get_amount_details() const noexcept
    {
        return amount_details;
    }

    void set_merchant_reference_id(std::optional<PaymentReferenceIdValue> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentReferenceIdValue>&
    get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_routing_algorithm_id(std::optional<RoutingIdValue> value)
    {
        routing_algorithm_id = std::move(value);
    }

    [[nodiscard]] const std::optional<RoutingIdValue>& get_routing_algorithm_id() const noexcept
    {
        return routing_algorithm_id;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_billing(std::optional<Address> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_billing() const noexcept
    {
        return billing;
    }

    void set_customer_details(std::optional<CustomerDetails> value)
    {
        customer_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDetails>& get_customer_details() const noexcept
    {
        return customer_details;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_customer_id(std::optional<GlobalCustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalCustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_customer_present(std::optional<PresenceOfCustomerDuringPaymentValue> value)
    {
        customer_present = std::move(value);
    }

    [[nodiscard]] const std::optional<PresenceOfCustomerDuringPaymentValue>&
    get_customer_present() const noexcept
    {
        return customer_present;
    }

    void set_description(std::optional<DescriptionValue> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<DescriptionValue>& get_description() const noexcept
    {
        return description;
    }

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_apply_mit_exemption(std::optional<MitExemptionRequestValue> value)
    {
        apply_mit_exemption = std::move(value);
    }

    [[nodiscard]] const std::optional<MitExemptionRequestValue>&
    get_apply_mit_exemption() const noexcept
    {
        return apply_mit_exemption;
    }

    void set_statement_descriptor(std::optional<StatementDescriptorValue> value)
    {
        statement_descriptor = std::move(value);
    }

    [[nodiscard]] const std::optional<StatementDescriptorValue>&
    get_statement_descriptor() const noexcept
    {
        return statement_descriptor;
    }

    AmountDetails amount_details{};
    std::optional<PaymentReferenceIdValue> merchant_reference_id{};
    std::optional<RoutingIdValue> routing_algorithm_id{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<Address> billing{};
    std::optional<CustomerDetails> customer_details{};
    std::optional<Address> shipping{};
    std::optional<GlobalCustomerIdValue> customer_id{};
    std::optional<PresenceOfCustomerDuringPaymentValue> customer_present{};
    std::optional<DescriptionValue> description{};
    std::optional<UrlValue> return_url{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<MitExemptionRequestValue> apply_mit_exemption{};
    std::optional<StatementDescriptorValue> statement_descriptor{};
};

class PaymentsDynamicTaxCalculationRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_shipping(Address value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const Address& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_payment_method_type(PaymentMethodTypeValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodTypeValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_session_id(std::optional<std::string> value)
    {
        session_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_session_id() const noexcept
    {
        return session_id;
    }

    PaymentIdValue payment_id{};
    Address shipping{};
    std::optional<SecretValue> client_secret{};
    PaymentMethodTypeValue payment_method_type{};
    std::optional<std::string> session_id{};
};

class PaymentsEligibilityResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_sdk_next_action(SdkNextAction value)
    {
        sdk_next_action = std::move(value);
    }

    [[nodiscard]] const SdkNextAction& get_sdk_next_action() const noexcept
    {
        return sdk_next_action;
    }

    void set_surcharge_details(std::optional<SurchargeDetailsResponseValue> value)
    {
        surcharge_details = std::move(value);
    }

    [[nodiscard]] const std::optional<SurchargeDetailsResponseValue>&
    get_surcharge_details() const noexcept
    {
        return surcharge_details;
    }

    void set_amount_details(std::optional<EligibilityAmountDetails> value)
    {
        amount_details = std::move(value);
    }

    [[nodiscard]] const std::optional<EligibilityAmountDetails>& get_amount_details() const noexcept
    {
        return amount_details;
    }

    void set_offer_details(std::optional<EligibilityOfferDetails> value)
    {
        offer_details = std::move(value);
    }

    [[nodiscard]] const std::optional<EligibilityOfferDetails>& get_offer_details() const noexcept
    {
        return offer_details;
    }

    PaymentIdValue payment_id{};
    SdkNextAction sdk_next_action{};
    std::optional<SurchargeDetailsResponseValue> surcharge_details{};
    std::optional<EligibilityAmountDetails> amount_details{};
    std::optional<EligibilityOfferDetails> offer_details{};
};

class PaymentsIncrementalAuthorizationRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_reason(std::optional<std::string> value)
    {
        reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_reason() const noexcept
    {
        return reason;
    }

    void set_payment_method_data(std::optional<PaymentMethodData> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodData>& get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    PaymentIdValue payment_id{};
    MinorUnitValue amount{};
    std::optional<std::string> reason{};
    std::optional<PaymentMethodData> payment_method_data{};
};

class PaymentsIntentResponse
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_status(IntentStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount_details(AmountDetailsResponse value)
    {
        amount_details = std::move(value);
    }

    [[nodiscard]] const AmountDetailsResponse& get_amount_details() const noexcept
    {
        return amount_details;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_merchant_reference_id(std::optional<PaymentReferenceIdValue> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentReferenceIdValue>&
    get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_routing_algorithm_id(std::optional<RoutingIdValue> value)
    {
        routing_algorithm_id = std::move(value);
    }

    [[nodiscard]] const std::optional<RoutingIdValue>& get_routing_algorithm_id() const noexcept
    {
        return routing_algorithm_id;
    }

    void set_capture_method(CaptureMethodValue value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const CaptureMethodValue& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_billing(std::optional<Address> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_billing() const noexcept
    {
        return billing;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_customer_id(std::optional<GlobalCustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalCustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_customer_present(PresenceOfCustomerDuringPaymentValue value)
    {
        customer_present = std::move(value);
    }

    [[nodiscard]] const PresenceOfCustomerDuringPaymentValue& get_customer_present() const noexcept
    {
        return customer_present;
    }

    void set_description(std::optional<DescriptionValue> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<DescriptionValue>& get_description() const noexcept
    {
        return description;
    }

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_setup_future_usage(FutureUsageValue value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const FutureUsageValue& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_apply_mit_exemption(MitExemptionRequestValue value)
    {
        apply_mit_exemption = std::move(value);
    }

    [[nodiscard]] const MitExemptionRequestValue& get_apply_mit_exemption() const noexcept
    {
        return apply_mit_exemption;
    }

    void set_statement_descriptor(std::optional<StatementDescriptorValue> value)
    {
        statement_descriptor = std::move(value);
    }

    [[nodiscard]] const std::optional<StatementDescriptorValue>&
    get_statement_descriptor() const noexcept
    {
        return statement_descriptor;
    }

    IntentStatusValue status{};
    AmountDetailsResponse amount_details{};
    std::optional<SecretValue> client_secret{};
    ProfileIdValue profile_id{};
    std::optional<PaymentReferenceIdValue> merchant_reference_id{};
    std::optional<RoutingIdValue> routing_algorithm_id{};
    CaptureMethodValue capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<Address> billing{};
    std::optional<Address> shipping{};
    std::optional<GlobalCustomerIdValue> customer_id{};
    PresenceOfCustomerDuringPaymentValue customer_present{};
    std::optional<DescriptionValue> description{};
    std::optional<UrlValue> return_url{};
    FutureUsageValue setup_future_usage{};
    MitExemptionRequestValue apply_mit_exemption{};
    std::optional<StatementDescriptorValue> statement_descriptor{};
    GlobalPaymentIdValue id{};
};

class PaymentsPostSessionTokensResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_next_action(std::optional<NextActionData> value)
    {
        next_action = std::move(value);
    }

    [[nodiscard]] const std::optional<NextActionData>& get_next_action() const noexcept
    {
        return next_action;
    }

    void set_status(IntentStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_status() const noexcept
    {
        return status;
    }

    PaymentIdValue payment_id{};
    std::optional<NextActionData> next_action{};
    IntentStatusValue status{};
};

class PaymentsUpdateIntentRequest
{
public:
    void set_amount_details(std::optional<AmountDetailsUpdate> value)
    {
        amount_details = std::move(value);
    }

    [[nodiscard]] const std::optional<AmountDetailsUpdate>& get_amount_details() const noexcept
    {
        return amount_details;
    }

    void set_routing_algorithm_id(std::optional<RoutingIdValue> value)
    {
        routing_algorithm_id = std::move(value);
    }

    [[nodiscard]] const std::optional<RoutingIdValue>& get_routing_algorithm_id() const noexcept
    {
        return routing_algorithm_id;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_billing(std::optional<Address> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_billing() const noexcept
    {
        return billing;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_customer_present(std::optional<PresenceOfCustomerDuringPaymentValue> value)
    {
        customer_present = std::move(value);
    }

    [[nodiscard]] const std::optional<PresenceOfCustomerDuringPaymentValue>&
    get_customer_present() const noexcept
    {
        return customer_present;
    }

    void set_description(std::optional<DescriptionValue> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<DescriptionValue>& get_description() const noexcept
    {
        return description;
    }

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_apply_mit_exemption(std::optional<MitExemptionRequestValue> value)
    {
        apply_mit_exemption = std::move(value);
    }

    [[nodiscard]] const std::optional<MitExemptionRequestValue>&
    get_apply_mit_exemption() const noexcept
    {
        return apply_mit_exemption;
    }

    void set_statement_descriptor(std::optional<StatementDescriptorValue> value)
    {
        statement_descriptor = std::move(value);
    }

    [[nodiscard]] const std::optional<StatementDescriptorValue>&
    get_statement_descriptor() const noexcept
    {
        return statement_descriptor;
    }

    std::optional<AmountDetailsUpdate> amount_details{};
    std::optional<RoutingIdValue> routing_algorithm_id{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<Address> billing{};
    std::optional<Address> shipping{};
    std::optional<PresenceOfCustomerDuringPaymentValue> customer_present{};
    std::optional<DescriptionValue> description{};
    std::optional<UrlValue> return_url{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<MitExemptionRequestValue> apply_mit_exemption{};
    std::optional<StatementDescriptorValue> statement_descriptor{};
};

class PlatformPaymentListConstraints
{
public:
    void set_payment_id(std::optional<PaymentIdValue> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIdValue>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_processor_merchant_id(std::optional<MerchantIdValue> value)
    {
        processor_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_processor_merchant_id() const noexcept
    {
        return processor_merchant_id;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_limit(PageSizeValue value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const PageSizeValue& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(PageOffsetValue value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const PageOffsetValue& get_offset() const noexcept
    {
        return offset;
    }

    void set_time_range(std::optional<TimeRangeValue> value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeRangeValue>& get_time_range() const noexcept
    {
        return time_range;
    }

    void set_start_amount(std::optional<std::int64_t> value)
    {
        start_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_start_amount() const noexcept
    {
        return start_amount;
    }

    void set_end_amount(std::optional<std::int64_t> value)
    {
        end_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_end_amount() const noexcept
    {
        return end_amount;
    }

    void set_connector(std::optional<std::vector<ConnectorValue>> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<ConnectorValue>>& get_connector() const noexcept
    {
        return connector;
    }

    void set_currency(std::optional<std::vector<CurrencyValue>> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CurrencyValue>>& get_currency() const noexcept
    {
        return currency;
    }

    void set_status(std::optional<std::vector<IntentStatusValue>> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<IntentStatusValue>>& get_status() const noexcept
    {
        return status;
    }

    void set_payment_method(std::optional<std::vector<PaymentMethodValue>> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentMethodValue>>&
    get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::optional<std::vector<PaymentMethodTypeValue>> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentMethodTypeValue>>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_authentication_type(std::optional<std::vector<AuthenticationTypeValue>> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<AuthenticationTypeValue>>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_merchant_connector_id(
        std::optional<std::vector<MerchantConnectorAccountIdValue>> value
    )
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<MerchantConnectorAccountIdValue>>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_card_network(std::optional<std::vector<CardNetworkValue>> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardNetworkValue>>&
    get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_discovery(std::optional<std::vector<CardDiscoveryValue>> value)
    {
        card_discovery = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardDiscoveryValue>>&
    get_card_discovery() const noexcept
    {
        return card_discovery;
    }

    void set_merchant_order_reference_id(std::optional<std::string> value)
    {
        merchant_order_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_order_reference_id() const noexcept
    {
        return merchant_order_reference_id;
    }

    void set_order(std::optional<Order> value)
    {
        order = std::move(value);
    }

    [[nodiscard]] const std::optional<Order>& get_order() const noexcept
    {
        return order;
    }

    std::optional<PaymentIdValue> payment_id{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<std::vector<ConnectorValue>> connector{};
    std::optional<std::vector<CurrencyValue>> currency{};
    std::optional<std::vector<IntentStatusValue>> status{};
    std::optional<std::vector<PaymentMethodValue>> payment_method{};
    std::optional<std::vector<PaymentMethodTypeValue>> payment_method_type{};
    std::optional<std::vector<AuthenticationTypeValue>> authentication_type{};
    std::optional<std::vector<MerchantConnectorAccountIdValue>> merchant_connector_id{};
    std::optional<std::vector<CardNetworkValue>> card_network{};
    std::optional<std::vector<CardDiscoveryValue>> card_discovery{};
    std::optional<std::string> merchant_order_reference_id{};
    std::optional<Order> order{};
    PageOffsetValue offset{};
    PageSizeValue limit{};
    std::optional<TimeRangeValue> time_range{};
    std::optional<std::int64_t> end_amount{};
    std::optional<std::int64_t> start_amount{};
};

class PlatformPaymentListResponse
{
public:
    void set_count(std::size_t value)
    {
        count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_count() const noexcept
    {
        return count;
    }

    void set_total_count(std::int64_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_total_count() const noexcept
    {
        return total_count;
    }

    void set_data(std::vector<PlatformPaymentListItem> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<PlatformPaymentListItem>& get_data() const noexcept
    {
        return data;
    }

    std::size_t count{};
    std::int64_t total_count{};
    std::vector<PlatformPaymentListItem> data{};
};

class ProxyPaymentsRequest
{
public:
    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_amount(AmountDetails value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const AmountDetails& get_amount() const noexcept
    {
        return amount;
    }

    void set_recurring_details(ProcessorPaymentTokenValue value)
    {
        recurring_details = std::move(value);
    }

    [[nodiscard]] const ProcessorPaymentTokenValue& get_recurring_details() const noexcept
    {
        return recurring_details;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_browser_info(std::optional<BrowserInformation> value)
    {
        browser_info = std::move(value);
    }

    [[nodiscard]] const std::optional<BrowserInformation>& get_browser_info() const noexcept
    {
        return browser_info;
    }

    void set_connector(std::string value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector() const noexcept
    {
        return connector;
    }

    void set_merchant_connector_id(MerchantConnectorAccountIdValue value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const MerchantConnectorAccountIdValue& get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    std::optional<UrlValue> return_url{};
    AmountDetails amount{};
    ProcessorPaymentTokenValue recurring_details{};
    std::optional<Address> shipping{};
    std::optional<BrowserInformation> browser_info{};
    std::string connector{};
    MerchantConnectorAccountIdValue merchant_connector_id{};
};

class RecoveryPaymentListResponse
{
public:
    void set_count(std::size_t value)
    {
        count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_count() const noexcept
    {
        return count;
    }

    void set_total_count(std::int64_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_total_count() const noexcept
    {
        return total_count;
    }

    void set_data(std::vector<RecoveryPaymentsListResponseItem> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<RecoveryPaymentsListResponseItem>& get_data() const noexcept
    {
        return data;
    }

    std::size_t count{};
    std::int64_t total_count{};
    std::vector<RecoveryPaymentsListResponseItem> data{};
};

class RecoveryPaymentsCreate
{
public:
    void set_amount_details(AmountDetails value)
    {
        amount_details = std::move(value);
    }

    [[nodiscard]] const AmountDetails& get_amount_details() const noexcept
    {
        return amount_details;
    }

    void set_merchant_reference_id(PaymentReferenceIdValue value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const PaymentReferenceIdValue& get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_error(std::optional<ErrorDetails> value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::optional<ErrorDetails>& get_error() const noexcept
    {
        return error;
    }

    void set_billing_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        billing_merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_billing_merchant_connector_id() const noexcept
    {
        return billing_merchant_connector_id;
    }

    void set_payment_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        payment_merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_payment_merchant_connector_id() const noexcept
    {
        return payment_merchant_connector_id;
    }

    void set_merchant_reference_billing_connector_id(std::optional<std::string> value)
    {
        merchant_reference_billing_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_merchant_reference_billing_connector_id() const noexcept
    {
        return merchant_reference_billing_connector_id;
    }

    void set_merchant_reference_payment_connector_id(std::optional<std::string> value)
    {
        merchant_reference_payment_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_merchant_reference_payment_connector_id() const noexcept
    {
        return merchant_reference_payment_connector_id;
    }

    void set_connector(std::optional<RecoveryConnectorValue> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<RecoveryConnectorValue>& get_connector() const noexcept
    {
        return connector;
    }

    void set_transaction_status(RecoveryTransactionStatusValue value)
    {
        transaction_status = std::move(value);
    }

    [[nodiscard]] const RecoveryTransactionStatusValue& get_transaction_status() const noexcept
    {
        return transaction_status;
    }

    void set_amount_captured(std::optional<MinorUnitValue> value)
    {
        amount_captured = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_captured() const noexcept
    {
        return amount_captured;
    }

    void set_mit_category(std::optional<MitCategoryValue> value)
    {
        mit_category = std::move(value);
    }

    [[nodiscard]] const std::optional<MitCategoryValue>& get_mit_category() const noexcept
    {
        return mit_category;
    }

    void set_customer_present(std::optional<PresenceOfCustomerDuringPaymentValue> value)
    {
        customer_present = std::move(value);
    }

    [[nodiscard]] const std::optional<PresenceOfCustomerDuringPaymentValue>&
    get_customer_present() const noexcept
    {
        return customer_present;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_billing(std::optional<Address> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_billing() const noexcept
    {
        return billing;
    }

    void set_customer_details(std::optional<CustomerDetails> value)
    {
        customer_details = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDetails>& get_customer_details() const noexcept
    {
        return customer_details;
    }

    void set_payment_method_type(PaymentMethodValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_sub_type(PaymentMethodTypeValue value)
    {
        payment_method_sub_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodTypeValue& get_payment_method_sub_type() const noexcept
    {
        return payment_method_sub_type;
    }

    void set_transaction_created_at(PrimitiveDateTimeValue value)
    {
        transaction_created_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_transaction_created_at() const noexcept
    {
        return transaction_created_at;
    }

    void set_connector_customer_id(SecretValue value)
    {
        connector_customer_id = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_connector_customer_id() const noexcept
    {
        return connector_customer_id;
    }

    void set_billing_started_at(PrimitiveDateTimeValue value)
    {
        billing_started_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_billing_started_at() const noexcept
    {
        return billing_started_at;
    }

    void set_connector_transaction_id(std::string value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_payment_method_data(std::optional<CustomRecoveryPaymentMethodData> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomRecoveryPaymentMethodData>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_enable_partial_authorization(std::optional<EnablePartialAuthorizationBoolValue> value)
    {
        enable_partial_authorization = std::move(value);
    }

    [[nodiscard]] const std::optional<EnablePartialAuthorizationBoolValue>&
    get_enable_partial_authorization() const noexcept
    {
        return enable_partial_authorization;
    }

    void set_metadata(std::optional<SecretSerdeValueValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    AmountDetails amount_details{};
    PaymentReferenceIdValue merchant_reference_id{};
    std::optional<ErrorDetails> error{};
    std::optional<MerchantConnectorAccountIdValue> billing_merchant_connector_id{};
    std::optional<MerchantConnectorAccountIdValue> payment_merchant_connector_id{};
    std::optional<std::string> merchant_reference_billing_connector_id{};
    std::optional<std::string> merchant_reference_payment_connector_id{};
    std::optional<RecoveryConnectorValue> connector{};
    RecoveryTransactionStatusValue transaction_status{};
    std::optional<MinorUnitValue> amount_captured{};
    std::optional<MitCategoryValue> mit_category{};
    std::optional<PresenceOfCustomerDuringPaymentValue> customer_present{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<Address> billing{};
    std::optional<CustomerDetails> customer_details{};
    PaymentMethodValue payment_method_type{};
    PaymentMethodTypeValue payment_method_sub_type{};
    PrimitiveDateTimeValue transaction_created_at{};
    SecretValue connector_customer_id{};
    PrimitiveDateTimeValue billing_started_at{};
    std::string connector_transaction_id{};
    std::optional<CustomRecoveryPaymentMethodData> payment_method_data{};
    std::optional<EnablePartialAuthorizationBoolValue> enable_partial_authorization{};
    std::optional<SecretSerdeValueValue> metadata{};
};

class RevenueRecoveryGetIntentResponse
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_status(RecoveryStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const RecoveryStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_next_retry(std::optional<RecoveryNextRetryValue> value)
    {
        next_retry = std::move(value);
    }

    [[nodiscard]] const std::optional<RecoveryNextRetryValue>& get_next_retry() const noexcept
    {
        return next_retry;
    }

    void set_amount_details(AmountDetailsResponse value)
    {
        amount_details = std::move(value);
    }

    [[nodiscard]] const AmountDetailsResponse& get_amount_details() const noexcept
    {
        return amount_details;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_merchant_reference_id(std::optional<PaymentReferenceIdValue> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentReferenceIdValue>&
    get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_routing_algorithm_id(std::optional<RoutingIdValue> value)
    {
        routing_algorithm_id = std::move(value);
    }

    [[nodiscard]] const std::optional<RoutingIdValue>& get_routing_algorithm_id() const noexcept
    {
        return routing_algorithm_id;
    }

    void set_capture_method(CaptureMethodValue value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const CaptureMethodValue& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_billing(std::optional<Address> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_billing() const noexcept
    {
        return billing;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_customer_id(std::optional<GlobalCustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalCustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_customer_present(PresenceOfCustomerDuringPaymentValue value)
    {
        customer_present = std::move(value);
    }

    [[nodiscard]] const PresenceOfCustomerDuringPaymentValue& get_customer_present() const noexcept
    {
        return customer_present;
    }

    void set_description(std::optional<DescriptionValue> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<DescriptionValue>& get_description() const noexcept
    {
        return description;
    }

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_setup_future_usage(FutureUsageValue value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const FutureUsageValue& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_apply_mit_exemption(MitExemptionRequestValue value)
    {
        apply_mit_exemption = std::move(value);
    }

    [[nodiscard]] const MitExemptionRequestValue& get_apply_mit_exemption() const noexcept
    {
        return apply_mit_exemption;
    }

    void set_statement_descriptor(std::optional<StatementDescriptorValue> value)
    {
        statement_descriptor = std::move(value);
    }

    [[nodiscard]] const std::optional<StatementDescriptorValue>&
    get_statement_descriptor() const noexcept
    {
        return statement_descriptor;
    }

    RecoveryStatusValue status{};
    std::optional<RecoveryNextRetryValue> next_retry{};
    AmountDetailsResponse amount_details{};
    std::optional<SecretValue> client_secret{};
    ProfileIdValue profile_id{};
    std::optional<PaymentReferenceIdValue> merchant_reference_id{};
    std::optional<RoutingIdValue> routing_algorithm_id{};
    CaptureMethodValue capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<Address> billing{};
    std::optional<Address> shipping{};
    std::optional<GlobalCustomerIdValue> customer_id{};
    PresenceOfCustomerDuringPaymentValue customer_present{};
    std::optional<DescriptionValue> description{};
    std::optional<UrlValue> return_url{};
    FutureUsageValue setup_future_usage{};
    MitExemptionRequestValue apply_mit_exemption{};
    std::optional<StatementDescriptorValue> statement_descriptor{};
    GlobalPaymentIdValue id{};
};

class SecurePaymentLinkDetails
{
public:
    void set_enabled_saved_payment_method(bool value)
    {
        enabled_saved_payment_method = std::move(value);
    }

    [[nodiscard]] const bool& get_enabled_saved_payment_method() const noexcept
    {
        return enabled_saved_payment_method;
    }

    void set_hide_card_nickname_field(bool value)
    {
        hide_card_nickname_field = std::move(value);
    }

    [[nodiscard]] const bool& get_hide_card_nickname_field() const noexcept
    {
        return hide_card_nickname_field;
    }

    void set_show_card_form_by_default(bool value)
    {
        show_card_form_by_default = std::move(value);
    }

    [[nodiscard]] const bool& get_show_card_form_by_default() const noexcept
    {
        return show_card_form_by_default;
    }

    void set_payment_link_details(PaymentLinkDetails value)
    {
        payment_link_details = std::move(value);
    }

    [[nodiscard]] const PaymentLinkDetails& get_payment_link_details() const noexcept
    {
        return payment_link_details;
    }

    void set_payment_button_text(std::optional<std::string> value)
    {
        payment_button_text = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_button_text() const noexcept
    {
        return payment_button_text;
    }

    void set_skip_status_screen(std::optional<bool> value)
    {
        skip_status_screen = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_skip_status_screen() const noexcept
    {
        return skip_status_screen;
    }

    void set_custom_message_for_card_terms(std::optional<std::string> value)
    {
        custom_message_for_card_terms = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_custom_message_for_card_terms() const noexcept
    {
        return custom_message_for_card_terms;
    }

    void set_custom_message_for_payment_method_types(std::optional<PaymentMethodsConfigValue> value)
    {
        custom_message_for_payment_method_types = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodsConfigValue>&
    get_custom_message_for_payment_method_types() const noexcept
    {
        return custom_message_for_payment_method_types;
    }

    void set_payment_button_colour(std::optional<std::string> value)
    {
        payment_button_colour = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_button_colour() const noexcept
    {
        return payment_button_colour;
    }

    void set_payment_button_text_colour(std::optional<std::string> value)
    {
        payment_button_text_colour = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_button_text_colour() const noexcept
    {
        return payment_button_text_colour;
    }

    void set_background_colour(std::optional<std::string> value)
    {
        background_colour = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_background_colour() const noexcept
    {
        return background_colour;
    }

    void set_sdk_ui_rules(
        std::optional<std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>
            value
    )
    {
        sdk_ui_rules = std::move(value);
    }

    [[nodiscard]] const std::optional<
        std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>&
    get_sdk_ui_rules() const noexcept
    {
        return sdk_ui_rules;
    }

    void set_enable_button_only_on_form_ready(bool value)
    {
        enable_button_only_on_form_ready = std::move(value);
    }

    [[nodiscard]] const bool& get_enable_button_only_on_form_ready() const noexcept
    {
        return enable_button_only_on_form_ready;
    }

    void set_payment_form_header_text(std::optional<std::string> value)
    {
        payment_form_header_text = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_form_header_text() const noexcept
    {
        return payment_form_header_text;
    }

    void set_payment_form_label_type(std::optional<PaymentLinkSdkLabelTypeValue> value)
    {
        payment_form_label_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkSdkLabelTypeValue>&
    get_payment_form_label_type() const noexcept
    {
        return payment_form_label_type;
    }

    void set_show_card_terms(std::optional<PaymentLinkShowSdkTermsValue> value)
    {
        show_card_terms = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkShowSdkTermsValue>&
    get_show_card_terms() const noexcept
    {
        return show_card_terms;
    }

    void set_color_icon_card_cvc_error(std::optional<std::string> value)
    {
        color_icon_card_cvc_error = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_color_icon_card_cvc_error() const noexcept
    {
        return color_icon_card_cvc_error;
    }

    void set_payment_methods_separator_text(std::optional<std::string> value)
    {
        payment_methods_separator_text = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_payment_methods_separator_text() const noexcept
    {
        return payment_methods_separator_text;
    }

    bool enabled_saved_payment_method{};
    bool hide_card_nickname_field{};
    bool show_card_form_by_default{};
    PaymentLinkDetails payment_link_details{};
    std::optional<std::string> payment_button_text{};
    std::optional<bool> skip_status_screen{};
    std::optional<std::string> custom_message_for_card_terms{};
    std::optional<PaymentMethodsConfigValue> custom_message_for_payment_method_types{};
    std::optional<std::string> payment_button_colour{};
    std::optional<std::string> payment_button_text_colour{};
    std::optional<std::string> background_colour{};
    std::optional<std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>
        sdk_ui_rules{};
    bool enable_button_only_on_form_ready{};
    std::optional<std::string> payment_form_header_text{};
    std::optional<PaymentLinkSdkLabelTypeValue> payment_form_label_type{};
    std::optional<PaymentLinkShowSdkTermsValue> show_card_terms{};
    std::optional<std::string> color_icon_card_cvc_error{};
    std::optional<std::string> payment_methods_separator_text{};
};

class VerifyRequest
{
public:
    void set_merchant_id(std::optional<std::string> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_name(std::optional<SecretValue> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_name() const noexcept
    {
        return name;
    }

    void set_phone(std::optional<SecretValue> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_phone() const noexcept
    {
        return phone;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_payment_method(std::optional<PaymentMethodValue> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_data(std::optional<PaymentMethodData> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodData>& get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    void set_mandate_data(std::optional<MandateData> value)
    {
        mandate_data = std::move(value);
    }

    [[nodiscard]] const std::optional<MandateData>& get_mandate_data() const noexcept
    {
        return mandate_data;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_off_session(std::optional<bool> value)
    {
        off_session = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_off_session() const noexcept
    {
        return off_session;
    }

    void set_client_secret(std::optional<std::string> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_merchant_connector_details(std::optional<MerchantConnectorDetailsWrapValue> value)
    {
        merchant_connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorDetailsWrapValue>&
    get_merchant_connector_details() const noexcept
    {
        return merchant_connector_details;
    }

    std::optional<std::string> merchant_id{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<EmailValue> email{};
    std::optional<SecretValue> name{};
    std::optional<SecretValue> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<PaymentMethodValue> payment_method{};
    std::optional<PaymentMethodData> payment_method_data{};
    std::optional<std::string> payment_token{};
    std::optional<MandateData> mandate_data{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<bool> off_session{};
    std::optional<std::string> client_secret{};
    std::optional<MerchantConnectorDetailsWrapValue> merchant_connector_details{};
};

class VerifyResponse
{
public:
    void set_verify_id(std::optional<PaymentIdValue> value)
    {
        verify_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIdValue>& get_verify_id() const noexcept
    {
        return verify_id;
    }

    void set_merchant_id(std::optional<MerchantIdValue> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_name(std::optional<SecretValue> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_name() const noexcept
    {
        return name;
    }

    void set_phone(std::optional<SecretValue> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_phone() const noexcept
    {
        return phone;
    }

    void set_mandate_id(std::optional<std::string> value)
    {
        mandate_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_mandate_id() const noexcept
    {
        return mandate_id;
    }

    void set_payment_method(std::optional<PaymentMethodValue> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_data(std::optional<PaymentMethodDataResponse> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodDataResponse>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    std::optional<PaymentIdValue> verify_id{};
    std::optional<MerchantIdValue> merchant_id{};
    std::optional<SecretValue> client_secret{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<EmailValue> email{};
    std::optional<SecretValue> name{};
    std::optional<SecretValue> phone{};
    std::optional<std::string> mandate_id{};
    std::optional<PaymentMethodValue> payment_method{};
    std::optional<PaymentMethodDataResponse> payment_method_data{};
    std::optional<std::string> payment_token{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
};

class ExternalVaultProxyPaymentsRequest
{
public:
    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_payment_method_data(ProxyPaymentMethodDataRequest value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const ProxyPaymentMethodDataRequest& get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_payment_method_type(PaymentMethodValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(PaymentMethodTypeValue value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const PaymentMethodTypeValue& get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_customer_acceptance(std::optional<CustomerAcceptanceValue> value)
    {
        customer_acceptance = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAcceptanceValue>&
    get_customer_acceptance() const noexcept
    {
        return customer_acceptance;
    }

    void set_browser_info(std::optional<BrowserInformation> value)
    {
        browser_info = std::move(value);
    }

    [[nodiscard]] const std::optional<BrowserInformation>& get_browser_info() const noexcept
    {
        return browser_info;
    }

    void set_payment_method_id(std::optional<GlobalPaymentMethodIdValue> value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalPaymentMethodIdValue>&
    get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    void set_merchant_connector_details(std::optional<MerchantConnectorAuthDetailsValue> value)
    {
        merchant_connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAuthDetailsValue>&
    get_merchant_connector_details() const noexcept
    {
        return merchant_connector_details;
    }

    void set_return_raw_connector_response(std::optional<bool> value)
    {
        return_raw_connector_response = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_return_raw_connector_response() const noexcept
    {
        return return_raw_connector_response;
    }

    std::optional<UrlValue> return_url{};
    ProxyPaymentMethodDataRequest payment_method_data{};
    PaymentMethodValue payment_method_type{};
    PaymentMethodTypeValue payment_method_subtype{};
    std::optional<Address> shipping{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};
    std::optional<BrowserInformation> browser_info{};
    std::optional<GlobalPaymentMethodIdValue> payment_method_id{};
    std::optional<std::string> payment_token{};
    std::optional<MerchantConnectorAuthDetailsValue> merchant_connector_details{};
    std::optional<bool> return_raw_connector_response{};
};

class PaymentAttemptResponse
{
public:
    void set_attempt_id(std::string value)
    {
        attempt_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_attempt_id() const noexcept
    {
        return attempt_id;
    }

    void set_status(AttemptStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const AttemptStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_currency(std::optional<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_payment_method(std::optional<PaymentMethodValue> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_connector_transaction_id(std::optional<std::string> value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_created_at(PrimitiveDateTimeValue value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_modified_at(PrimitiveDateTimeValue value)
    {
        modified_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_modified_at() const noexcept
    {
        return modified_at;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    void set_mandate_id(std::optional<std::string> value)
    {
        mandate_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_mandate_id() const noexcept
    {
        return mandate_id;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    void set_connector_metadata(std::optional<serde::Value> value)
    {
        connector_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_connector_metadata() const noexcept
    {
        return connector_metadata;
    }

    void set_payment_experience(std::optional<PaymentExperienceValue> value)
    {
        payment_experience = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentExperienceValue>&
    get_payment_experience() const noexcept
    {
        return payment_experience;
    }

    void set_payment_method_type(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_reference_id(std::optional<std::string> value)
    {
        reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_reference_id() const noexcept
    {
        return reference_id;
    }

    void set_unified_code(std::optional<std::string> value)
    {
        unified_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unified_code() const noexcept
    {
        return unified_code;
    }

    void set_unified_message(std::optional<std::string> value)
    {
        unified_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unified_message() const noexcept
    {
        return unified_message;
    }

    void set_client_source(std::optional<std::string> value)
    {
        client_source = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_source() const noexcept
    {
        return client_source;
    }

    void set_client_version(std::optional<std::string> value)
    {
        client_version = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_version() const noexcept
    {
        return client_version;
    }

    void set_error_details(std::optional<PaymentErrorDetails> value)
    {
        error_details = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentErrorDetails>& get_error_details() const noexcept
    {
        return error_details;
    }

    std::string attempt_id{};
    AttemptStatusValue status{};
    MinorUnitValue amount{};
    std::optional<MinorUnitValue> order_tax_amount{};
    std::optional<CurrencyValue> currency{};
    std::optional<std::string> connector{};
    std::optional<std::string> error_message{};
    std::optional<PaymentMethodValue> payment_method{};
    std::optional<std::string> connector_transaction_id{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    PrimitiveDateTimeValue modified_at{};
    std::optional<std::string> cancellation_reason{};
    std::optional<std::string> mandate_id{};
    std::optional<std::string> error_code{};
    std::optional<std::string> payment_token{};
    std::optional<serde::Value> connector_metadata{};
    std::optional<PaymentExperienceValue> payment_experience{};
    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<std::string> reference_id{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<std::string> client_source{};
    std::optional<std::string> client_version{};
    std::optional<PaymentErrorDetails> error_details{};
    PrimitiveDateTimeValue created_at{};
};

class PaymentsAttemptRecordRequest
{
public:
    void set_amount_details(PaymentAttemptAmountDetails value)
    {
        amount_details = std::move(value);
    }

    [[nodiscard]] const PaymentAttemptAmountDetails& get_amount_details() const noexcept
    {
        return amount_details;
    }

    void set_status(AttemptStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const AttemptStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_billing(std::optional<Address> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_billing() const noexcept
    {
        return billing;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_error(std::optional<RecordAttemptErrorDetails> value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::optional<RecordAttemptErrorDetails>& get_error() const noexcept
    {
        return error;
    }

    void set_description(std::optional<DescriptionValue> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<DescriptionValue>& get_description() const noexcept
    {
        return description;
    }

    void set_connector_transaction_id(std::optional<ConnectorTransactionIdValue> value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ConnectorTransactionIdValue>&
    get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_payment_method_type(PaymentMethodValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_connector_details(RecoveryConnectorDetailsValue value)
    {
        connector_details = std::move(value);
    }

    [[nodiscard]] const RecoveryConnectorDetailsValue& get_connector_details() const noexcept
    {
        return connector_details;
    }

    void set_payment_method_subtype(PaymentMethodTypeValue value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const PaymentMethodTypeValue& get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_payment_method_data(std::optional<RecordAttemptPaymentMethodDataRequest> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<RecordAttemptPaymentMethodDataRequest>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_metadata(std::optional<SecretSerdeValueValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_feature_metadata(std::optional<PaymentAttemptFeatureMetadata> value)
    {
        feature_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentAttemptFeatureMetadata>&
    get_feature_metadata() const noexcept
    {
        return feature_metadata;
    }

    void set_transaction_created_at(std::optional<PrimitiveDateTimeValue> value)
    {
        transaction_created_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_transaction_created_at() const noexcept
    {
        return transaction_created_at;
    }

    void set_processor_payment_method_token(std::optional<std::string> value)
    {
        processor_payment_method_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_processor_payment_method_token() const noexcept
    {
        return processor_payment_method_token;
    }

    void set_connector_customer_id(std::string value)
    {
        connector_customer_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector_customer_id() const noexcept
    {
        return connector_customer_id;
    }

    void set_retry_count(std::optional<std::uint16_t> value)
    {
        retry_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint16_t>& get_retry_count() const noexcept
    {
        return retry_count;
    }

    void set_invoice_next_billing_time(std::optional<PrimitiveDateTimeValue> value)
    {
        invoice_next_billing_time = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_invoice_next_billing_time() const noexcept
    {
        return invoice_next_billing_time;
    }

    void set_invoice_billing_started_at_time(std::optional<PrimitiveDateTimeValue> value)
    {
        invoice_billing_started_at_time = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_invoice_billing_started_at_time() const noexcept
    {
        return invoice_billing_started_at_time;
    }

    void set_triggered_by(TriggeredByValue value)
    {
        triggered_by = std::move(value);
    }

    [[nodiscard]] const TriggeredByValue& get_triggered_by() const noexcept
    {
        return triggered_by;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_card_issuer(std::optional<std::string> value)
    {
        card_issuer = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_issuer() const noexcept
    {
        return card_issuer;
    }

    void set_standardised_error_code(std::optional<StandardisedCodeValue> value)
    {
        standardised_error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<StandardisedCodeValue>&
    get_standardised_error_code() const noexcept
    {
        return standardised_error_code;
    }

    PaymentAttemptAmountDetails amount_details{};
    AttemptStatusValue status{};
    std::optional<Address> billing{};
    std::optional<Address> shipping{};
    std::optional<RecordAttemptErrorDetails> error{};
    std::optional<DescriptionValue> description{};
    std::optional<ConnectorTransactionIdValue> connector_transaction_id{};
    PaymentMethodValue payment_method_type{};
    RecoveryConnectorDetailsValue connector_details{};
    PaymentMethodTypeValue payment_method_subtype{};
    std::optional<RecordAttemptPaymentMethodDataRequest> payment_method_data{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::optional<PaymentAttemptFeatureMetadata> feature_metadata{};
    std::optional<PrimitiveDateTimeValue> transaction_created_at{};
    std::optional<std::string> processor_payment_method_token{};
    std::string connector_customer_id{};
    std::optional<std::uint16_t> retry_count{};
    std::optional<PrimitiveDateTimeValue> invoice_next_billing_time{};
    std::optional<PrimitiveDateTimeValue> invoice_billing_started_at_time{};
    TriggeredByValue triggered_by{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_issuer{};
    std::optional<StandardisedCodeValue> standardised_error_code{};
};

class PaymentsConfirmIntentRequest
{
public:
    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_payment_method_data(PaymentMethodDataRequest value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const PaymentMethodDataRequest& get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_split_payment_method_data(
        std::optional<std::vector<SplitPaymentMethodDataRequest>> value
    )
    {
        split_payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<SplitPaymentMethodDataRequest>>&
    get_split_payment_method_data() const noexcept
    {
        return split_payment_method_data;
    }

    void set_payment_method_type(PaymentMethodValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_customer_acceptance(std::optional<CustomerAcceptanceValue> value)
    {
        customer_acceptance = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerAcceptanceValue>&
    get_customer_acceptance() const noexcept
    {
        return customer_acceptance;
    }

    void set_browser_info(std::optional<BrowserInformation> value)
    {
        browser_info = std::move(value);
    }

    [[nodiscard]] const std::optional<BrowserInformation>& get_browser_info() const noexcept
    {
        return browser_info;
    }

    void set_payment_method_id(std::optional<GlobalPaymentMethodIdValue> value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalPaymentMethodIdValue>&
    get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    void set_merchant_connector_details(std::optional<MerchantConnectorAuthDetailsValue> value)
    {
        merchant_connector_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAuthDetailsValue>&
    get_merchant_connector_details() const noexcept
    {
        return merchant_connector_details;
    }

    void set_return_raw_connector_response(std::optional<bool> value)
    {
        return_raw_connector_response = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_return_raw_connector_response() const noexcept
    {
        return return_raw_connector_response;
    }

    void set_webhook_url(std::optional<UrlValue> value)
    {
        webhook_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_webhook_url() const noexcept
    {
        return webhook_url;
    }

    void set_enable_avs_check(std::optional<bool> value)
    {
        enable_avs_check = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_enable_avs_check() const noexcept
    {
        return enable_avs_check;
    }

    void set_enable_account_name_verification(std::optional<bool> value)
    {
        enable_account_name_verification = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_enable_account_name_verification() const noexcept
    {
        return enable_account_name_verification;
    }

    std::optional<UrlValue> return_url{};
    PaymentMethodDataRequest payment_method_data{};
    std::optional<std::vector<SplitPaymentMethodDataRequest>> split_payment_method_data{};
    PaymentMethodValue payment_method_type{};
    std::optional<PaymentMethodTypeValue> payment_method_subtype{};
    std::optional<Address> shipping{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};
    std::optional<BrowserInformation> browser_info{};
    std::optional<GlobalPaymentMethodIdValue> payment_method_id{};
    std::optional<std::string> payment_token{};
    std::optional<MerchantConnectorAuthDetailsValue> merchant_connector_details{};
    std::optional<bool> return_raw_connector_response{};
    std::optional<UrlValue> webhook_url{};
    std::optional<bool> enable_avs_check{};
    std::optional<bool> enable_account_name_verification{};
};

class PaymentsEligibilityCheckRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_payment_method_type(PaymentMethodValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_payment_method_data(std::optional<EligibilityPaymentMethodDataRequest> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<EligibilityPaymentMethodDataRequest>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_browser_info(std::optional<BrowserInformation> value)
    {
        browser_info = std::move(value);
    }

    [[nodiscard]] const std::optional<BrowserInformation>& get_browser_info() const noexcept
    {
        return browser_info;
    }

    void set_payment_token(std::optional<SecretValue> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    PaymentIdValue payment_id{};
    std::optional<SecretValue> client_secret{};
    PaymentMethodValue payment_method_type{};
    std::optional<PaymentMethodTypeValue> payment_method_subtype{};
    std::optional<EligibilityPaymentMethodDataRequest> payment_method_data{};
    std::optional<BrowserInformation> browser_info{};
    std::optional<SecretValue> payment_token{};
};

class PaymentsEligibilityRequest
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_payment_method_type(PaymentMethodValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_payment_method_data(std::optional<EligibilityPaymentMethodDataRequest> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<EligibilityPaymentMethodDataRequest>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_browser_info(std::optional<BrowserInformation> value)
    {
        browser_info = std::move(value);
    }

    [[nodiscard]] const std::optional<BrowserInformation>& get_browser_info() const noexcept
    {
        return browser_info;
    }

    void set_payment_token(std::optional<SecretValue> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    PaymentIdValue payment_id{};
    std::optional<SecretValue> client_secret{};
    PaymentMethodValue payment_method_type{};
    std::optional<PaymentMethodTypeValue> payment_method_subtype{};
    std::optional<EligibilityPaymentMethodDataRequest> payment_method_data{};
    std::optional<BrowserInformation> browser_info{};
    std::optional<SecretValue> payment_token{};
};

class PaymentsRequest
{
public:
    void set_amount(std::optional<Amount> value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const std::optional<Amount>& get_amount() const noexcept
    {
        return amount;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_currency(std::optional<CurrencyValue> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<CurrencyValue>& get_currency() const noexcept
    {
        return currency;
    }

    void set_amount_to_capture(std::optional<MinorUnitValue> value)
    {
        amount_to_capture = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_to_capture() const noexcept
    {
        return amount_to_capture;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_payment_id(std::optional<PaymentIdType> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIdType>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_id(std::optional<MerchantIdValue> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_routing(std::optional<serde::Value> value)
    {
        routing = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_routing() const noexcept
    {
        return routing;
    }

    void set_connector(std::optional<std::vector<ConnectorValue>> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<ConnectorValue>>& get_connector() const noexcept
    {
        return connector;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_billing(std::optional<Address> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_billing() const noexcept
    {
        return billing;
    }

    void set_capture_on(std::optional<PrimitiveDateTimeValue> value)
    {
        capture_on = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_capture_on() const noexcept
    {
        return capture_on;
    }

    void set_confirm(std::optional<bool> value)
    {
        confirm = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_confirm() const noexcept
    {
        return confirm;
    }

    void set_customer(std::optional<CustomerDetails> value)
    {
        customer = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDetails>& get_customer() const noexcept
    {
        return customer;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_name(std::optional<SecretValue> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_name() const noexcept
    {
        return name;
    }

    void set_phone(std::optional<SecretValue> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_phone() const noexcept
    {
        return phone;
    }

    void set_phone_country_code(std::optional<std::string> value)
    {
        phone_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_phone_country_code() const noexcept
    {
        return phone_country_code;
    }

    void set_off_session(std::optional<bool> value)
    {
        off_session = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_off_session() const noexcept
    {
        return off_session;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_payment_method_data(std::optional<PaymentMethodDataRequest> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodDataRequest>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_payment_method(std::optional<PaymentMethodValue> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    void set_card_cvc(std::optional<SecretValue> value)
    {
        card_cvc = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_card_cvc() const noexcept
    {
        return card_cvc;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_statement_descriptor_name(std::optional<std::string> value)
    {
        statement_descriptor_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_statement_descriptor_name() const noexcept
    {
        return statement_descriptor_name;
    }

    void set_statement_descriptor_suffix(std::optional<std::string> value)
    {
        statement_descriptor_suffix = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_statement_descriptor_suffix() const noexcept
    {
        return statement_descriptor_suffix;
    }

    std::optional<Amount> amount{};
    std::optional<MinorUnitValue> order_tax_amount{};
    std::optional<CurrencyValue> currency{};
    std::optional<MinorUnitValue> amount_to_capture{};
    std::optional<MinorUnitValue> shipping_cost{};
    std::optional<PaymentIdType> payment_id{};
    std::optional<MerchantIdValue> merchant_id{};
    std::optional<serde::Value> routing{};
    std::optional<std::vector<ConnectorValue>> connector{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<Address> billing{};
    std::optional<PrimitiveDateTimeValue> capture_on{};
    std::optional<bool> confirm{};
    std::optional<CustomerDetails> customer{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<EmailValue> email{};
    std::optional<SecretValue> name{};
    std::optional<SecretValue> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<bool> off_session{};
    std::optional<std::string> description{};
    std::optional<UrlValue> return_url{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<PaymentMethodDataRequest> payment_method_data{};
    std::optional<PaymentMethodValue> payment_method{};
    std::optional<std::string> payment_token{};
    std::optional<SecretValue> card_cvc{};
    std::optional<Address> shipping{};
    std::optional<std::string> statement_descriptor_name{};
    std::optional<std::string> statement_descriptor_suffix{};
};

class PaymentAttemptListResponse
{
public:
    void set_payment_attempt_list(std::vector<PaymentAttemptResponse> value)
    {
        payment_attempt_list = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentAttemptResponse>&
    get_payment_attempt_list() const noexcept
    {
        return payment_attempt_list;
    }

    std::vector<PaymentAttemptResponse> payment_attempt_list{};
};

class PaymentAttemptRecordResponse
{
public:
    void set_id(GlobalAttemptIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalAttemptIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_status(AttemptStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const AttemptStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_error_details(std::optional<RecordAttemptErrorDetails> value)
    {
        error_details = std::move(value);
    }

    [[nodiscard]] const std::optional<RecordAttemptErrorDetails>& get_error_details() const noexcept
    {
        return error_details;
    }

    void set_payment_intent_feature_metadata(std::optional<FeatureMetadata> value)
    {
        payment_intent_feature_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<FeatureMetadata>&
    get_payment_intent_feature_metadata() const noexcept
    {
        return payment_intent_feature_metadata;
    }

    void set_payment_attempt_feature_metadata(std::optional<PaymentAttemptFeatureMetadata> value)
    {
        payment_attempt_feature_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentAttemptFeatureMetadata>&
    get_payment_attempt_feature_metadata() const noexcept
    {
        return payment_attempt_feature_metadata;
    }

    void set_created_at(PrimitiveDateTimeValue value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created_at() const noexcept
    {
        return created_at;
    }

    AttemptStatusValue status{};
    MinorUnitValue amount{};
    std::optional<RecordAttemptErrorDetails> error_details{};
    std::optional<FeatureMetadata> payment_intent_feature_metadata{};
    std::optional<PaymentAttemptFeatureMetadata> payment_attempt_feature_metadata{};
    GlobalAttemptIdValue id{};
    PrimitiveDateTimeValue created_at{};
};

class PaymentsCancelResponse
{
public:
    void set_id(GlobalPaymentIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const GlobalPaymentIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_status(IntentStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    void set_amount(PaymentAmountDetailsResponse value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const PaymentAmountDetailsResponse& get_amount() const noexcept
    {
        return amount;
    }

    void set_customer_id(std::optional<GlobalCustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<GlobalCustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_connector(std::optional<ConnectorValue> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<ConnectorValue>& get_connector() const noexcept
    {
        return connector;
    }

    void set_created(PrimitiveDateTimeValue value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created() const noexcept
    {
        return created;
    }

    void set_payment_method_type(std::optional<PaymentMethodValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_subtype(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_subtype = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_subtype() const noexcept
    {
        return payment_method_subtype;
    }

    void set_attempts(std::optional<std::vector<PaymentAttemptResponse>> value)
    {
        attempts = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentAttemptResponse>>&
    get_attempts() const noexcept
    {
        return attempts;
    }

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_error(std::optional<ErrorDetails> value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::optional<ErrorDetails>& get_error() const noexcept
    {
        return error;
    }

    IntentStatusValue status{};
    std::optional<std::string> cancellation_reason{};
    PaymentAmountDetailsResponse amount{};
    std::optional<GlobalCustomerIdValue> customer_id{};
    std::optional<ConnectorValue> connector{};
    PrimitiveDateTimeValue created{};
    std::optional<PaymentMethodValue> payment_method_type{};
    std::optional<PaymentMethodTypeValue> payment_method_subtype{};
    std::optional<std::vector<PaymentAttemptResponse>> attempts{};
    std::optional<UrlValue> return_url{};
    std::optional<ErrorDetails> error{};
    GlobalPaymentIdValue id{};
};

class PaymentsResponse
{
public:
    void set_payment_id(PaymentIdValue value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const PaymentIdValue& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_status(IntentStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const IntentStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_amount(MinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount() const noexcept
    {
        return amount;
    }

    void set_net_amount(MinorUnitValue value)
    {
        net_amount = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_net_amount() const noexcept
    {
        return net_amount;
    }

    void set_shipping_cost(std::optional<MinorUnitValue> value)
    {
        shipping_cost = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_shipping_cost() const noexcept
    {
        return shipping_cost;
    }

    void set_amount_capturable(MinorUnitValue value)
    {
        amount_capturable = std::move(value);
    }

    [[nodiscard]] const MinorUnitValue& get_amount_capturable() const noexcept
    {
        return amount_capturable;
    }

    void set_amount_received(std::optional<MinorUnitValue> value)
    {
        amount_received = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_amount_received() const noexcept
    {
        return amount_received;
    }

    void set_processor_merchant_id(MerchantIdValue value)
    {
        processor_merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_processor_merchant_id() const noexcept
    {
        return processor_merchant_id;
    }

    void set_initiator(std::optional<InitiatorValue> value)
    {
        initiator = std::move(value);
    }

    [[nodiscard]] const std::optional<InitiatorValue>& get_initiator() const noexcept
    {
        return initiator;
    }

    void set_sdk_authorization(std::optional<std::string> value)
    {
        sdk_authorization = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_sdk_authorization() const noexcept
    {
        return sdk_authorization;
    }

    void set_payment_method_list(std::optional<PaymentMethodListResultValue> value)
    {
        payment_method_list = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodListResultValue>&
    get_payment_method_list() const noexcept
    {
        return payment_method_list;
    }

    void set_session_tokens(std::optional<SessionTokensResult> value)
    {
        session_tokens = std::move(value);
    }

    [[nodiscard]] const std::optional<SessionTokensResult>& get_session_tokens() const noexcept
    {
        return session_tokens;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_state_metadata(std::optional<PaymentIntentStateMetadataValue> value)
    {
        state_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIntentStateMetadataValue>&
    get_state_metadata() const noexcept
    {
        return state_metadata;
    }

    void set_client_secret(std::optional<SecretValue> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_created(std::optional<PrimitiveDateTimeValue> value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created() const noexcept
    {
        return created;
    }

    void set_modified_at(std::optional<PrimitiveDateTimeValue> value)
    {
        modified_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_modified_at() const noexcept
    {
        return modified_at;
    }

    void set_connector_customer_id(std::optional<std::string> value)
    {
        connector_customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_customer_id() const noexcept
    {
        return connector_customer_id;
    }

    void set_currency(std::string value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::string& get_currency() const noexcept
    {
        return currency;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_customer(std::optional<CustomerDetailsResponse> value)
    {
        customer = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDetailsResponse>& get_customer() const noexcept
    {
        return customer;
    }

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_refunds(std::optional<std::vector<RefundResponseValue>> value)
    {
        refunds = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<RefundResponseValue>>&
    get_refunds() const noexcept
    {
        return refunds;
    }

    void set_disputes(std::optional<std::vector<DisputeResponsePaymentsRetrieveValue>> value)
    {
        disputes = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DisputeResponsePaymentsRetrieveValue>>&
    get_disputes() const noexcept
    {
        return disputes;
    }

    void set_attempts(std::optional<std::vector<PaymentAttemptResponse>> value)
    {
        attempts = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentAttemptResponse>>&
    get_attempts() const noexcept
    {
        return attempts;
    }

    void set_captures(std::optional<std::vector<CaptureResponse>> value)
    {
        captures = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CaptureResponse>>& get_captures() const noexcept
    {
        return captures;
    }

    void set_mandate_id(std::optional<std::string> value)
    {
        mandate_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_mandate_id() const noexcept
    {
        return mandate_id;
    }

    void set_mandate_data(std::optional<MandateData> value)
    {
        mandate_data = std::move(value);
    }

    [[nodiscard]] const std::optional<MandateData>& get_mandate_data() const noexcept
    {
        return mandate_data;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
    }

    void set_off_session(std::optional<bool> value)
    {
        off_session = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_off_session() const noexcept
    {
        return off_session;
    }

    void set_capture_on(std::optional<PrimitiveDateTimeValue> value)
    {
        capture_on = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_capture_on() const noexcept
    {
        return capture_on;
    }

    void set_capture_method(std::optional<CaptureMethodValue> value)
    {
        capture_method = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>& get_capture_method() const noexcept
    {
        return capture_method;
    }

    void set_capture_method_applied(std::optional<CaptureMethodValue> value)
    {
        capture_method_applied = std::move(value);
    }

    [[nodiscard]] const std::optional<CaptureMethodValue>&
    get_capture_method_applied() const noexcept
    {
        return capture_method_applied;
    }

    void set_payment_method(std::optional<PaymentMethodValue> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodValue>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_data(std::optional<PaymentMethodDataResponseWithBilling> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodDataResponseWithBilling>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    void set_shipping(std::optional<Address> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_billing(std::optional<Address> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<Address>& get_billing() const noexcept
    {
        return billing;
    }

    void set_order_details(std::optional<std::vector<SecretSerdeValueValue>> value)
    {
        order_details = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<SecretSerdeValueValue>>&
    get_order_details() const noexcept
    {
        return order_details;
    }

    void set_email(std::optional<EmailValue> value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_email() const noexcept
    {
        return email;
    }

    void set_name(std::optional<SecretValue> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_name() const noexcept
    {
        return name;
    }

    void set_phone(std::optional<SecretValue> value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_phone() const noexcept
    {
        return phone;
    }

    void set_return_url(std::optional<std::string> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_authentication_type(std::optional<AuthenticationTypeValue> value)
    {
        authentication_type = std::move(value);
    }

    [[nodiscard]] const std::optional<AuthenticationTypeValue>&
    get_authentication_type() const noexcept
    {
        return authentication_type;
    }

    void set_statement_descriptor_name(std::optional<std::string> value)
    {
        statement_descriptor_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_statement_descriptor_name() const noexcept
    {
        return statement_descriptor_name;
    }

    void set_statement_descriptor_suffix(std::optional<std::string> value)
    {
        statement_descriptor_suffix = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_statement_descriptor_suffix() const noexcept
    {
        return statement_descriptor_suffix;
    }

    void set_next_action(std::optional<NextActionData> value)
    {
        next_action = std::move(value);
    }

    [[nodiscard]] const std::optional<NextActionData>& get_next_action() const noexcept
    {
        return next_action;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    void set_error_code(std::optional<std::string> value)
    {
        error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_code() const noexcept
    {
        return error_code;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_unified_code(std::optional<std::string> value)
    {
        unified_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unified_code() const noexcept
    {
        return unified_code;
    }

    void set_unified_message(std::optional<std::string> value)
    {
        unified_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_unified_message() const noexcept
    {
        return unified_message;
    }

    void set_error_details(std::optional<PaymentErrorDetails> value)
    {
        error_details = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentErrorDetails>& get_error_details() const noexcept
    {
        return error_details;
    }

    void set_payment_experience(std::optional<PaymentExperienceValue> value)
    {
        payment_experience = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentExperienceValue>&
    get_payment_experience() const noexcept
    {
        return payment_experience;
    }

    void set_payment_method_type(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_connector_label(std::optional<std::string> value)
    {
        connector_label = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_label() const noexcept
    {
        return connector_label;
    }

    void set_business_country(std::optional<CountryAlpha2Value> value)
    {
        business_country = std::move(value);
    }

    [[nodiscard]] const std::optional<CountryAlpha2Value>& get_business_country() const noexcept
    {
        return business_country;
    }

    void set_business_label(std::optional<std::string> value)
    {
        business_label = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_business_label() const noexcept
    {
        return business_label;
    }

    void set_business_sub_label(std::optional<std::string> value)
    {
        business_sub_label = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_business_sub_label() const noexcept
    {
        return business_sub_label;
    }

    void set_allowed_payment_method_types(std::optional<serde::Value> value)
    {
        allowed_payment_method_types = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>&
    get_allowed_payment_method_types() const noexcept
    {
        return allowed_payment_method_types;
    }

    void set_manual_retry_allowed(std::optional<bool> value)
    {
        manual_retry_allowed = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_manual_retry_allowed() const noexcept
    {
        return manual_retry_allowed;
    }

    void set_connector_transaction_id(std::optional<std::string> value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_frm_message(std::optional<FrmMessage> value)
    {
        frm_message = std::move(value);
    }

    [[nodiscard]] const std::optional<FrmMessage>& get_frm_message() const noexcept
    {
        return frm_message;
    }

    void set_metadata(std::optional<serde::Value> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_connector_metadata(std::optional<serde::Value> value)
    {
        connector_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_connector_metadata() const noexcept
    {
        return connector_metadata;
    }

    void set_connector_response_metadata(std::optional<ConnectorMetadataResponse> value)
    {
        connector_response_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<ConnectorMetadataResponse>&
    get_connector_response_metadata() const noexcept
    {
        return connector_response_metadata;
    }

    void set_feature_metadata(std::optional<FeatureMetadata> value)
    {
        feature_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<FeatureMetadata>& get_feature_metadata() const noexcept
    {
        return feature_metadata;
    }

    void set_reference_id(std::optional<std::string> value)
    {
        reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_reference_id() const noexcept
    {
        return reference_id;
    }

    void set_payment_link(std::optional<PaymentLinkResponse> value)
    {
        payment_link = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkResponse>& get_payment_link() const noexcept
    {
        return payment_link;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_surcharge_details(std::optional<PaymentSurchargeDetailsResponse> value)
    {
        surcharge_details = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentSurchargeDetailsResponse>&
    get_surcharge_details() const noexcept
    {
        return surcharge_details;
    }

    void set_applied_offer(std::optional<AppliedOffer> value)
    {
        applied_offer = std::move(value);
    }

    [[nodiscard]] const std::optional<AppliedOffer>& get_applied_offer() const noexcept
    {
        return applied_offer;
    }

    void set_attempt_count(std::int16_t value)
    {
        attempt_count = std::move(value);
    }

    [[nodiscard]] const std::int16_t& get_attempt_count() const noexcept
    {
        return attempt_count;
    }

    void set_merchant_decision(std::optional<std::string> value)
    {
        merchant_decision = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_decision() const noexcept
    {
        return merchant_decision;
    }

    void set_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_incremental_authorization_allowed(std::optional<bool> value)
    {
        incremental_authorization_allowed = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_incremental_authorization_allowed() const noexcept
    {
        return incremental_authorization_allowed;
    }

    void set_authorization_count(std::optional<std::int32_t> value)
    {
        authorization_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int32_t>& get_authorization_count() const noexcept
    {
        return authorization_count;
    }

    void set_incremental_authorizations(
        std::optional<std::vector<IncrementalAuthorizationResponse>> value
    )
    {
        incremental_authorizations = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<IncrementalAuthorizationResponse>>&
    get_incremental_authorizations() const noexcept
    {
        return incremental_authorizations;
    }

    void set_external_authentication_details(
        std::optional<ExternalAuthenticationDetailsResponse> value
    )
    {
        external_authentication_details = std::move(value);
    }

    [[nodiscard]] const std::optional<ExternalAuthenticationDetailsResponse>&
    get_external_authentication_details() const noexcept
    {
        return external_authentication_details;
    }

    void set_external_3ds_authentication_attempted(std::optional<bool> value)
    {
        external_3ds_authentication_attempted = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>&
    get_external_3ds_authentication_attempted() const noexcept
    {
        return external_3ds_authentication_attempted;
    }

    void set_expires_on(std::optional<PrimitiveDateTimeValue> value)
    {
        expires_on = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_expires_on() const noexcept
    {
        return expires_on;
    }

    void set_fingerprint(std::optional<std::string> value)
    {
        fingerprint = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_fingerprint() const noexcept
    {
        return fingerprint;
    }

    void set_fingerprint_type(std::optional<FingerprintTypeValue> value)
    {
        fingerprint_type = std::move(value);
    }

    [[nodiscard]] const std::optional<FingerprintTypeValue>& get_fingerprint_type() const noexcept
    {
        return fingerprint_type;
    }

    void set_browser_info(std::optional<serde::Value> value)
    {
        browser_info = std::move(value);
    }

    [[nodiscard]] const std::optional<serde::Value>& get_browser_info() const noexcept
    {
        return browser_info;
    }

    void set_payment_channel(std::optional<PaymentChannelValue> value)
    {
        payment_channel = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentChannelValue>& get_payment_channel() const noexcept
    {
        return payment_channel;
    }

    void set_payment_method_id(std::optional<std::string> value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    void set_network_transaction_id(std::optional<std::string> value)
    {
        network_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_transaction_id() const noexcept
    {
        return network_transaction_id;
    }

    void set_payment_account_reference(std::optional<std::string> value)
    {
        payment_account_reference = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_account_reference() const noexcept
    {
        return payment_account_reference;
    }

    void set_network_transaction_link_id(std::optional<std::string> value)
    {
        network_transaction_link_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_network_transaction_link_id() const noexcept
    {
        return network_transaction_link_id;
    }

    void set_payment_method_status(std::optional<PaymentMethodStatusValue> value)
    {
        payment_method_status = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodStatusValue>&
    get_payment_method_status() const noexcept
    {
        return payment_method_status;
    }

    void set_updated(std::optional<PrimitiveDateTimeValue> value)
    {
        updated = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_updated() const noexcept
    {
        return updated;
    }

    void set_split_payments(std::optional<ConnectorChargeResponseDataValue> value)
    {
        split_payments = std::move(value);
    }

    [[nodiscard]] const std::optional<ConnectorChargeResponseDataValue>&
    get_split_payments() const noexcept
    {
        return split_payments;
    }

    void set_frm_metadata(std::optional<SecretSerdeValueValue> value)
    {
        frm_metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_frm_metadata() const noexcept
    {
        return frm_metadata;
    }

    void set_extended_authorization_applied(
        std::optional<ExtendedAuthorizationAppliedBoolValue> value
    )
    {
        extended_authorization_applied = std::move(value);
    }

    [[nodiscard]] const std::optional<ExtendedAuthorizationAppliedBoolValue>&
    get_extended_authorization_applied() const noexcept
    {
        return extended_authorization_applied;
    }

    void set_extended_authorization_last_applied_at(std::optional<PrimitiveDateTimeValue> value)
    {
        extended_authorization_last_applied_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_extended_authorization_last_applied_at() const noexcept
    {
        return extended_authorization_last_applied_at;
    }

    void set_request_extended_authorization(
        std::optional<RequestExtendedAuthorizationBoolValue> value
    )
    {
        request_extended_authorization = std::move(value);
    }

    [[nodiscard]] const std::optional<RequestExtendedAuthorizationBoolValue>&
    get_request_extended_authorization() const noexcept
    {
        return request_extended_authorization;
    }

    void set_capture_before(std::optional<PrimitiveDateTimeValue> value)
    {
        capture_before = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_capture_before() const noexcept
    {
        return capture_before;
    }

    void set_merchant_order_reference_id(std::optional<std::string> value)
    {
        merchant_order_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_order_reference_id() const noexcept
    {
        return merchant_order_reference_id;
    }

    void set_order_tax_amount(std::optional<MinorUnitValue> value)
    {
        order_tax_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<MinorUnitValue>& get_order_tax_amount() const noexcept
    {
        return order_tax_amount;
    }

    void set_connector_mandate_id(std::optional<std::string> value)
    {
        connector_mandate_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_mandate_id() const noexcept
    {
        return connector_mandate_id;
    }

    void set_card_discovery(std::optional<CardDiscoveryValue> value)
    {
        card_discovery = std::move(value);
    }

    [[nodiscard]] const std::optional<CardDiscoveryValue>& get_card_discovery() const noexcept
    {
        return card_discovery;
    }

    void set_force_3ds_challenge(std::optional<bool> value)
    {
        force_3ds_challenge = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_force_3ds_challenge() const noexcept
    {
        return force_3ds_challenge;
    }

    void set_force_3ds_challenge_trigger(std::optional<bool> value)
    {
        force_3ds_challenge_trigger = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_force_3ds_challenge_trigger() const noexcept
    {
        return force_3ds_challenge_trigger;
    }

    void set_issuer_error_code(std::optional<std::string> value)
    {
        issuer_error_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_issuer_error_code() const noexcept
    {
        return issuer_error_code;
    }

    void set_issuer_error_message(std::optional<std::string> value)
    {
        issuer_error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_issuer_error_message() const noexcept
    {
        return issuer_error_message;
    }

    void set_is_iframe_redirection_enabled(std::optional<bool> value)
    {
        is_iframe_redirection_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_iframe_redirection_enabled() const noexcept
    {
        return is_iframe_redirection_enabled;
    }

    void set_whole_connector_response(std::optional<SecretValue> value)
    {
        whole_connector_response = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_whole_connector_response() const noexcept
    {
        return whole_connector_response;
    }

    void set_enable_partial_authorization(std::optional<EnablePartialAuthorizationBoolValue> value)
    {
        enable_partial_authorization = std::move(value);
    }

    [[nodiscard]] const std::optional<EnablePartialAuthorizationBoolValue>&
    get_enable_partial_authorization() const noexcept
    {
        return enable_partial_authorization;
    }

    void set_enable_overcapture(std::optional<EnableOvercaptureBoolValue> value)
    {
        enable_overcapture = std::move(value);
    }

    [[nodiscard]] const std::optional<EnableOvercaptureBoolValue>&
    get_enable_overcapture() const noexcept
    {
        return enable_overcapture;
    }

    void set_is_overcapture_enabled(std::optional<OvercaptureEnabledBoolValue> value)
    {
        is_overcapture_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<OvercaptureEnabledBoolValue>&
    get_is_overcapture_enabled() const noexcept
    {
        return is_overcapture_enabled;
    }

    void set_network_details(std::optional<NetworkDetails> value)
    {
        network_details = std::move(value);
    }

    [[nodiscard]] const std::optional<NetworkDetails>& get_network_details() const noexcept
    {
        return network_details;
    }

    void set_is_stored_credential(std::optional<bool> value)
    {
        is_stored_credential = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_stored_credential() const noexcept
    {
        return is_stored_credential;
    }

    void set_mit_category(std::optional<MitCategoryValue> value)
    {
        mit_category = std::move(value);
    }

    [[nodiscard]] const std::optional<MitCategoryValue>& get_mit_category() const noexcept
    {
        return mit_category;
    }

    void set_billing_descriptor(std::optional<BillingDescriptorValue> value)
    {
        billing_descriptor = std::move(value);
    }

    [[nodiscard]] const std::optional<BillingDescriptorValue>&
    get_billing_descriptor() const noexcept
    {
        return billing_descriptor;
    }

    void set_is_account_funded_transaction(std::optional<bool> value)
    {
        is_account_funded_transaction = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_account_funded_transaction() const noexcept
    {
        return is_account_funded_transaction;
    }

    void set_recipient_details(std::optional<MaskedRecipientDetailsValue> value)
    {
        recipient_details = std::move(value);
    }

    [[nodiscard]] const std::optional<MaskedRecipientDetailsValue>&
    get_recipient_details() const noexcept
    {
        return recipient_details;
    }

    void set_tokenization(std::optional<TokenizationValue> value)
    {
        tokenization = std::move(value);
    }

    [[nodiscard]] const std::optional<TokenizationValue>& get_tokenization() const noexcept
    {
        return tokenization;
    }

    void set_partner_merchant_identifier_details(
        std::optional<PartnerMerchantIdentifierDetailsValue> value
    )
    {
        partner_merchant_identifier_details = std::move(value);
    }

    [[nodiscard]] const std::optional<PartnerMerchantIdentifierDetailsValue>&
    get_partner_merchant_identifier_details() const noexcept
    {
        return partner_merchant_identifier_details;
    }

    void set_payment_method_tokenization_details(
        std::optional<PaymentMethodTokenizationDetails> value
    )
    {
        payment_method_tokenization_details = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTokenizationDetails>&
    get_payment_method_tokenization_details() const noexcept
    {
        return payment_method_tokenization_details;
    }

    void set_installment_options(std::optional<std::vector<InstallmentOptionValue>> value)
    {
        installment_options = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<InstallmentOptionValue>>&
    get_installment_options() const noexcept
    {
        return installment_options;
    }

    void set_installment_data(std::optional<InstallmentDataValue> value)
    {
        installment_data = std::move(value);
    }

    [[nodiscard]] const std::optional<InstallmentDataValue>& get_installment_data() const noexcept
    {
        return installment_data;
    }

    void set_sender_payment_instrument_id(std::optional<std::string> value)
    {
        sender_payment_instrument_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_sender_payment_instrument_id() const noexcept
    {
        return sender_payment_instrument_id;
    }

    void set_enable_avs_check(std::optional<bool> value)
    {
        enable_avs_check = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_enable_avs_check() const noexcept
    {
        return enable_avs_check;
    }

    void set_enable_account_name_verification(std::optional<bool> value)
    {
        enable_account_name_verification = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_enable_account_name_verification() const noexcept
    {
        return enable_account_name_verification;
    }

    PaymentIdValue payment_id{};
    MerchantIdValue merchant_id{};
    IntentStatusValue status{};
    MinorUnitValue amount{};
    MinorUnitValue net_amount{};
    std::optional<MinorUnitValue> shipping_cost{};
    MinorUnitValue amount_capturable{};
    std::optional<MinorUnitValue> amount_received{};
    MerchantIdValue processor_merchant_id{};
    std::optional<InitiatorValue> initiator{};
    std::optional<std::string> sdk_authorization{};
    std::optional<PaymentMethodListResultValue> payment_method_list{};
    std::optional<SessionTokensResult> session_tokens{};
    std::optional<std::string> connector{};
    std::optional<PaymentIntentStateMetadataValue> state_metadata{};
    std::optional<SecretValue> client_secret{};
    std::optional<PrimitiveDateTimeValue> created{};
    std::optional<PrimitiveDateTimeValue> modified_at{};
    std::optional<std::string> connector_customer_id{};
    std::string currency{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<CustomerDetailsResponse> customer{};
    std::optional<std::string> description{};
    std::optional<std::vector<RefundResponseValue>> refunds{};
    std::optional<std::vector<DisputeResponsePaymentsRetrieveValue>> disputes{};
    std::optional<std::vector<PaymentAttemptResponse>> attempts{};
    std::optional<std::vector<CaptureResponse>> captures{};
    std::optional<std::string> mandate_id{};
    std::optional<MandateData> mandate_data{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<bool> off_session{};
    std::optional<PrimitiveDateTimeValue> capture_on{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<CaptureMethodValue> capture_method_applied{};
    std::optional<PaymentMethodValue> payment_method{};
    std::optional<PaymentMethodDataResponseWithBilling> payment_method_data{};
    std::optional<std::string> payment_token{};
    std::optional<Address> shipping{};
    std::optional<Address> billing{};
    std::optional<std::vector<SecretSerdeValueValue>> order_details{};
    std::optional<EmailValue> email{};
    std::optional<SecretValue> name{};
    std::optional<SecretValue> phone{};
    std::optional<std::string> return_url{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<std::string> statement_descriptor_name{};
    std::optional<std::string> statement_descriptor_suffix{};
    std::optional<NextActionData> next_action{};
    std::optional<std::string> cancellation_reason{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<PaymentErrorDetails> error_details{};
    std::optional<PaymentExperienceValue> payment_experience{};
    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<std::string> connector_label{};
    std::optional<CountryAlpha2Value> business_country{};
    std::optional<std::string> business_label{};
    std::optional<std::string> business_sub_label{};
    std::optional<serde::Value> allowed_payment_method_types{};
    std::optional<bool> manual_retry_allowed{};
    std::optional<std::string> connector_transaction_id{};
    std::optional<FrmMessage> frm_message{};
    std::optional<serde::Value> metadata{};
    std::optional<serde::Value> connector_metadata{};
    std::optional<ConnectorMetadataResponse> connector_response_metadata{};
    std::optional<FeatureMetadata> feature_metadata{};
    std::optional<std::string> reference_id{};
    std::optional<PaymentLinkResponse> payment_link{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<PaymentSurchargeDetailsResponse> surcharge_details{};
    std::optional<AppliedOffer> applied_offer{};
    std::int16_t attempt_count{};
    std::optional<std::string> merchant_decision{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    std::optional<bool> incremental_authorization_allowed{};
    std::optional<std::int32_t> authorization_count{};
    std::optional<std::vector<IncrementalAuthorizationResponse>> incremental_authorizations{};
    std::optional<ExternalAuthenticationDetailsResponse> external_authentication_details{};
    std::optional<bool> external_3ds_authentication_attempted{};
    std::optional<PrimitiveDateTimeValue> expires_on{};
    std::optional<std::string> fingerprint{};
    std::optional<FingerprintTypeValue> fingerprint_type{};
    std::optional<serde::Value> browser_info{};
    std::optional<PaymentChannelValue> payment_channel{};
    std::optional<std::string> payment_method_id{};
    std::optional<std::string> network_transaction_id{};
    std::optional<std::string> payment_account_reference{};
    std::optional<std::string> network_transaction_link_id{};
    std::optional<PaymentMethodStatusValue> payment_method_status{};
    std::optional<PrimitiveDateTimeValue> updated{};
    std::optional<ConnectorChargeResponseDataValue> split_payments{};
    std::optional<SecretSerdeValueValue> frm_metadata{};
    std::optional<ExtendedAuthorizationAppliedBoolValue> extended_authorization_applied{};
    std::optional<PrimitiveDateTimeValue> extended_authorization_last_applied_at{};
    std::optional<RequestExtendedAuthorizationBoolValue> request_extended_authorization{};
    std::optional<PrimitiveDateTimeValue> capture_before{};
    std::optional<std::string> merchant_order_reference_id{};
    std::optional<MinorUnitValue> order_tax_amount{};
    std::optional<std::string> connector_mandate_id{};
    std::optional<CardDiscoveryValue> card_discovery{};
    std::optional<bool> force_3ds_challenge{};
    std::optional<bool> force_3ds_challenge_trigger{};
    std::optional<std::string> issuer_error_code{};
    std::optional<std::string> issuer_error_message{};
    std::optional<bool> is_iframe_redirection_enabled{};
    std::optional<SecretValue> whole_connector_response{};
    std::optional<EnablePartialAuthorizationBoolValue> enable_partial_authorization{};
    std::optional<EnableOvercaptureBoolValue> enable_overcapture{};
    std::optional<OvercaptureEnabledBoolValue> is_overcapture_enabled{};
    std::optional<NetworkDetails> network_details{};
    std::optional<bool> is_stored_credential{};
    std::optional<MitCategoryValue> mit_category{};
    std::optional<BillingDescriptorValue> billing_descriptor{};
    std::optional<bool> is_account_funded_transaction{};
    std::optional<MaskedRecipientDetailsValue> recipient_details{};
    std::optional<TokenizationValue> tokenization{};
    std::optional<PartnerMerchantIdentifierDetailsValue> partner_merchant_identifier_details{};
    std::optional<PaymentMethodTokenizationDetails> payment_method_tokenization_details{};
    std::optional<std::vector<InstallmentOptionValue>> installment_options{};
    std::optional<InstallmentDataValue> installment_data{};
    std::optional<std::string> sender_payment_instrument_id{};
    std::optional<bool> enable_avs_check{};
    std::optional<bool> enable_account_name_verification{};
};

class GpaySessionTokenData
{
public:
    void set_google_pay(GooglePayDetailsWrapper value)
    {
        google_pay = std::move(value);
    }

    [[nodiscard]] const GooglePayDetailsWrapper& get_google_pay() const noexcept
    {
        return google_pay;
    }

    GooglePayDetailsWrapper google_pay{};
};

class PaymentListResponseV2
{
public:
    void set_count(std::size_t value)
    {
        count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_count() const noexcept
    {
        return count;
    }

    void set_total_count(std::int64_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_total_count() const noexcept
    {
        return total_count;
    }

    void set_data(std::vector<PaymentsResponse> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentsResponse>& get_data() const noexcept
    {
        return data;
    }

    std::size_t count{};
    std::int64_t total_count{};
    std::vector<PaymentsResponse> data{};
};

// ─── Dedicated payments list/query DTOs (parity SR-6) ────────────────────────
// These are the typed, deserializable query/list shapes used by the payments
// handlers instead of decoding query strings into the oversized PaymentsRequest
// body DTO. Field names mirror the upstream `web::Query<T>` / `web::Path<T>`
// structs in docs/hyperswitch/crates/router/src/routes/payments.rs.

/** Typed query for the v1/v2 payments list families (`payments_list`,
 *  `profile_payments_list`, `payments_list_by_filter`, `payments_list_for_platform`). */
class PaymentsListRequest
{
public:
    void set_merchant_id(std::optional<std::string> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_profile_id(std::optional<std::string> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_status(std::optional<std::string> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_status() const noexcept
    {
        return status;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_payment_method(std::optional<std::string> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::optional<std::string> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_offset(std::optional<std::int64_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_limit(std::optional<std::int64_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_force_sync(std::optional<bool> value)
    {
        force_sync = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_force_sync() const noexcept
    {
        return force_sync;
    }

    void set_expand_attempts(std::optional<bool> value)
    {
        expand_attempts = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_expand_attempts() const noexcept
    {
        return expand_attempts;
    }

    std::optional<std::string> merchant_id{};
    std::optional<std::string> profile_id{};
    std::optional<std::string> status{};
    std::optional<std::string> connector{};
    std::optional<std::string> payment_method{};
    std::optional<std::string> payment_method_type{};
    std::optional<bool> force_sync{};
    std::optional<bool> expand_attempts{};
    std::optional<std::int64_t> limit{};
    std::optional<std::int64_t> offset{};
};

/** Typed query for the filter endpoints (`get_payment_filters`,
 *  `get_payment_filters_profile`, `get_filters_for_payments`). */
class PaymentsFilterRequest
{
public:
    void set_status(std::optional<std::string> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_status() const noexcept
    {
        return status;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_payment_method(std::optional<std::string> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::optional<std::string> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_merchant_reference_id(std::optional<std::string> value)
    {
        merchant_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_reference_id() const noexcept
    {
        return merchant_reference_id;
    }

    void set_profile_id(std::optional<std::string> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_offset(std::optional<std::int64_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_limit(std::optional<std::int64_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_limit() const noexcept
    {
        return limit;
    }

    std::optional<std::string> status{};
    std::optional<std::string> connector{};
    std::optional<std::string> payment_method{};
    std::optional<std::string> payment_method_type{};
    std::optional<std::string> merchant_reference_id{};
    std::optional<std::string> profile_id{};
    std::optional<std::int64_t> limit{};
    std::optional<std::int64_t> offset{};
};

/** Typed query for the aggregate endpoints (`get_payments_aggregates{,_profile}`). */
class PaymentsAggregateRequest
{
public:
    void set_start(std::optional<std::string> value)
    {
        start = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_start() const noexcept
    {
        return start;
    }

    void set_end(std::optional<std::string> value)
    {
        end = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_end() const noexcept
    {
        return end;
    }

    void set_status(std::optional<std::string> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_status() const noexcept
    {
        return status;
    }

    void set_profile_id(std::optional<std::string> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    std::optional<std::string> start{};
    std::optional<std::string> end{};
    std::optional<std::string> status{};
    std::optional<std::string> profile_id{};
};

/** Typed query for `list_payment_attempts` (typed attempt-list fields, SR-6). */
class PaymentAttemptListFilterRequest
{
public:
    void set_payment_id(std::optional<std::string> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_status(std::optional<std::string> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_status() const noexcept
    {
        return status;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_offset(std::optional<std::int64_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_limit(std::optional<std::int64_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_limit() const noexcept
    {
        return limit;
    }

    std::optional<std::string> payment_id{};
    std::optional<std::string> status{};
    std::optional<std::string> connector{};
    std::optional<std::int64_t> limit{};
    std::optional<std::int64_t> offset{};
};

/** Typed body for the OpenSearch advanced-list routes. Mirrors upstream
 *  `PaymentListFilterConstraints` (api_models/src/payments.rs:9888-9951); every
 *  field is optional so a sparse filter body round-trips without synthetic
 *  defaults. */
class PaymentsAdvancedListRequest
{
public:
    void set_query(std::optional<std::string> value)
    {
        query = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_query() const noexcept
    {
        return query;
    }

    void set_payment_id(std::optional<std::string> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_profile_id(std::optional<std::string> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_customer_id(std::optional<std::string> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_limit(std::optional<std::int64_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::optional<std::int64_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_connector(std::optional<std::vector<std::string>> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_connector() const noexcept
    {
        return connector;
    }

    void set_currency(std::optional<std::vector<std::string>> value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_currency() const noexcept
    {
        return currency;
    }

    void set_status(std::optional<std::vector<std::string>> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_status() const noexcept
    {
        return status;
    }

    void set_payment_method(std::optional<std::vector<std::string>> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::optional<std::vector<std::string>> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_order(std::optional<std::string> value)
    {
        order = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_order() const noexcept
    {
        return order;
    }

    std::optional<std::string> query{};
    std::optional<std::string> payment_id{};
    std::optional<std::string> profile_id{};
    std::optional<std::string> customer_id{};
    std::optional<std::vector<std::string>> connector{};
    std::optional<std::vector<std::string>> currency{};
    std::optional<std::vector<std::string>> status{};
    std::optional<std::vector<std::string>> payment_method{};
    std::optional<std::vector<std::string>> payment_method_type{};
    std::optional<std::string> order{};
    std::optional<std::int64_t> limit{};
    std::optional<std::int64_t> offset{};
};

/** Typed response for the OpenSearch advanced-list routes. Mirrors the upstream
 *  `SearchResponse` envelope (`count` + `hits`) with typed payment rows. */
class PaymentsAdvancedListResponse
{
public:
    void set_count(std::size_t value)
    {
        count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_count() const noexcept
    {
        return count;
    }

    void set_total_count(std::int64_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_total_count() const noexcept
    {
        return total_count;
    }

    void set_data(std::vector<PaymentsResponse> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentsResponse>& get_data() const noexcept
    {
        return data;
    }

    std::size_t count{};
    std::int64_t total_count{};
    std::vector<PaymentsResponse> data{};
};

/** Typed row of the `/payments/{id}/client` payment-methods listing. */
class PaymentsClientMethod
{
public:
    void set_payment_method(std::optional<std::string> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_type(std::optional<std::string> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_enabled(std::optional<bool> value)
    {
        enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_enabled() const noexcept
    {
        return enabled;
    }

    std::optional<std::string> payment_method{};
    std::optional<std::string> payment_method_type{};
    std::optional<std::string> connector{};
    std::optional<bool> enabled{};
};

/** Typed response for `list_payment_methods_for_payments_client`. */
class PaymentsClientMethodsResponse
{
public:
    void set_count(std::size_t value)
    {
        count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_count() const noexcept
    {
        return count;
    }

    void set_data(std::vector<PaymentsClientMethod> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentsClientMethod>& get_data() const noexcept
    {
        return data;
    }

    std::size_t count{};
    std::vector<PaymentsClientMethod> data{};
};

// ─── unified model ───

class Payments : public core::behavior::Query<Payments>
{
public:
    std::string value{};
    std::optional<std::string> pay_currency{};
    std::optional<std::string> network{};
    std::optional<std::string> device_type{};
    std::optional<std::string> device_brand{};
    std::optional<std::string> device_os{};
    std::optional<std::string> device_display{};
    std::optional<std::string> code{};
    std::optional<std::string> message{};
    std::optional<std::string> reason{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<std::string> network_advice_code{};
    std::optional<std::string> network_decline_code{};
    std::optional<std::string> network_error_message{};
    std::string payload{};
    std::string frm_name{};
    std::optional<std::string> frm_transaction_id{};
    std::optional<std::string> frm_transaction_type{};
    std::optional<std::string> frm_status{};
    std::optional<std::int32_t> frm_score{};
    std::optional<serde::Value> frm_reason{};
    std::optional<std::string> frm_error{};
    std::optional<SecretSerdeValueValue> sdk_authorization{};
    std::optional<std::string> payment_type{};
    std::vector<SessionToken> session_token{};
    std::optional<uuids::uuid> session_id{};
    std::vector<std::string> offer_quote_ids{};
    std::string open_banking_session_token{};
    std::optional<SecretSerdeValueValue> error{};
    std::string link{};
    std::optional<std::string> secure_link{};
    std::string payment_link_id{};
    std::unordered_map<std::string, std::int64_t> status_with_count{};
    std::optional<bool> force_sync{};
    std::optional<bool> expand_attempts{};
    std::optional<std::string> param{};
    std::optional<bool> return_raw_connector_response{};
    std::uint16_t delay_in_secs{};
    std::uint16_t frequency{};
    std::string poll_id{};
    std::optional<SecretSerdeValueValue> client_secret{};
    std::optional<std::string> processor{};
    std::string sdk_uri{};
    std::string billing_country{};
    std::string url{};
    std::string method{};
    std::optional<EmailValue> email{};
    SecretValue account_number{};
    std::string bank_name{};
    SecretValue routing_number{};
    SecretValue swift_code{};
    std::vector<std::string> card_issuer{};
    std::vector<CardNetworkValue> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_issuing_country{};
    std::optional<std::string> bank_code{};
    std::optional<std::string> last4{};
    std::optional<std::string> token_isin{};
    std::optional<SecretValue> token_exp_month{};
    std::optional<SecretValue> token_exp_year{};
    std::optional<SecretValue> card_holder_name{};
    std::optional<SecretValue> par{};
    std::optional<SecretValue> first_name{};
    std::optional<SecretValue> last_name{};
    std::optional<Amount> order_amount{};
    std::vector<serde::Value> currency{};
    std::optional<MinorUnitValue> shipping_cost{};
    std::optional<MinorUnitValue> order_tax_amount{};
    std::optional<TaxCalculationOverrideValue> skip_external_tax_calculation{};
    std::optional<SurchargeCalculationOverrideValue> skip_surcharge_calculation{};
    std::optional<MinorUnitValue> surcharge_amount{};
    std::optional<MinorUnitValue> tax_on_surcharge{};
    TaxCalculationOverrideValue external_tax_calculation{};
    SurchargeCalculationOverrideValue surcharge_calculation{};
    std::optional<MinorUnitValue> amount_captured{};
    std::optional<CardNetworkValue> name{};
    std::optional<std::string> advice_code{};
    std::optional<std::string> advice_message{};
    std::optional<std::string> category{};
    std::optional<StandardisedCodeValue> standardised_code{};
    std::optional<SecretSerdeValueValue> description{};
    std::optional<std::string> user_guidance_message{};
    std::optional<RecommendedActionValue> recommended_action{};
    std::string offer_engine_merchant_id{};
    std::string offer_engine_txn_id{};
    std::string offer_id{};
    MinorUnitValue offer_amount{};
    UrlDetails authentication{};
    std::optional<std::uint8_t> color_depth{};
    std::optional<bool> java_enabled{};
    std::optional<bool> java_script_enabled{};
    std::optional<std::string> language{};
    std::optional<std::uint32_t> screen_height{};
    std::optional<std::uint32_t> screen_width{};
    std::optional<std::int32_t> time_zone{};
    std::optional<IpAddrValue> ip_address{};
    std::optional<std::string> accept_header{};
    std::optional<std::string> user_agent{};
    std::optional<std::string> os_type{};
    std::optional<std::string> os_version{};
    std::optional<std::string> device_model{};
    std::optional<std::string> accept_language{};
    std::optional<std::string> referer{};
    std::string capture_id{};
    std::vector<serde::Value> status{};
    std::optional<MinorUnitValue> amount{};
    std::vector<serde::Value> connector{};
    std::string authorized_attempt_id{};
    std::optional<std::string> connector_capture_id{};
    std::int16_t capture_sequence{};
    std::optional<std::string> error_message{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_reason{};
    std::optional<std::string> reference_id{};
    std::optional<std::string> card_subtype{};
    std::optional<CardSegmentTypeValue> card_segment_type{};
    std::optional<FundingSourceValue> funding_source{};
    std::optional<std::string> card_isin{};
    std::optional<std::string> card_extended_bin{};
    std::optional<SecretValue> card_exp_month{};
    std::optional<SecretValue> card_exp_year{};
    std::optional<serde::Value> payment_checks{};
    std::optional<serde::Value> authentication_data{};
    std::optional<std::string> auth_code{};
    CavvAlgorithmValue cavv_algorithm{};
    std::string cb_exemption{};
    std::int32_t cb_score{};
    std::string dpa_id{};
    std::string dpa_name{};
    std::optional<std::string> locale{};
    std::vector<CardNetworkValue> card_brands{};
    std::string acquirer_bin{};
    std::string acquirer_merchant_id{};
    std::optional<std::string> merchant_category_code{};
    std::string merchant_country_code{};
    StringMajorUnitValue transaction_amount{};
    CurrencyValue transaction_currency_code{};
    std::optional<SecretSerdeValueValue> phone_number{};
    std::optional<std::string> phone_country_code{};
    std::optional<CtpServiceProviderValue> provider{};
    std::optional<std::string> dpa_client_id{};
    std::optional<CryptoData> details{};
    std::optional<std::string> merchant_transaction_id{};
    std::optional<std::string> correlation_id{};
    std::optional<std::string> x_src_flow_id{};
    std::optional<SecretValue> encrypted_payload{};
    std::optional<SecretValue> phone{};
    std::optional<SecretValue> tax_registration_id{};
    std::optional<CustomerDocumentDetailsValue> document_details{};
    std::optional<SecretValue> date_of_birth{};
    std::optional<CustomerDocumentDetailsValue> customer_document_details{};
    UrlValue iframe_url{};
    std::optional<std::int32_t> timeout_ms{};
    std::optional<StringMajorUnitValue> net_amount{};
    DocumentKindValue document_type{};
    SecretValue document_number{};
    std::optional<MinorUnitValue> total_amount{};
    CardNumberValue card_number{};
    std::optional<SecretValue> card_cvc{};
    std::optional<std::string> card_issuing_country_code{};
    std::optional<SecretValue> nick_name{};
    CardBinValue card_bin{};
    std::string offer_quote_id{};
    std::optional<std::string> title{};
    OptionalEncryptableSecretStringValue line1{};
    OptionalEncryptableSecretStringValue line2{};
    OptionalEncryptableSecretStringValue line3{};
    OptionalEncryptableSecretStringValue state{};
    OptionalEncryptableSecretStringValue zip{};
    std::optional<DecoupledAuthenticationTypeValue> authentication_flow{};
    std::optional<std::string> electronic_commerce_indicator{};
    std::optional<std::string> ds_transaction_id{};
    std::optional<SecretSerdeValueValue> version{};
    std::optional<std::string> challenge_cancel_code{};
    std::optional<std::string> trans_status_reason{};
    std::optional<StringMajorUnitValue> min_value{};
    std::optional<StringMajorUnitValue> max_value{};
    std::optional<CalculationType> value_type{};
    std::uint32_t time{};
    std::optional<PixKeyValue> pix_key{};
    std::string authorization_id{};
    MinorUnitValue previously_authorized_amount{};
    std::optional<std::uint32_t> max_partial_payments{};
    NonZeroU8Value number_of_installments{};
    BillingFrequencyValue billing_frequency{};
    std::optional<std::vector<CountryAlpha2Value>> accepted_countries{};
    std::optional<std::vector<CurrencyValue>> accepted_currencies{};
    std::optional<bool> recurring_enabled{};
    std::optional<std::vector<CardNetworkValue>> card_networks{};
    std::optional<PrimitiveDateTimeValue> start_date{};
    std::optional<PrimitiveDateTimeValue> end_date{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::optional<std::string> update_mandate_id{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};
    std::optional<MandateType> mandate_type{};
    std::optional<std::string> language_preference{};
    MobilePaymentConsent consent_data_required{};
    SecretSerdeValueValue reference{};
    std::string entity{};
    NetworkTokenValue network_token{};
    SecretValue token_cryptogram{};
    std::optional<std::string> eci{};
    std::string product_name{};
    std::uint16_t quantity{};
    std::optional<double> tax_rate{};
    std::optional<MinorUnitValue> total_tax_amount{};
    std::optional<bool> requires_shipping{};
    std::optional<std::string> product_img_link{};
    std::optional<std::string> product_id{};
    std::optional<std::string> sub_category{};
    std::optional<std::string> brand{};
    std::optional<ProductTypeValue> product_type{};
    std::optional<std::string> product_tax_code{};
    std::optional<std::string> sku{};
    std::optional<std::string> upc{};
    std::optional<std::string> commodity_code{};
    std::optional<std::string> unit_of_measure{};
    std::optional<std::string> discount_name{};
    std::optional<MinorUnitValue> unit_discount_amount{};
    std::optional<DiscountPercentageValue> discount_percentage{};
    std::optional<std::string> discount_type{};
    MinorUnitValue balance{};
    MinorUnitValue applicable_amount{};
    std::optional<KlarnaSdkPaymentMethodResponse> klarna_sdk{};
    std::optional<MinorUnitValue> amount_to_capture{};
    std::optional<MinorUnitValue> amount_capturable{};
    GlobalPaymentIdValue payment_intent_id{};
    PaymentLinkConfigRequestValue theme_config{};
    std::optional<uuids::uuid> merchant_id{};
    std::optional<uuids::uuid> payment_id{};
    std::vector<serde::Value> payment_method{};
    std::vector<serde::Value> payment_method_type{};
    std::vector<AuthenticationTypeValue> authentication_type{};
    std::vector<CardDiscoveryValue> card_discovery{};
    std::optional<uuids::uuid> payment_method_id{};
    std::optional<PaymentMethodStatusValue> payment_method_status{};
    bool psp_tokenization{};
    bool network_tokenization{};
    std::optional<std::string> network_transaction_id{};
    std::optional<std::string> network_transaction_link_id{};
    bool is_eligible_for_mit_payment{};
    SecretValue payment_processing_certificate{};
    SecretValue payment_processing_certificate_key{};
    std::optional<bool> expand_captures{};
    std::optional<bool> all_keys_required{};
    std::optional<MerchantConnectorDetailsWrapValue> merchant_connector_details{};
    std::optional<MinorUnitValue> tax_amount{};
    std::optional<double> surcharge_percentage{};
    std::optional<SurchargeErrorDetailsValue> error_details{};
    TransactionStatusValue transaction_status{};
    std::optional<std::string> acs_url{};
    std::optional<std::string> challenge_request{};
    std::optional<std::string> challenge_request_key{};
    std::optional<std::string> acs_reference_number{};
    std::optional<std::string> acs_trans_id{};
    std::optional<std::string> three_dsserver_trans_id{};
    std::optional<std::string> acs_signed_content{};
    std::string three_ds_requestor_url{};
    std::optional<std::string> three_ds_requestor_app_url{};
    std::vector<ManualUpdateIntentStatusValue> eligible_statuses{};
    ManualUpdateIntentStatusValue intent_status{};
    std::string attempt_id{};
    std::optional<AttemptStatusValue> attempt_status{};
    std::optional<uuids::uuid> connector_transaction_id{};
    std::optional<bool> update_amount_captured{};
    std::string transaction_id{};
    std::optional<uuids::uuid> order_id{};
    PaymentIdType resource_id{};
    std::vector<PaymentMethodTypeValue> wallets{};
    std::optional<VaultDetailsResponse> vault_details{};
    std::optional<std::string> bin_number{};
    std::optional<std::string> last_four{};
    std::optional<uuids::uuid> merchant_reference_id{};
    std::optional<RecoveryNextRetryValue> next_retry{};
    std::vector<PaymentMethodTypeValue> payment_method_subtype{};
    std::vector<PaymentExperienceValue> payment_experience{};
    std::optional<PaymentMethodSubtypeSpecificDataValue> extra_information{};
    std::vector<RequiredFieldInfoValue> required_fields{};
    std::optional<SurchargeDetailsResponseValue> surcharge_details{};
    std::optional<uuids::uuid> processor_merchant_id{};
    std::optional<uuids::uuid> profile_id{};
    std::string link_to_pay{};
    std::optional<PrimitiveDateTimeValue> expiry{};
    PrimitiveDateTimeValue date{};
    std::optional<std::uint32_t> validity_after_expiration{};
    std::string sdk_app_id{};
    std::string sdk_enc_data{};
    std::unordered_map<std::string, std::string> sdk_ephem_pub_key{};
    std::string sdk_trans_id{};
    std::string sdk_reference_number{};
    std::uint8_t sdk_max_timeout{};
    std::optional<SdkType> sdk_type{};
    std::optional<DeviceDetails> device_details{};
    std::optional<NextActionCall> next_action{};
    SecretValue three_ds_authentication_url{};
    SecretValue three_ds_authorize_url{};
    ThreeDsMethodData three_ds_method_details{};
    std::optional<PollConfigResponse> poll_config{};
    std::optional<std::string> message_version{};
    std::optional<std::string> directory_server_id{};
    std::optional<std::string> three_ds_connector{};
    std::optional<SecretValue> vpa_id{};
    std::optional<UpiSource> upi_source{};
    std::optional<std::string> app_name{};
    std::optional<InternalVaultSessionDetails> internal_vault{};
    std::optional<VaultSessionDetails> external_vault_details{};
    SecretValue external_vault_id{};
    std::string sdk_env{};
    SecretValue vault_id{};
    std::string environment{};
    std::optional<std::string> entry_date{};
    std::optional<std::int64_t> expires_at{};
    std::optional<PrimitiveDateTimeValue> expiry_date{};
    std::optional<UrlValue> download_url{};
    std::optional<UrlValue> instructions_url{};
    std::optional<SecretValue> digitable_line{};
    std::optional<SecretValue> barcode{};
    std::optional<UrlValue> qr_code_url{};
    std::optional<std::string> raw_qr_data{};
    std::int64_t display_from_timestamp{};
    std::optional<std::int64_t> display_to_timestamp{};
    std::optional<AddressDetails> address{};
    std::optional<ApiNetworkErrorDetails> network_details{};
    std::vector<std::string> uplifted_offer_quote_ids{};
    std::vector<EligibleOffer> eligible_offers{};
    std::optional<RecurringDetailsValue> recurring_details{};
    std::optional<bool> confirm{};
    std::optional<uuids::uuid> customer_id{};
    std::optional<MandateData> mandate_data{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<bool> off_session{};
    std::optional<CartesBancairesParams> cartes_bancaires{};
    SortOn on{};
    SortBy by{};
    std::string pub_key{};
    PrimitiveDateTimeValue session_expiry{};
    std::string merchant_logo{};
    std::optional<SecretSerdeValueValue> return_url{};
    std::string merchant_name{};
    std::vector<serde::Value> order_details{};
    std::int8_t max_items_visible_after_collapse{};
    std::string theme{};
    std::optional<std::string> merchant_description{};
    std::string sdk_layout{};
    bool display_sdk_only{};
    bool hide_card_nickname_field{};
    bool show_card_form_by_default{};
    std::optional<std::vector<PaymentLinkTransactionDetailsValue>> transaction_details{};
    std::optional<PaymentLinkBackgroundImageConfigValue> background_image{};
    std::optional<PaymentLinkDetailsLayoutValue> details_layout{};
    std::optional<bool> branding_visibility{};
    std::optional<std::string> payment_button_text{};
    std::optional<bool> skip_status_screen{};
    std::optional<std::string> custom_message_for_card_terms{};
    std::optional<PaymentMethodsConfigValue> custom_message_for_payment_method_types{};
    std::optional<std::string> payment_button_colour{};
    std::optional<std::string> payment_button_text_colour{};
    std::optional<std::string> background_colour{};
    std::optional<std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>
        sdk_ui_rules{};
    bool enable_button_only_on_form_ready{};
    std::optional<std::string> payment_form_header_text{};
    std::optional<PaymentLinkSdkLabelTypeValue> payment_form_label_type{};
    std::optional<PaymentLinkShowSdkTermsValue> show_card_terms{};
    std::optional<bool> is_setup_mandate_flow{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<FutureUsageValue> setup_future_usage_applied{};
    std::optional<std::string> color_icon_card_cvc_error{};
    std::optional<bool> show_merchant_name{};
    std::optional<std::string> payment_methods_separator_text{};
    std::size_t size{};
    std::int64_t total_count{};
    std::vector<serde::Value> data{};
    std::optional<PrimitiveDateTimeValue> created{};
    bool redirect{};
    std::optional<std::uint32_t> redirect_delay_seconds{};
    std::optional<GlobalPaymentIdValue> starting_after{};
    std::optional<GlobalPaymentIdValue> ending_before{};
    std::optional<PrimitiveDateTimeValue> created_lt{};
    std::optional<PrimitiveDateTimeValue> created_gt{};
    std::optional<PrimitiveDateTimeValue> created_lte{};
    std::optional<PrimitiveDateTimeValue> created_gte{};
    std::optional<uuids::uuid> merchant_connector_id{};
    SortOn order_on{};
    SortBy order_by{};
    std::optional<std::string> merchant_order_reference_id{};
    std::vector<ResponsePaymentMethodTypesForPayments> payment_methods_enabled{};
    std::optional<std::vector<CustomerPaymentMethodResponseItemValue>> customer_payment_methods{};
    DisplayAmountOnSdk display_amount{};
    SdkNextAction sdk_next_action{};
    std::optional<SdkInformation> sdk_information{};
    DeviceChannel device_channel{};
    std::optional<ThreeDsCompletionIndicator> threeds_method_comp_ind{};
    std::optional<CustomerDetailsResponse> customer{};
    std::optional<std::string> connector_payment_id{};
    std::optional<std::string> connector_response_reference_id{};
    std::int16_t attempt_count{};
    std::optional<std::string> cancellation_reason{};
    std::optional<StatementDescriptorValue> statement_descriptor{};
    std::vector<PaymentMethodTypeValue> allowed_payment_method_types{};
    std::optional<std::int32_t> authorization_count{};
    std::optional<PrimitiveDateTimeValue> modified_at{};
    bool is_split_payment{};
    std::optional<SantanderPixAutomaticoReceiverDetails> receiver_details{};
    std::optional<PrimitiveDateTimeValue> mandate_execution_date{};
    std::optional<bool> auto_adjust_date{};
    std::optional<bool> retry_policy{};
    std::optional<SantanderMandateDetails> mandate_details{};
    std::optional<PaymentIntentStateMetadataValue> state_metadata{};
    std::optional<std::string> business_label{};
    std::optional<CountryAlpha2Value> business_country{};
    std::optional<std::string> business_sub_label{};
    std::optional<PrimitiveDateTimeValue> updated{};
    std::optional<ExtendedAuthorizationAppliedBoolValue> extended_authorization_applied{};
    std::optional<PrimitiveDateTimeValue> extended_authorization_last_applied_at{};
    std::optional<PrimitiveDateTimeValue> capture_before{};
    std::optional<MitCategoryValue> mit_category{};
    std::optional<TokenizationValue> tokenization{};
    std::optional<bool> force_3ds_challenge{};
    std::optional<bool> force_3ds_challenge_trigger{};
    std::optional<std::string> issuer_error_code{};
    std::optional<std::string> issuer_error_message{};
    std::optional<bool> is_iframe_redirection_enabled{};
    std::optional<PaymentChannelValue> payment_channel{};
    std::optional<EnablePartialAuthorizationBoolValue> enable_partial_authorization{};
    std::optional<EnableOvercaptureBoolValue> enable_overcapture{};
    std::optional<OvercaptureEnabledBoolValue> is_overcapture_enabled{};
    std::optional<bool> is_stored_credential{};
    std::optional<RequestExtendedAuthorizationBoolValue> request_extended_authorization{};
    std::optional<BillingDescriptorValue> billing_descriptor{};
    std::optional<PartnerMerchantIdentifierDetailsValue> partner_merchant_identifier_details{};
    std::optional<InstallmentDataValue> installment_data{};
    std::optional<std::string> sender_payment_instrument_id{};
    std::optional<std::vector<InstallmentOptionValue>> installment_options{};
    std::optional<PrimitiveDateTimeValue> last_attempt_at{};
    SecretInfoToInitiateSdk secrets{};
    Cryptogram authentication_cryptogram{};
    std::string ds_trans_id{};
    std::optional<ExemptionIndicatorValue> exemption_indicator{};
    std::optional<NetworkParams> network_params{};
    std::optional<ApiUnifiedErrorDetails> unified_details{};
    std::optional<ApiIssuerErrorDetails> issuer_details{};
    std::optional<ApiConnectorErrorDetails> connector_details{};
    std::optional<std::string> query{};
    std::optional<SecretSerdeValueValue> order{};
    std::optional<std::vector<std::string>> card_last_4{};
    std::optional<std::vector<std::string>> active_attempt_id{};
    std::optional<std::vector<RoutingApproachValue>> routing_approach{};
    std::optional<std::vector<std::string>> refunds_status{};
    std::optional<std::vector<std::string>> dispute_status{};
    std::vector<std::string> client_source{};
    std::vector<std::string> client_version{};
    std::optional<std::vector<bool>> first_attempt{};
    std::optional<EmailValue> customer_email{};
    std::size_t count{};
    std::optional<PaymentMethodData> payment_method_data{};
    std::optional<bool> refund_uncaptured_amount{};
    std::optional<std::string> statement_descriptor_suffix{};
    std::optional<std::string> statement_descriptor_prefix{};
    std::optional<CaptureFeatureMetadataValue> feature_metadata{};
    std::optional<Address> shipping{};
    std::optional<AmountDetails> amount_details{};
    std::optional<RoutingIdValue> routing_algorithm_id{};
    std::optional<Address> billing{};
    std::optional<CustomerDetails> customer_details{};
    std::optional<PresenceOfCustomerDuringPaymentValue> customer_present{};
    std::optional<MitExemptionRequestValue> apply_mit_exemption{};
    std::optional<EligibilityOfferDetails> offer_details{};
    std::optional<BrowserInformation> browser_info{};
    std::optional<MerchantConnectorAccountIdValue> billing_merchant_connector_id{};
    std::optional<MerchantConnectorAccountIdValue> payment_merchant_connector_id{};
    std::optional<std::string> merchant_reference_billing_connector_id{};
    std::optional<std::string> merchant_reference_payment_connector_id{};
    PaymentMethodTypeValue payment_method_sub_type{};
    std::optional<PrimitiveDateTimeValue> transaction_created_at{};
    std::optional<uuids::uuid> connector_customer_id{};
    PrimitiveDateTimeValue billing_started_at{};
    bool enabled_saved_payment_method{};
    PaymentLinkDetails payment_link_details{};
    std::optional<SecretSerdeValueValue> payment_token{};
    std::optional<PaymentIdValue> verify_id{};
    std::optional<std::string> mandate_id{};
    std::optional<serde::Value> connector_metadata{};
    std::optional<std::string> processor_payment_method_token{};
    std::optional<std::uint16_t> retry_count{};
    std::optional<PrimitiveDateTimeValue> invoice_next_billing_time{};
    std::optional<PrimitiveDateTimeValue> invoice_billing_started_at_time{};
    TriggeredByValue triggered_by{};
    std::optional<StandardisedCodeValue> standardised_error_code{};
    std::optional<std::vector<SplitPaymentMethodDataRequest>> split_payment_method_data{};
    std::optional<UrlValue> webhook_url{};
    std::optional<bool> enable_avs_check{};
    std::optional<bool> enable_account_name_verification{};
    std::optional<serde::Value> routing{};
    std::optional<PrimitiveDateTimeValue> capture_on{};
    std::optional<std::string> statement_descriptor_name{};
    std::vector<PaymentAttemptResponse> payment_attempt_list{};
    std::optional<FeatureMetadata> payment_intent_feature_metadata{};
    std::optional<PaymentAttemptFeatureMetadata> payment_attempt_feature_metadata{};
    std::optional<std::vector<PaymentAttemptResponse>> attempts{};
    std::optional<MinorUnitValue> amount_received{};
    std::optional<InitiatorValue> initiator{};
    std::optional<PaymentMethodListResultValue> payment_method_list{};
    std::optional<SessionTokensResult> session_tokens{};
    std::optional<std::vector<RefundResponseValue>> refunds{};
    std::optional<std::vector<DisputeResponsePaymentsRetrieveValue>> disputes{};
    std::optional<std::vector<CaptureResponse>> captures{};
    std::optional<CaptureMethodValue> capture_method_applied{};
    std::optional<std::string> connector_label{};
    std::optional<bool> manual_retry_allowed{};
    std::optional<FrmMessage> frm_message{};
    std::optional<ConnectorMetadataResponse> connector_response_metadata{};
    std::optional<PaymentLinkResponse> payment_link{};
    std::optional<AppliedOffer> applied_offer{};
    std::optional<std::string> merchant_decision{};
    std::optional<bool> incremental_authorization_allowed{};
    std::optional<std::vector<IncrementalAuthorizationResponse>> incremental_authorizations{};
    std::optional<ExternalAuthenticationDetailsResponse> external_authentication_details{};
    std::optional<bool> external_3ds_authentication_attempted{};
    std::optional<PrimitiveDateTimeValue> expires_on{};
    std::optional<std::string> fingerprint{};
    std::optional<FingerprintTypeValue> fingerprint_type{};
    std::optional<std::string> payment_account_reference{};
    std::optional<ConnectorChargeResponseDataValue> split_payments{};
    std::optional<SecretSerdeValueValue> frm_metadata{};
    std::optional<std::string> connector_mandate_id{};
    std::optional<SecretValue> whole_connector_response{};
    std::optional<bool> is_account_funded_transaction{};
    std::optional<MaskedRecipientDetailsValue> recipient_details{};
    std::optional<PaymentMethodTokenizationDetails> payment_method_tokenization_details{};
    GooglePayDetailsWrapper google_pay{};
    std::optional<std::string> start{};
    std::optional<std::string> end{};
    std::optional<bool> enabled{};
    TransactionStatusValue trans_status{};

    /** @brief Reflection source; every entry names a plain public data member. */
    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Payments>::audit_metadata(),
            core::behavior::Query<Payments>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &Payments::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"pay_currency", &Payments::pay_currency, serde::FieldOptions{}>{},
                serde::FieldMeta<"network", &Payments::network, serde::FieldOptions{}>{},
                serde::FieldMeta<"device_type", &Payments::device_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"device_brand", &Payments::device_brand, serde::FieldOptions{}>{},
                serde::FieldMeta<"device_os", &Payments::device_os, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"device_display", &Payments::device_display, serde::FieldOptions{}>{},
                serde::FieldMeta<"code", &Payments::code, serde::FieldOptions{}>{},
                serde::FieldMeta<"message", &Payments::message, serde::FieldOptions{}>{},
                serde::FieldMeta<"reason", &Payments::reason, serde::FieldOptions{}>{},
                serde::FieldMeta<"unified_code", &Payments::unified_code, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unified_message",
                    &Payments::unified_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_advice_code",
                    &Payments::network_advice_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_decline_code",
                    &Payments::network_decline_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_error_message",
                    &Payments::network_error_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payload", &Payments::payload, serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_name", &Payments::frm_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "frm_transaction_id",
                    &Payments::frm_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "frm_transaction_type",
                    &Payments::frm_transaction_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_status", &Payments::frm_status, serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_score", &Payments::frm_score, serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_reason", &Payments::frm_reason, serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_error", &Payments::frm_error, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sdk_authorization",
                    &Payments::sdk_authorization,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_type", &Payments::payment_type, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"session_token", &Payments::session_token, serde::FieldOptions{}>{},
                serde::FieldMeta<"session_id", &Payments::session_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "offer_quote_ids",
                    &Payments::offer_quote_ids,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "open_banking_session_token",
                    &Payments::open_banking_session_token,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"error", &Payments::error, serde::FieldOptions{}>{},
                serde::FieldMeta<"link", &Payments::link, serde::FieldOptions{}>{},
                serde::FieldMeta<"secure_link", &Payments::secure_link, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_link_id",
                    &Payments::payment_link_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "status_with_count",
                    &Payments::status_with_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"force_sync", &Payments::force_sync, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "expand_attempts",
                    &Payments::expand_attempts,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"param", &Payments::param, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "return_raw_connector_response",
                    &Payments::return_raw_connector_response,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"delay_in_secs", &Payments::delay_in_secs, serde::FieldOptions{}>{},
                serde::FieldMeta<"frequency", &Payments::frequency, serde::FieldOptions{}>{},
                serde::FieldMeta<"poll_id", &Payments::poll_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"client_secret", &Payments::client_secret, serde::FieldOptions{}>{},
                serde::FieldMeta<"processor", &Payments::processor, serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_uri", &Payments::sdk_uri, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_country",
                    &Payments::billing_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"url", &Payments::url, serde::FieldOptions{}>{},
                serde::FieldMeta<"method", &Payments::method, serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &Payments::email, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"account_number", &Payments::account_number, serde::FieldOptions{}>{},
                serde::FieldMeta<"bank_name", &Payments::bank_name, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"routing_number", &Payments::routing_number, serde::FieldOptions{}>{},
                serde::FieldMeta<"swift_code", &Payments::swift_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_issuer", &Payments::card_issuer, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_network", &Payments::card_network, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_type", &Payments::card_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_issuing_country",
                    &Payments::card_issuing_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"bank_code", &Payments::bank_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"last4", &Payments::last4, serde::FieldOptions{}>{},
                serde::FieldMeta<"token_isin", &Payments::token_isin, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "token_exp_month",
                    &Payments::token_exp_month,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"token_exp_year", &Payments::token_exp_year, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_holder_name",
                    &Payments::card_holder_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"par", &Payments::par, serde::FieldOptions{}>{},
                serde::FieldMeta<"first_name", &Payments::first_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"last_name", &Payments::last_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"order_amount", &Payments::order_amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &Payments::currency, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"shipping_cost", &Payments::shipping_cost, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "order_tax_amount",
                    &Payments::order_tax_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "skip_external_tax_calculation",
                    &Payments::skip_external_tax_calculation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "skip_surcharge_calculation",
                    &Payments::skip_surcharge_calculation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge_amount",
                    &Payments::surcharge_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "tax_on_surcharge",
                    &Payments::tax_on_surcharge,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "external_tax_calculation",
                    &Payments::external_tax_calculation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge_calculation",
                    &Payments::surcharge_calculation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "amount_captured",
                    &Payments::amount_captured,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &Payments::name, serde::FieldOptions{}>{},
                serde::FieldMeta<"advice_code", &Payments::advice_code, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"advice_message", &Payments::advice_message, serde::FieldOptions{}>{},
                serde::FieldMeta<"category", &Payments::category, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "standardised_code",
                    &Payments::standardised_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"description", &Payments::description, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "user_guidance_message",
                    &Payments::user_guidance_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recommended_action",
                    &Payments::recommended_action,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "offer_engine_merchant_id",
                    &Payments::offer_engine_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "offer_engine_txn_id",
                    &Payments::offer_engine_txn_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"offer_id", &Payments::offer_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"offer_amount", &Payments::offer_amount, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"authentication", &Payments::authentication, serde::FieldOptions{}>{},
                serde::FieldMeta<"color_depth", &Payments::color_depth, serde::FieldOptions{}>{},
                serde::FieldMeta<"java_enabled", &Payments::java_enabled, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "java_script_enabled",
                    &Payments::java_script_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"language", &Payments::language, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"screen_height", &Payments::screen_height, serde::FieldOptions{}>{},
                serde::FieldMeta<"screen_width", &Payments::screen_width, serde::FieldOptions{}>{},
                serde::FieldMeta<"time_zone", &Payments::time_zone, serde::FieldOptions{}>{},
                serde::FieldMeta<"ip_address", &Payments::ip_address, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"accept_header", &Payments::accept_header, serde::FieldOptions{}>{},
                serde::FieldMeta<"user_agent", &Payments::user_agent, serde::FieldOptions{}>{},
                serde::FieldMeta<"os_type", &Payments::os_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"os_version", &Payments::os_version, serde::FieldOptions{}>{},
                serde::FieldMeta<"device_model", &Payments::device_model, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "accept_language",
                    &Payments::accept_language,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"referer", &Payments::referer, serde::FieldOptions{}>{},
                serde::FieldMeta<"capture_id", &Payments::capture_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Payments::status, serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &Payments::amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"connector", &Payments::connector, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authorized_attempt_id",
                    &Payments::authorized_attempt_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_capture_id",
                    &Payments::connector_capture_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "capture_sequence",
                    &Payments::capture_sequence,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"error_message", &Payments::error_message, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_code", &Payments::error_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_reason", &Payments::error_reason, serde::FieldOptions{}>{},
                serde::FieldMeta<"reference_id", &Payments::reference_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_subtype", &Payments::card_subtype, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_segment_type",
                    &Payments::card_segment_type,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"funding_source", &Payments::funding_source, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_isin", &Payments::card_isin, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_extended_bin",
                    &Payments::card_extended_bin,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_exp_month", &Payments::card_exp_month, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_exp_year", &Payments::card_exp_year, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_checks", &Payments::payment_checks, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_data",
                    &Payments::authentication_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"auth_code", &Payments::auth_code, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"cavv_algorithm", &Payments::cavv_algorithm, serde::FieldOptions{}>{},
                serde::FieldMeta<"cb_exemption", &Payments::cb_exemption, serde::FieldOptions{}>{},
                serde::FieldMeta<"cb_score", &Payments::cb_score, serde::FieldOptions{}>{},
                serde::FieldMeta<"dpa_id", &Payments::dpa_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"dpa_name", &Payments::dpa_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"locale", &Payments::locale, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_brands", &Payments::card_brands, serde::FieldOptions{}>{},
                serde::FieldMeta<"acquirer_bin", &Payments::acquirer_bin, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_merchant_id",
                    &Payments::acquirer_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_category_code",
                    &Payments::merchant_category_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_country_code",
                    &Payments::merchant_country_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_amount",
                    &Payments::transaction_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_currency_code",
                    &Payments::transaction_currency_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"phone_number", &Payments::phone_number, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Payments::phone_country_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"provider", &Payments::provider, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"dpa_client_id", &Payments::dpa_client_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"details", &Payments::details, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_transaction_id",
                    &Payments::merchant_transaction_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"correlation_id", &Payments::correlation_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"x_src_flow_id", &Payments::x_src_flow_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "encrypted_payload",
                    &Payments::encrypted_payload,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"phone", &Payments::phone, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "tax_registration_id",
                    &Payments::tax_registration_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "document_details",
                    &Payments::document_details,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"date_of_birth", &Payments::date_of_birth, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_document_details",
                    &Payments::customer_document_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"iframe_url", &Payments::iframe_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"timeout_ms", &Payments::timeout_ms, serde::FieldOptions{}>{},
                serde::FieldMeta<"net_amount", &Payments::net_amount, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"document_type", &Payments::document_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "document_number",
                    &Payments::document_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"total_amount", &Payments::total_amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_number", &Payments::card_number, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_cvc", &Payments::card_cvc, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_issuing_country_code",
                    &Payments::card_issuing_country_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"nick_name", &Payments::nick_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_bin", &Payments::card_bin, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"offer_quote_id", &Payments::offer_quote_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"title", &Payments::title, serde::FieldOptions{}>{},
                serde::FieldMeta<"line1", &Payments::line1, serde::FieldOptions{}>{},
                serde::FieldMeta<"line2", &Payments::line2, serde::FieldOptions{}>{},
                serde::FieldMeta<"line3", &Payments::line3, serde::FieldOptions{}>{},
                serde::FieldMeta<"state", &Payments::state, serde::FieldOptions{}>{},
                serde::FieldMeta<"zip", &Payments::zip, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_flow",
                    &Payments::authentication_flow,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "electronic_commerce_indicator",
                    &Payments::electronic_commerce_indicator,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "ds_transaction_id",
                    &Payments::ds_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"version", &Payments::version, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "challenge_cancel_code",
                    &Payments::challenge_cancel_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "trans_status_reason",
                    &Payments::trans_status_reason,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"min_value", &Payments::min_value, serde::FieldOptions{}>{},
                serde::FieldMeta<"max_value", &Payments::max_value, serde::FieldOptions{}>{},
                serde::FieldMeta<"value_type", &Payments::value_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"time", &Payments::time, serde::FieldOptions{}>{},
                serde::FieldMeta<"pix_key", &Payments::pix_key, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authorization_id",
                    &Payments::authorization_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "previously_authorized_amount",
                    &Payments::previously_authorized_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "max_partial_payments",
                    &Payments::max_partial_payments,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "number_of_installments",
                    &Payments::number_of_installments,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_frequency",
                    &Payments::billing_frequency,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "accepted_countries",
                    &Payments::accepted_countries,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "accepted_currencies",
                    &Payments::accepted_currencies,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recurring_enabled",
                    &Payments::recurring_enabled,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_networks", &Payments::card_networks, serde::FieldOptions{}>{},
                serde::FieldMeta<"start_date", &Payments::start_date, serde::FieldOptions{}>{},
                serde::FieldMeta<"end_date", &Payments::end_date, serde::FieldOptions{}>{},
                serde::FieldMeta<"metadata", &Payments::metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "update_mandate_id",
                    &Payments::update_mandate_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_acceptance",
                    &Payments::customer_acceptance,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"mandate_type", &Payments::mandate_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "language_preference",
                    &Payments::language_preference,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "consent_data_required",
                    &Payments::consent_data_required,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"reference", &Payments::reference, serde::FieldOptions{}>{},
                serde::FieldMeta<"entity", &Payments::entity, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"network_token", &Payments::network_token, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "token_cryptogram",
                    &Payments::token_cryptogram,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"eci", &Payments::eci, serde::FieldOptions{}>{},
                serde::FieldMeta<"product_name", &Payments::product_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"quantity", &Payments::quantity, serde::FieldOptions{}>{},
                serde::FieldMeta<"tax_rate", &Payments::tax_rate, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_tax_amount",
                    &Payments::total_tax_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "requires_shipping",
                    &Payments::requires_shipping,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "product_img_link",
                    &Payments::product_img_link,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"product_id", &Payments::product_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"sub_category", &Payments::sub_category, serde::FieldOptions{}>{},
                serde::FieldMeta<"brand", &Payments::brand, serde::FieldOptions{}>{},
                serde::FieldMeta<"product_type", &Payments::product_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "product_tax_code",
                    &Payments::product_tax_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"sku", &Payments::sku, serde::FieldOptions{}>{},
                serde::FieldMeta<"upc", &Payments::upc, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"commodity_code", &Payments::commodity_code, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unit_of_measure",
                    &Payments::unit_of_measure,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"discount_name", &Payments::discount_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unit_discount_amount",
                    &Payments::unit_discount_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "discount_percentage",
                    &Payments::discount_percentage,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"discount_type", &Payments::discount_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"balance", &Payments::balance, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "applicable_amount",
                    &Payments::applicable_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"klarna_sdk", &Payments::klarna_sdk, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "amount_to_capture",
                    &Payments::amount_to_capture,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "amount_capturable",
                    &Payments::amount_capturable,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_intent_id",
                    &Payments::payment_intent_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"theme_config", &Payments::theme_config, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &Payments::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_id", &Payments::payment_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_method", &Payments::payment_method, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Payments::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_type",
                    &Payments::authentication_type,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"card_discovery", &Payments::card_discovery, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_id",
                    &Payments::payment_method_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_status",
                    &Payments::payment_method_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "psp_tokenization",
                    &Payments::psp_tokenization,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_tokenization",
                    &Payments::network_tokenization,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_transaction_id",
                    &Payments::network_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_transaction_link_id",
                    &Payments::network_transaction_link_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_eligible_for_mit_payment",
                    &Payments::is_eligible_for_mit_payment,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_processing_certificate",
                    &Payments::payment_processing_certificate,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_processing_certificate_key",
                    &Payments::payment_processing_certificate_key,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "expand_captures",
                    &Payments::expand_captures,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "all_keys_required",
                    &Payments::all_keys_required,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_connector_details",
                    &Payments::merchant_connector_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"tax_amount", &Payments::tax_amount, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge_percentage",
                    &Payments::surcharge_percentage,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"error_details", &Payments::error_details, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_status",
                    &Payments::transaction_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"acs_url", &Payments::acs_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "challenge_request",
                    &Payments::challenge_request,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "challenge_request_key",
                    &Payments::challenge_request_key,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acs_reference_number",
                    &Payments::acs_reference_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"acs_trans_id", &Payments::acs_trans_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_dsserver_trans_id",
                    &Payments::three_dsserver_trans_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acs_signed_content",
                    &Payments::acs_signed_content,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_requestor_url",
                    &Payments::three_ds_requestor_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_requestor_app_url",
                    &Payments::three_ds_requestor_app_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "eligible_statuses",
                    &Payments::eligible_statuses,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"intent_status", &Payments::intent_status, serde::FieldOptions{}>{},
                serde::FieldMeta<"attempt_id", &Payments::attempt_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"attempt_status", &Payments::attempt_status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Payments::connector_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "update_amount_captured",
                    &Payments::update_amount_captured,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"transaction_id", &Payments::transaction_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"order_id", &Payments::order_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"resource_id", &Payments::resource_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"wallets", &Payments::wallets, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"vault_details", &Payments::vault_details, serde::FieldOptions{}>{},
                serde::FieldMeta<"bin_number", &Payments::bin_number, serde::FieldOptions{}>{},
                serde::FieldMeta<"last_four", &Payments::last_four, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Payments::merchant_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"next_retry", &Payments::next_retry, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_subtype",
                    &Payments::payment_method_subtype,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_experience",
                    &Payments::payment_experience,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "extra_information",
                    &Payments::extra_information,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "required_fields",
                    &Payments::required_fields,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge_details",
                    &Payments::surcharge_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "processor_merchant_id",
                    &Payments::processor_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Payments::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"link_to_pay", &Payments::link_to_pay, serde::FieldOptions{}>{},
                serde::FieldMeta<"expiry", &Payments::expiry, serde::FieldOptions{}>{},
                serde::FieldMeta<"date", &Payments::date, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "validity_after_expiration",
                    &Payments::validity_after_expiration,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_app_id", &Payments::sdk_app_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_enc_data", &Payments::sdk_enc_data, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sdk_ephem_pub_key",
                    &Payments::sdk_ephem_pub_key,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_trans_id", &Payments::sdk_trans_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sdk_reference_number",
                    &Payments::sdk_reference_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sdk_max_timeout",
                    &Payments::sdk_max_timeout,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_type", &Payments::sdk_type, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"device_details", &Payments::device_details, serde::FieldOptions{}>{},
                serde::FieldMeta<"next_action", &Payments::next_action, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_authentication_url",
                    &Payments::three_ds_authentication_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_authorize_url",
                    &Payments::three_ds_authorize_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_method_details",
                    &Payments::three_ds_method_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"poll_config", &Payments::poll_config, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "message_version",
                    &Payments::message_version,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "directory_server_id",
                    &Payments::directory_server_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_connector",
                    &Payments::three_ds_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"vpa_id", &Payments::vpa_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"upi_source", &Payments::upi_source, serde::FieldOptions{}>{},
                serde::FieldMeta<"app_name", &Payments::app_name, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"internal_vault", &Payments::internal_vault, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "external_vault_details",
                    &Payments::external_vault_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "external_vault_id",
                    &Payments::external_vault_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_env", &Payments::sdk_env, serde::FieldOptions{}>{},
                serde::FieldMeta<"vault_id", &Payments::vault_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"environment", &Payments::environment, serde::FieldOptions{}>{},
                serde::FieldMeta<"entry_date", &Payments::entry_date, serde::FieldOptions{}>{},
                serde::FieldMeta<"expires_at", &Payments::expires_at, serde::FieldOptions{}>{},
                serde::FieldMeta<"expiry_date", &Payments::expiry_date, serde::FieldOptions{}>{},
                serde::FieldMeta<"download_url", &Payments::download_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "instructions_url",
                    &Payments::instructions_url,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"digitable_line", &Payments::digitable_line, serde::FieldOptions{}>{},
                serde::FieldMeta<"barcode", &Payments::barcode, serde::FieldOptions{}>{},
                serde::FieldMeta<"qr_code_url", &Payments::qr_code_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"raw_qr_data", &Payments::raw_qr_data, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_from_timestamp",
                    &Payments::display_from_timestamp,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_to_timestamp",
                    &Payments::display_to_timestamp,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"address", &Payments::address, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_details",
                    &Payments::network_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "uplifted_offer_quote_ids",
                    &Payments::uplifted_offer_quote_ids,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "eligible_offers",
                    &Payments::eligible_offers,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recurring_details",
                    &Payments::recurring_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"confirm", &Payments::confirm, serde::FieldOptions{}>{},
                serde::FieldMeta<"customer_id", &Payments::customer_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"mandate_data", &Payments::mandate_data, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "setup_future_usage",
                    &Payments::setup_future_usage,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"off_session", &Payments::off_session, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cartes_bancaires",
                    &Payments::cartes_bancaires,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"on", &Payments::on, serde::FieldOptions{}>{},
                serde::FieldMeta<"by", &Payments::by, serde::FieldOptions{}>{},
                serde::FieldMeta<"pub_key", &Payments::pub_key, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"session_expiry", &Payments::session_expiry, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"merchant_logo", &Payments::merchant_logo, serde::FieldOptions{}>{},
                serde::FieldMeta<"return_url", &Payments::return_url, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"merchant_name", &Payments::merchant_name, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"order_details", &Payments::order_details, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "max_items_visible_after_collapse",
                    &Payments::max_items_visible_after_collapse,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"theme", &Payments::theme, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_description",
                    &Payments::merchant_description,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_layout", &Payments::sdk_layout, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_sdk_only",
                    &Payments::display_sdk_only,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "hide_card_nickname_field",
                    &Payments::hide_card_nickname_field,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "show_card_form_by_default",
                    &Payments::show_card_form_by_default,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_details",
                    &Payments::transaction_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "background_image",
                    &Payments::background_image,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"details_layout", &Payments::details_layout, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "branding_visibility",
                    &Payments::branding_visibility,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_button_text",
                    &Payments::payment_button_text,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "skip_status_screen",
                    &Payments::skip_status_screen,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "custom_message_for_card_terms",
                    &Payments::custom_message_for_card_terms,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "custom_message_for_payment_method_types",
                    &Payments::custom_message_for_payment_method_types,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_button_colour",
                    &Payments::payment_button_colour,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_button_text_colour",
                    &Payments::payment_button_text_colour,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "background_colour",
                    &Payments::background_colour,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_ui_rules", &Payments::sdk_ui_rules, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enable_button_only_on_form_ready",
                    &Payments::enable_button_only_on_form_ready,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_form_header_text",
                    &Payments::payment_form_header_text,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_form_label_type",
                    &Payments::payment_form_label_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "show_card_terms",
                    &Payments::show_card_terms,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_setup_mandate_flow",
                    &Payments::is_setup_mandate_flow,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"capture_method", &Payments::capture_method, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "setup_future_usage_applied",
                    &Payments::setup_future_usage_applied,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "color_icon_card_cvc_error",
                    &Payments::color_icon_card_cvc_error,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "show_merchant_name",
                    &Payments::show_merchant_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_methods_separator_text",
                    &Payments::payment_methods_separator_text,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"size", &Payments::size, serde::FieldOptions{}>{},
                serde::FieldMeta<"total_count", &Payments::total_count, serde::FieldOptions{}>{},
                serde::FieldMeta<"data", &Payments::data, serde::FieldOptions{}>{},
                serde::FieldMeta<"created", &Payments::created, serde::FieldOptions{}>{},
                serde::FieldMeta<"redirect", &Payments::redirect, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "redirect_delay_seconds",
                    &Payments::redirect_delay_seconds,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"starting_after", &Payments::starting_after, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"ending_before", &Payments::ending_before, serde::FieldOptions{}>{},
                serde::FieldMeta<"created_lt", &Payments::created_lt, serde::FieldOptions{}>{},
                serde::FieldMeta<"created_gt", &Payments::created_gt, serde::FieldOptions{}>{},
                serde::FieldMeta<"created_lte", &Payments::created_lte, serde::FieldOptions{}>{},
                serde::FieldMeta<"created_gte", &Payments::created_gte, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Payments::merchant_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"order_on", &Payments::order_on, serde::FieldOptions{}>{},
                serde::FieldMeta<"order_by", &Payments::order_by, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_order_reference_id",
                    &Payments::merchant_order_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_methods_enabled",
                    &Payments::payment_methods_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_payment_methods",
                    &Payments::customer_payment_methods,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"display_amount", &Payments::display_amount, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sdk_next_action",
                    &Payments::sdk_next_action,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sdk_information",
                    &Payments::sdk_information,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"device_channel", &Payments::device_channel, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "threeds_method_comp_ind",
                    &Payments::threeds_method_comp_ind,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"customer", &Payments::customer, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_payment_id",
                    &Payments::connector_payment_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_response_reference_id",
                    &Payments::connector_response_reference_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"attempt_count", &Payments::attempt_count, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cancellation_reason",
                    &Payments::cancellation_reason,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "statement_descriptor",
                    &Payments::statement_descriptor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "allowed_payment_method_types",
                    &Payments::allowed_payment_method_types,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authorization_count",
                    &Payments::authorization_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"modified_at", &Payments::modified_at, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_split_payment",
                    &Payments::is_split_payment,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "receiver_details",
                    &Payments::receiver_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "mandate_execution_date",
                    &Payments::mandate_execution_date,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "auto_adjust_date",
                    &Payments::auto_adjust_date,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"retry_policy", &Payments::retry_policy, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "mandate_details",
                    &Payments::mandate_details,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"state_metadata", &Payments::state_metadata, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"business_label", &Payments::business_label, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_country",
                    &Payments::business_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_sub_label",
                    &Payments::business_sub_label,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"updated", &Payments::updated, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "extended_authorization_applied",
                    &Payments::extended_authorization_applied,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "extended_authorization_last_applied_at",
                    &Payments::extended_authorization_last_applied_at,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"capture_before", &Payments::capture_before, serde::FieldOptions{}>{},
                serde::FieldMeta<"mit_category", &Payments::mit_category, serde::FieldOptions{}>{},
                serde::FieldMeta<"tokenization", &Payments::tokenization, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "force_3ds_challenge",
                    &Payments::force_3ds_challenge,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "force_3ds_challenge_trigger",
                    &Payments::force_3ds_challenge_trigger,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "issuer_error_code",
                    &Payments::issuer_error_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "issuer_error_message",
                    &Payments::issuer_error_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_iframe_redirection_enabled",
                    &Payments::is_iframe_redirection_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_channel",
                    &Payments::payment_channel,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enable_partial_authorization",
                    &Payments::enable_partial_authorization,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enable_overcapture",
                    &Payments::enable_overcapture,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_overcapture_enabled",
                    &Payments::is_overcapture_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_stored_credential",
                    &Payments::is_stored_credential,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "request_extended_authorization",
                    &Payments::request_extended_authorization,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_descriptor",
                    &Payments::billing_descriptor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "partner_merchant_identifier_details",
                    &Payments::partner_merchant_identifier_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "installment_data",
                    &Payments::installment_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sender_payment_instrument_id",
                    &Payments::sender_payment_instrument_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "installment_options",
                    &Payments::installment_options,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "last_attempt_at",
                    &Payments::last_attempt_at,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"secrets", &Payments::secrets, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_cryptogram",
                    &Payments::authentication_cryptogram,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"ds_trans_id", &Payments::ds_trans_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "exemption_indicator",
                    &Payments::exemption_indicator,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"network_params", &Payments::network_params, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unified_details",
                    &Payments::unified_details,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"issuer_details", &Payments::issuer_details, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_details",
                    &Payments::connector_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"query", &Payments::query, serde::FieldOptions{}>{},
                serde::FieldMeta<"order", &Payments::order, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_last_4", &Payments::card_last_4, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "active_attempt_id",
                    &Payments::active_attempt_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_approach",
                    &Payments::routing_approach,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"refunds_status", &Payments::refunds_status, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"dispute_status", &Payments::dispute_status, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"client_source", &Payments::client_source, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"client_version", &Payments::client_version, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"first_attempt", &Payments::first_attempt, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"customer_email", &Payments::customer_email, serde::FieldOptions{}>{},
                serde::FieldMeta<"count", &Payments::count, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Payments::payment_method_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "refund_uncaptured_amount",
                    &Payments::refund_uncaptured_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "statement_descriptor_suffix",
                    &Payments::statement_descriptor_suffix,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "statement_descriptor_prefix",
                    &Payments::statement_descriptor_prefix,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "feature_metadata",
                    &Payments::feature_metadata,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"shipping", &Payments::shipping, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"amount_details", &Payments::amount_details, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_algorithm_id",
                    &Payments::routing_algorithm_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"billing", &Payments::billing, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_details",
                    &Payments::customer_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_present",
                    &Payments::customer_present,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "apply_mit_exemption",
                    &Payments::apply_mit_exemption,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"offer_details", &Payments::offer_details, serde::FieldOptions{}>{},
                serde::FieldMeta<"browser_info", &Payments::browser_info, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_merchant_connector_id",
                    &Payments::billing_merchant_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_merchant_connector_id",
                    &Payments::payment_merchant_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_reference_billing_connector_id",
                    &Payments::merchant_reference_billing_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_reference_payment_connector_id",
                    &Payments::merchant_reference_payment_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_sub_type",
                    &Payments::payment_method_sub_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_created_at",
                    &Payments::transaction_created_at,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_customer_id",
                    &Payments::connector_customer_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_started_at",
                    &Payments::billing_started_at,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enabled_saved_payment_method",
                    &Payments::enabled_saved_payment_method,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_link_details",
                    &Payments::payment_link_details,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_token", &Payments::payment_token, serde::FieldOptions{}>{},
                serde::FieldMeta<"verify_id", &Payments::verify_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"mandate_id", &Payments::mandate_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_metadata",
                    &Payments::connector_metadata,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "processor_payment_method_token",
                    &Payments::processor_payment_method_token,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"retry_count", &Payments::retry_count, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "invoice_next_billing_time",
                    &Payments::invoice_next_billing_time,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "invoice_billing_started_at_time",
                    &Payments::invoice_billing_started_at_time,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"triggered_by", &Payments::triggered_by, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "standardised_error_code",
                    &Payments::standardised_error_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "split_payment_method_data",
                    &Payments::split_payment_method_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"webhook_url", &Payments::webhook_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enable_avs_check",
                    &Payments::enable_avs_check,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enable_account_name_verification",
                    &Payments::enable_account_name_verification,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"routing", &Payments::routing, serde::FieldOptions{}>{},
                serde::FieldMeta<"capture_on", &Payments::capture_on, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "statement_descriptor_name",
                    &Payments::statement_descriptor_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_attempt_list",
                    &Payments::payment_attempt_list,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_intent_feature_metadata",
                    &Payments::payment_intent_feature_metadata,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_attempt_feature_metadata",
                    &Payments::payment_attempt_feature_metadata,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"attempts", &Payments::attempts, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "amount_received",
                    &Payments::amount_received,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"initiator", &Payments::initiator, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_list",
                    &Payments::payment_method_list,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"session_tokens", &Payments::session_tokens, serde::FieldOptions{}>{},
                serde::FieldMeta<"refunds", &Payments::refunds, serde::FieldOptions{}>{},
                serde::FieldMeta<"disputes", &Payments::disputes, serde::FieldOptions{}>{},
                serde::FieldMeta<"captures", &Payments::captures, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "capture_method_applied",
                    &Payments::capture_method_applied,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_label",
                    &Payments::connector_label,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "manual_retry_allowed",
                    &Payments::manual_retry_allowed,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_message", &Payments::frm_message, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_response_metadata",
                    &Payments::connector_response_metadata,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_link", &Payments::payment_link, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"applied_offer", &Payments::applied_offer, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_decision",
                    &Payments::merchant_decision,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "incremental_authorization_allowed",
                    &Payments::incremental_authorization_allowed,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "incremental_authorizations",
                    &Payments::incremental_authorizations,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "external_authentication_details",
                    &Payments::external_authentication_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "external_3ds_authentication_attempted",
                    &Payments::external_3ds_authentication_attempted,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"expires_on", &Payments::expires_on, serde::FieldOptions{}>{},
                serde::FieldMeta<"fingerprint", &Payments::fingerprint, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "fingerprint_type",
                    &Payments::fingerprint_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_account_reference",
                    &Payments::payment_account_reference,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"split_payments", &Payments::split_payments, serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_metadata", &Payments::frm_metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_mandate_id",
                    &Payments::connector_mandate_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "whole_connector_response",
                    &Payments::whole_connector_response,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_account_funded_transaction",
                    &Payments::is_account_funded_transaction,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recipient_details",
                    &Payments::recipient_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_tokenization_details",
                    &Payments::payment_method_tokenization_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"google_pay", &Payments::google_pay, serde::FieldOptions{}>{},
                serde::FieldMeta<"start", &Payments::start, serde::FieldOptions{}>{},
                serde::FieldMeta<"end", &Payments::end, serde::FieldOptions{}>{},
                serde::FieldMeta<"enabled", &Payments::enabled, serde::FieldOptions{}>{},
                serde::FieldMeta<"trans_status", &Payments::trans_status, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "customer_details";
    }
};

} // namespace app::model::payments
