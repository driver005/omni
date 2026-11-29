module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:authentication;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::authentication {

class AcquirerDetails
{
public:
    void set_acquirer_bin(std::optional<std::string> value)
    {
        acquirer_bin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acquirer_bin() const noexcept
    {
        return acquirer_bin;
    }

    void set_acquirer_merchant_id(std::optional<std::string> value)
    {
        acquirer_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_acquirer_merchant_id() const noexcept
    {
        return acquirer_merchant_id;
    }

    void set_merchant_country_code(std::optional<std::string> value)
    {
        merchant_country_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_country_code() const noexcept
    {
        return merchant_country_code;
    }

    std::optional<std::string> acquirer_bin{};
    std::optional<std::string> acquirer_merchant_id{};
    std::optional<std::string> merchant_country_code{};
};

class AddressValue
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

class AuthenticationConnectorsValue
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

enum class AuthenticationEligibilityCheckData
{
    ClickToPay,
};

enum class AuthenticationEligibilityCheckResponseData
{
    ClickToPayEnrollmentStatus,
};

class AuthenticationIdValue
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

enum class AuthenticationPaymentMethodDataResponse
{
    CardData,
    NetworkTokenData,
};

enum class AuthenticationPaymentMethodType
{
    ClickToPay,
};

enum class AuthenticationSdkNextAction
{
    AwaitMerchantCallback,
    Deny,
    Proceed,
};

enum class AuthenticationSessionToken
{
    ClickToPay,
    NoSessionTokenReceived,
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

enum class AuthenticationVaultTokenData
{
    CardData,
    NetworkTokenData,
};

class BrowserInformationValue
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

class CustomerDetailsValue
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

class DeviceChannelValue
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

class EmailValue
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

class MasterCardEligibilityCheckData
{
public:
    void set_consumer_present(bool value)
    {
        consumer_present = std::move(value);
    }

    [[nodiscard]] const bool& get_consumer_present() const noexcept
    {
        return consumer_present;
    }

    void set_id_lookup_session_id(std::optional<std::string> value)
    {
        id_lookup_session_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_id_lookup_session_id() const noexcept
    {
        return id_lookup_session_id;
    }

    void set_last_used_card_timestamp(std::optional<std::string> value)
    {
        last_used_card_timestamp = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_last_used_card_timestamp() const noexcept
    {
        return last_used_card_timestamp;
    }

    bool consumer_present{};
    std::optional<std::string> id_lookup_session_id{};
    std::optional<std::string> last_used_card_timestamp{};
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

class MethodValue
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

class MinorUnitValue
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

class PaymentMethodDataValue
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

class PaymentMethodTypeValue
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

class PaymentMethodValue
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

class ProfileAcquirerIdValue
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

class ScaExemptionTypeValue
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

class SdkInformationValue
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

class ThreeDsCompletionIndicatorValue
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

class UrlValue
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

class ExternalThreeDsData
{
public:
    void set_authentication_cryptogram(std::optional<Cryptogram> value)
    {
        authentication_cryptogram = std::move(value);
    }

    [[nodiscard]] const std::optional<Cryptogram>& get_authentication_cryptogram() const noexcept
    {
        return authentication_cryptogram;
    }

    void set_ds_trans_id(std::optional<std::string> value)
    {
        ds_trans_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_ds_trans_id() const noexcept
    {
        return ds_trans_id;
    }

    void set_version(std::optional<SemanticVersionValue> value)
    {
        version = std::move(value);
    }

    [[nodiscard]] const std::optional<SemanticVersionValue>& get_version() const noexcept
    {
        return version;
    }

    void set_eci(std::optional<std::string> value)
    {
        eci = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_eci() const noexcept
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

    std::optional<Cryptogram> authentication_cryptogram{};
    std::optional<std::string> ds_trans_id{};
    std::optional<SemanticVersionValue> version{};
    std::optional<std::string> eci{};
    TransactionStatusValue transaction_status{};
};

class NextAction
{
public:
    void set_url(UrlValue value)
    {
        url = std::move(value);
    }

    [[nodiscard]] const UrlValue& get_url() const noexcept
    {
        return url;
    }

    void set_http_method(MethodValue value)
    {
        http_method = std::move(value);
    }

    [[nodiscard]] const MethodValue& get_http_method() const noexcept
    {
        return http_method;
    }

    UrlValue url{};
    MethodValue http_method{};
};

class VisaEligibilityCheckData
{
public:
    void set_consumer_present(bool value)
    {
        consumer_present = std::move(value);
    }

    [[nodiscard]] const bool& get_consumer_present() const noexcept
    {
        return consumer_present;
    }

    void set_consumer_status(std::optional<std::string> value)
    {
        consumer_status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_consumer_status() const noexcept
    {
        return consumer_status;
    }

    void set_custom_data(std::optional<SecretSerdeValueValue> value)
    {
        custom_data = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_custom_data() const noexcept
    {
        return custom_data;
    }

    bool consumer_present{};
    std::optional<std::string> consumer_status{};
    std::optional<SecretSerdeValueValue> custom_data{};
};

class AuthenticationDetails
{
public:
    void set_three_ds_data(std::optional<ExternalThreeDsData> value)
    {
        three_ds_data = std::move(value);
    }

    [[nodiscard]] const std::optional<ExternalThreeDsData>& get_three_ds_data() const noexcept
    {
        return three_ds_data;
    }

    std::optional<ExternalThreeDsData> three_ds_data{};
};

enum class AuthenticationPaymentMethodData
{
    ClickToPayDetails,
};


enum class EligibilityResponseParams
{
    ThreeDsData,
};

class PostAuthenticationRequestPaymentMethodData
{
public:
    void set_payment_method_type(AuthenticationPaymentMethodType value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const AuthenticationPaymentMethodType& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method_data(AuthenticationPaymentMethodData value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const AuthenticationPaymentMethodData& get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    AuthenticationPaymentMethodType payment_method_type{};
    AuthenticationPaymentMethodData payment_method_data{};
};

// ─── unified model ───
class Authentication : public core::behavior::Query<Authentication>
{
public:
    std::optional<std::string> acquirer_bin{};
    std::optional<std::string> acquirer_merchant_id{};
    std::optional<std::string> merchant_country_code{};
    std::string value{};
    std::optional<SecretSerdeValueValue> visa{};
    std::optional<SecretSerdeValueValue> mastercard{};
    bool consumer_present{};
    std::optional<std::string> id_lookup_session_id{};
    std::optional<std::string> last_used_card_timestamp{};
    uuids::uuid authentication_id{};
    std::optional<std::string> client_secret{};
    std::optional<SdkInformationValue> sdk_information{};
    DeviceChannelValue device_channel{};
    ThreeDsCompletionIndicatorValue threeds_method_comp_ind{};
    std::optional<TransactionStatusValue> transaction_status{};
    std::optional<SecretSerdeValueValue> acs_url{};
    std::optional<std::string> challenge_request{};
    std::optional<std::string> acs_reference_number{};
    std::optional<std::string> acs_trans_id{};
    std::optional<std::string> three_ds_server_transaction_id{};
    std::optional<std::string> acs_signed_content{};
    std::optional<std::string> three_ds_requestor_url{};
    std::optional<std::string> three_ds_requestor_app_url{};
    std::optional<std::string> error_message{};
    std::optional<std::string> error_code{};
    std::optional<std::string> authentication_value{};
    AuthenticationStatusValue status{};
    std::optional<AuthenticationConnectorsValue> authentication_connector{};
    std::optional<std::string> eci{};
    std::optional<AcquirerDetails> acquirer_details{};
    uuids::uuid profile_id{};
    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::optional<std::string> return_url{};
    std::optional<bool> force_3ds_challenge{};
    std::optional<ScaExemptionTypeValue> psd2_sca_exemption_type{};
    std::optional<ProfileAcquirerIdValue> profile_acquirer_id{};
    std::optional<CustomerDetailsValue> customer_details{};
    SecretSerdeValueValue eligibility_check_data{};
    AuthenticationSdkNextAction sdk_next_action{};
    SecretSerdeValueValue payment_method_data{};
    PaymentMethodValue payment_method{};
    SecretSerdeValueValue payment_method_type{};
    std::optional<AddressValue> billing{};
    std::optional<AddressValue> shipping{};
    std::optional<BrowserInformationValue> browser_information{};
    SecretSerdeValueValue email{};
    MerchantIdValue merchant_id{};
    std::vector<AuthenticationSessionToken> session_token{};
    std::optional<std::string> merchant_transaction_id{};
    std::optional<std::string> correlation_id{};
    std::optional<std::string> x_src_flow_id{};
    std::optional<CtpServiceProviderValue> provider{};
    std::optional<std::string> encrypted_payload{};
    std::optional<Cryptogram> authentication_cryptogram{};
    std::optional<std::string> ds_trans_id{};
    std::optional<SemanticVersionValue> version{};
    UrlValue url{};
    MethodValue http_method{};
    std::optional<SemanticVersionValue> maximum_supported_3ds_version{};
    std::optional<std::string> connector_authentication_id{};
    std::optional<std::string> three_ds_method_data{};
    std::optional<SecretSerdeValueValue> three_ds_method_url{};
    std::optional<SemanticVersionValue> message_version{};
    std::optional<std::string> directory_server_id{};
    std::optional<std::string> consumer_status{};
    std::optional<SecretSerdeValueValue> custom_data{};
    std::optional<ExternalThreeDsData> three_ds_data{};
    NextAction next_action{};
    std::optional<EligibilityResponseParams> eligibility_response_params{};
    std::optional<serde::Value> connector_metadata{};
    std::optional<std::string> threeds_server_transaction_id{};
    std::optional<AuthenticationVaultTokenData> vault_token_data{};
    std::optional<AuthenticationDetails> authentication_details{};
    std::optional<PostAuthenticationRequestPaymentMethodData> payment_method_details{};

    std::vector<serde::Value> data{};
    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
    uuids::uuid customer_id{};
    uuids::uuid merchant_reference_id{};
    std::optional<std::string> merchant_name{};
    std::optional<std::string> connector{};
    uuids::uuid merchant_connector_id{};
    uuids::uuid attempt_id{};
    uuids::uuid connector_transaction_id{};
    uuids::uuid connector_refund_id{};
    std::int64_t net_amount{};
    std::optional<std::string> surcharge_refund_amount{};
    std::optional<std::string> unified_code{};
    std::optional<std::string> unified_message{};
    std::optional<std::string> name{};
    std::optional<std::string> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<std::string> address{};
    std::optional<std::string> card_network{};
    std::optional<std::string> card_type{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Authentication>::audit_metadata(),
            core::behavior::Query<Authentication>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "acquirer_bin",
                    &Authentication::acquirer_bin,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_merchant_id",
                    &Authentication::acquirer_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_country_code",
                    &Authentication::merchant_country_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Authentication::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"visa", &Authentication::visa, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"mastercard", &Authentication::mastercard, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "consumer_present",
                    &Authentication::consumer_present,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "id_lookup_session_id",
                    &Authentication::id_lookup_session_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "last_used_card_timestamp",
                    &Authentication::last_used_card_timestamp,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Authentication::authentication_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "client_secret",
                    &Authentication::client_secret,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sdk_information",
                    &Authentication::sdk_information,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "device_channel",
                    &Authentication::device_channel,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "threeds_method_comp_ind",
                    &Authentication::threeds_method_comp_ind,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_status",
                    &Authentication::transaction_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"acs_url", &Authentication::acs_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "challenge_request",
                    &Authentication::challenge_request,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acs_reference_number",
                    &Authentication::acs_reference_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acs_trans_id",
                    &Authentication::acs_trans_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_server_transaction_id",
                    &Authentication::three_ds_server_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acs_signed_content",
                    &Authentication::acs_signed_content,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_requestor_url",
                    &Authentication::three_ds_requestor_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_requestor_app_url",
                    &Authentication::three_ds_requestor_app_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "error_message",
                    &Authentication::error_message,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"error_code", &Authentication::error_code, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_value",
                    &Authentication::authentication_value,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Authentication::status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_connector",
                    &Authentication::authentication_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"eci", &Authentication::eci, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_details",
                    &Authentication::acquirer_details,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"profile_id", &Authentication::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &Authentication::amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &Authentication::currency, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"return_url", &Authentication::return_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "force_3ds_challenge",
                    &Authentication::force_3ds_challenge,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "psd2_sca_exemption_type",
                    &Authentication::psd2_sca_exemption_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "profile_acquirer_id",
                    &Authentication::profile_acquirer_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_details",
                    &Authentication::customer_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "eligibility_check_data",
                    &Authentication::eligibility_check_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sdk_next_action",
                    &Authentication::sdk_next_action,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Authentication::payment_method_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method",
                    &Authentication::payment_method,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Authentication::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"billing", &Authentication::billing, serde::FieldOptions{}>{},
                serde::FieldMeta<"shipping", &Authentication::shipping, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "browser_information",
                    &Authentication::browser_information,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &Authentication::email, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"merchant_id", &Authentication::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "session_token",
                    &Authentication::session_token,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_transaction_id",
                    &Authentication::merchant_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "correlation_id",
                    &Authentication::correlation_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "x_src_flow_id",
                    &Authentication::x_src_flow_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"provider", &Authentication::provider, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "encrypted_payload",
                    &Authentication::encrypted_payload,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_cryptogram",
                    &Authentication::authentication_cryptogram,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"ds_trans_id", &Authentication::ds_trans_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"version", &Authentication::version, serde::FieldOptions{}>{},
                serde::FieldMeta<"url", &Authentication::url, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"http_method", &Authentication::http_method, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "maximum_supported_3ds_version",
                    &Authentication::maximum_supported_3ds_version,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_authentication_id",
                    &Authentication::connector_authentication_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_method_data",
                    &Authentication::three_ds_method_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_method_url",
                    &Authentication::three_ds_method_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "message_version",
                    &Authentication::message_version,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "directory_server_id",
                    &Authentication::directory_server_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "consumer_status",
                    &Authentication::consumer_status,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"custom_data", &Authentication::custom_data, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_data",
                    &Authentication::three_ds_data,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"next_action", &Authentication::next_action, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "eligibility_response_params",
                    &Authentication::eligibility_response_params,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_metadata",
                    &Authentication::connector_metadata,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "threeds_server_transaction_id",
                    &Authentication::threeds_server_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "vault_token_data",
                    &Authentication::vault_token_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_details",
                    &Authentication::authentication_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_details",
                    &Authentication::payment_method_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Authentication::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 76}>()>{},
                serde::FieldMeta<
                    "count",
                    &Authentication::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 77}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Authentication::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 78}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Authentication::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 79}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Authentication::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 80}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Authentication::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 81}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Authentication::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 82}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Authentication::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 83}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Authentication::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 84}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Authentication::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 85}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Authentication::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 86}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Authentication::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 87}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Authentication::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 88}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Authentication::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 89}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Authentication::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 90}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Authentication::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 91}>()>{},
                serde::FieldMeta<
                    "name",
                    &Authentication::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 92}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Authentication::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 93}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Authentication::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 94}>()>{},
                serde::FieldMeta<
                    "address",
                    &Authentication::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 95}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Authentication::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 96}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Authentication::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 97}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "acquirer_details";
    }
};

} // namespace app::dto::authentication
