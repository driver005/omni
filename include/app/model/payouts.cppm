module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:payouts;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::model::payouts {

// ─── helper enums / row types retained from the original ───
class AddressValue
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

class AmountValue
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

class BankAdditionalDataValue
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

class BrowserInformationValue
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

class CustomerDetailsResponseValue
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

class CustomerDetailsValue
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

class CustomerIdValue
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

class EnabledPaymentMethodValue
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

class FrmMessageValue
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

class GenericLinkUiConfigFormDataValue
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

class GenericLinkUiConfigValue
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

class MerchantIdValue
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

class OptionalEncryptableEmailValue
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

class OptionalEncryptableNameValue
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

class OptionalEncryptablePhoneValue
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

class PageOffsetValue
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

class PageSizeValue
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

class PaymentMethodTypeValue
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

class PaymentMethodValue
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

class PayoutEntityTypeValue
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

class PayoutFundsTransferTypeValue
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

class PayoutIdValue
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

class PayoutPurposeValue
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

class PayoutSendPriorityValue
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

class PayoutStatusValue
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

class PayoutTypeValue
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

class PayoutsBillingDescriptorValue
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

class PrimitiveDateTimeValue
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

class RequiredFieldInfoValue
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

class SecretSerdeValueValue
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

class SenderDetailsValue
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

class SourceOfFundsValue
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

class StringMajorUnitValue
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

class TimeRangeValue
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

class UIWidgetFormLayoutValue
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

class UnifiedCodeValue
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

class UnifiedMessageValue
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

class UrlValue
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

class PaymentMethodTypeInfo
{
public:
    void set_payment_method_type(PaymentMethodTypeValue value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const PaymentMethodTypeValue& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_required_fields(
        std::optional<std::unordered_map<std::string, RequiredFieldInfoValue>> value
    )
    {
        required_fields = std::move(value);
    }

    [[nodiscard]] const std::optional<std::unordered_map<std::string, RequiredFieldInfoValue>>&
    get_required_fields() const noexcept
    {
        return required_fields;
    }

    PaymentMethodTypeValue payment_method_type{};
    std::optional<std::unordered_map<std::string, RequiredFieldInfoValue>> required_fields{};
};

class PayoutAttemptResponse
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

    void set_status(PayoutStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const PayoutStatusValue& get_status() const noexcept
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

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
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

    void set_payment_method(std::optional<PayoutTypeValue> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<PayoutTypeValue>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payout_method_type(std::optional<PaymentMethodTypeValue> value)
    {
        payout_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payout_method_type() const noexcept
    {
        return payout_method_type;
    }

    void set_connector_transaction_id(std::optional<std::string> value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_cancellation_reason(std::optional<std::string> value)
    {
        cancellation_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_cancellation_reason() const noexcept
    {
        return cancellation_reason;
    }

    void set_unified_code(std::optional<UnifiedCodeValue> value)
    {
        unified_code = std::move(value);
    }

    [[nodiscard]] const std::optional<UnifiedCodeValue>& get_unified_code() const noexcept
    {
        return unified_code;
    }

    void set_unified_message(std::optional<UnifiedMessageValue> value)
    {
        unified_message = std::move(value);
    }

    [[nodiscard]] const std::optional<UnifiedMessageValue>& get_unified_message() const noexcept
    {
        return unified_message;
    }

    std::string attempt_id{};
    PayoutStatusValue status{};
    MinorUnitValue amount{};
    std::optional<CurrencyValue> currency{};
    std::optional<std::string> connector{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<PayoutTypeValue> payment_method{};
    std::optional<PaymentMethodTypeValue> payout_method_type{};
    std::optional<std::string> connector_transaction_id{};
    std::optional<std::string> cancellation_reason{};
    std::optional<UnifiedCodeValue> unified_code{};
    std::optional<UnifiedMessageValue> unified_message{};
};

class PayoutCreatePayoutLinkConfig
{
public:
    void set_payout_link_id(std::optional<std::string> value)
    {
        payout_link_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payout_link_id() const noexcept
    {
        return payout_link_id;
    }

    void set_ui_config(std::optional<GenericLinkUiConfigValue> value)
    {
        ui_config = std::move(value);
    }

    [[nodiscard]] const std::optional<GenericLinkUiConfigValue>& get_ui_config() const noexcept
    {
        return ui_config;
    }

    void set_enabled_payment_methods(std::optional<std::vector<EnabledPaymentMethodValue>> value)
    {
        enabled_payment_methods = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<EnabledPaymentMethodValue>>&
    get_enabled_payment_methods() const noexcept
    {
        return enabled_payment_methods;
    }

    void set_form_layout(std::optional<UIWidgetFormLayoutValue> value)
    {
        form_layout = std::move(value);
    }

    [[nodiscard]] const std::optional<UIWidgetFormLayoutValue>& get_form_layout() const noexcept
    {
        return form_layout;
    }

    void set_test_mode(std::optional<bool> value)
    {
        test_mode = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_test_mode() const noexcept
    {
        return test_mode;
    }

    std::optional<std::string> payout_link_id{};
    std::optional<GenericLinkUiConfigValue> ui_config{};
    std::optional<std::vector<EnabledPaymentMethodValue>> enabled_payment_methods{};
    std::optional<UIWidgetFormLayoutValue> form_layout{};
    std::optional<bool> test_mode{};
};

class PayoutIndividualDetails
{
public:
    void set_tos_acceptance_date(std::optional<std::int64_t> value)
    {
        tos_acceptance_date = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_tos_acceptance_date() const noexcept
    {
        return tos_acceptance_date;
    }

    void set_tos_acceptance_ip(std::optional<SecretValue> value)
    {
        tos_acceptance_ip = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_tos_acceptance_ip() const noexcept
    {
        return tos_acceptance_ip;
    }

    void set_individual_dob_day(std::optional<SecretValue> value)
    {
        individual_dob_day = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_individual_dob_day() const noexcept
    {
        return individual_dob_day;
    }

    void set_individual_dob_month(std::optional<SecretValue> value)
    {
        individual_dob_month = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_individual_dob_month() const noexcept
    {
        return individual_dob_month;
    }

    void set_individual_dob_year(std::optional<SecretValue> value)
    {
        individual_dob_year = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_individual_dob_year() const noexcept
    {
        return individual_dob_year;
    }

    void set_date_of_birth(std::optional<SecretValue> value)
    {
        date_of_birth = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_date_of_birth() const noexcept
    {
        return date_of_birth;
    }

    void set_individual_id_number(std::optional<SecretValue> value)
    {
        individual_id_number = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_individual_id_number() const noexcept
    {
        return individual_id_number;
    }

    void set_individual_ssn_last_4(std::optional<SecretValue> value)
    {
        individual_ssn_last_4 = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_individual_ssn_last_4() const noexcept
    {
        return individual_ssn_last_4;
    }

    void set_external_account_account_holder_type(std::optional<std::string> value)
    {
        external_account_account_holder_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_external_account_account_holder_type() const noexcept
    {
        return external_account_account_holder_type;
    }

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

    void set_address(std::optional<AddressValue> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressValue>& get_address() const noexcept
    {
        return address;
    }

    void set_reference_id(std::optional<SecretValue> value)
    {
        reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_reference_id() const noexcept
    {
        return reference_id;
    }

    void set_source_of_funds(std::optional<SourceOfFundsValue> value)
    {
        source_of_funds = std::move(value);
    }

    [[nodiscard]] const std::optional<SourceOfFundsValue>& get_source_of_funds() const noexcept
    {
        return source_of_funds;
    }

    std::optional<std::int64_t> tos_acceptance_date{};
    std::optional<SecretValue> tos_acceptance_ip{};
    std::optional<SecretValue> individual_dob_day{};
    std::optional<SecretValue> individual_dob_month{};
    std::optional<SecretValue> individual_dob_year{};
    std::optional<SecretValue> date_of_birth{};
    std::optional<SecretValue> individual_id_number{};
    std::optional<SecretValue> individual_ssn_last_4{};
    std::optional<std::string> external_account_account_holder_type{};
    std::optional<SecretValue> first_name{};
    std::optional<SecretValue> last_name{};
    std::optional<AddressValue> address{};
    std::optional<SecretValue> reference_id{};
    std::optional<SourceOfFundsValue> source_of_funds{};
};

class PayoutLinkResponse
{
public:
    void set_payout_link_id(std::string value)
    {
        payout_link_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_payout_link_id() const noexcept
    {
        return payout_link_id;
    }

    void set_link(SecretValue value)
    {
        link = std::move(value);
    }

    [[nodiscard]] const SecretValue& get_link() const noexcept
    {
        return link;
    }

    std::string payout_link_id{};
    SecretValue link{};
};

class PayoutVendorDetails
{
public:
    void set_account_type(std::string value)
    {
        account_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_account_type() const noexcept
    {
        return account_type;
    }

    void set_business_type(std::string value)
    {
        business_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_business_type() const noexcept
    {
        return business_type;
    }

    void set_business_profile_mcc(std::optional<std::int32_t> value)
    {
        business_profile_mcc = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int32_t>& get_business_profile_mcc() const noexcept
    {
        return business_profile_mcc;
    }

    void set_business_profile_url(std::optional<std::string> value)
    {
        business_profile_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_business_profile_url() const noexcept
    {
        return business_profile_url;
    }

    void set_business_profile_name(std::optional<SecretValue> value)
    {
        business_profile_name = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_business_profile_name() const noexcept
    {
        return business_profile_name;
    }

    void set_company_address_line1(std::optional<SecretValue> value)
    {
        company_address_line1 = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_company_address_line1() const noexcept
    {
        return company_address_line1;
    }

    void set_company_address_line2(std::optional<SecretValue> value)
    {
        company_address_line2 = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_company_address_line2() const noexcept
    {
        return company_address_line2;
    }

    void set_company_address_postal_code(std::optional<SecretValue> value)
    {
        company_address_postal_code = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_company_address_postal_code() const noexcept
    {
        return company_address_postal_code;
    }

    void set_company_address_city(std::optional<SecretValue> value)
    {
        company_address_city = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_company_address_city() const noexcept
    {
        return company_address_city;
    }

    void set_company_address_state(std::optional<SecretValue> value)
    {
        company_address_state = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_company_address_state() const noexcept
    {
        return company_address_state;
    }

    void set_company_phone(std::optional<SecretValue> value)
    {
        company_phone = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_company_phone() const noexcept
    {
        return company_phone;
    }

    void set_company_tax_id(std::optional<SecretValue> value)
    {
        company_tax_id = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_company_tax_id() const noexcept
    {
        return company_tax_id;
    }

    void set_company_owners_provided(std::optional<bool> value)
    {
        company_owners_provided = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_company_owners_provided() const noexcept
    {
        return company_owners_provided;
    }

    void set_capabilities_card_payments(std::optional<bool> value)
    {
        capabilities_card_payments = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_capabilities_card_payments() const noexcept
    {
        return capabilities_card_payments;
    }

    void set_capabilities_transfers(std::optional<bool> value)
    {
        capabilities_transfers = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_capabilities_transfers() const noexcept
    {
        return capabilities_transfers;
    }

    void set_company_address_country(std::optional<CountryAlpha2Value> value)
    {
        company_address_country = std::move(value);
    }

    [[nodiscard]] const std::optional<CountryAlpha2Value>&
    get_company_address_country() const noexcept
    {
        return company_address_country;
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

    void set_reference_id(std::optional<SecretValue> value)
    {
        reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretValue>& get_reference_id() const noexcept
    {
        return reference_id;
    }

    void set_source_of_funds(std::optional<SourceOfFundsValue> value)
    {
        source_of_funds = std::move(value);
    }

    [[nodiscard]] const std::optional<SourceOfFundsValue>& get_source_of_funds() const noexcept
    {
        return source_of_funds;
    }

    std::string account_type{};
    std::string business_type{};
    std::optional<std::int32_t> business_profile_mcc{};
    std::optional<std::string> business_profile_url{};
    std::optional<SecretValue> business_profile_name{};
    std::optional<SecretValue> company_address_line1{};
    std::optional<SecretValue> company_address_line2{};
    std::optional<SecretValue> company_address_postal_code{};
    std::optional<SecretValue> company_address_city{};
    std::optional<SecretValue> company_address_state{};
    std::optional<SecretValue> company_phone{};
    std::optional<SecretValue> company_tax_id{};
    std::optional<bool> company_owners_provided{};
    std::optional<bool> capabilities_card_payments{};
    std::optional<bool> capabilities_transfers{};
    std::optional<CountryAlpha2Value> company_address_country{};
    std::optional<EmailValue> email{};
    std::optional<std::string> phone_country_code{};
    std::optional<SecretValue> reference_id{};
    std::optional<SourceOfFundsValue> source_of_funds{};
};

enum class Bank
{
    Ach,
    Bacs,
    Trustly,
    Sepa,
    Pix,
    OpenBanking,
    Payshap,
    PayshapProxy,
    Ted,
};

class PayoutEnabledPaymentMethodsInfo
{
public:
    void set_payment_method(PaymentMethodValue value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_payment_method_types_info(std::vector<PaymentMethodTypeInfo> value)
    {
        payment_method_types_info = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentMethodTypeInfo>&
    get_payment_method_types_info() const noexcept
    {
        return payment_method_types_info;
    }

    PaymentMethodValue payment_method{};
    std::vector<PaymentMethodTypeInfo> payment_method_types_info{};
};

enum class Wallet
{
    ApplePayDecrypt,
    GooglePayDecrypt,
    Mifinity,
    Paypal,
    Venmo,
};

enum class PayoutMethodData
{
    Card,
    Bank,
    Wallet,
    BankRedirect,
    Passthrough,
    BankTransfer,
};

enum class PayoutMethodDataResponse
{
    Card,
    Bank,
    Wallet,
    BankRedirect,
    Passthrough,
};

class PayoutCreateResponse
{
public:
    void set_payout_id(PayoutIdValue value)
    {
        payout_id = std::move(value);
    }

    [[nodiscard]] const PayoutIdValue& get_payout_id() const noexcept
    {
        return payout_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_merchant_order_reference_id(std::optional<std::string> value)
    {
        merchant_order_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_order_reference_id() const noexcept
    {
        return merchant_order_reference_id;
    }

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

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_payout_type(std::optional<PayoutTypeValue> value)
    {
        payout_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PayoutTypeValue>& get_payout_type() const noexcept
    {
        return payout_type;
    }

    void set_payout_method_data(std::optional<PayoutMethodDataResponse> value)
    {
        payout_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PayoutMethodDataResponse>&
    get_payout_method_data() const noexcept
    {
        return payout_method_data;
    }

    void set_source_bank_data(std::optional<BankAdditionalDataValue> value)
    {
        source_bank_data = std::move(value);
    }

    [[nodiscard]] const std::optional<BankAdditionalDataValue>&
    get_source_bank_data() const noexcept
    {
        return source_bank_data;
    }

    void set_billing(std::optional<AddressValue> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressValue>& get_billing() const noexcept
    {
        return billing;
    }

    void set_auto_fulfill(bool value)
    {
        auto_fulfill = std::move(value);
    }

    [[nodiscard]] const bool& get_auto_fulfill() const noexcept
    {
        return auto_fulfill;
    }

    void set_customer_id(std::optional<CustomerIdValue> value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerIdValue>& get_customer_id() const noexcept
    {
        return customer_id;
    }

    void set_customer(std::optional<CustomerDetailsResponseValue> value)
    {
        customer = std::move(value);
    }

    [[nodiscard]] const std::optional<CustomerDetailsResponseValue>& get_customer() const noexcept
    {
        return customer;
    }

    void set_client_secret(std::optional<std::string> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_return_url(std::optional<std::string> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_return_url() const noexcept
    {
        return return_url;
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

    void set_description(std::optional<std::string> value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_description() const noexcept
    {
        return description;
    }

    void set_billing_descriptor(std::optional<PayoutsBillingDescriptorValue> value)
    {
        billing_descriptor = std::move(value);
    }

    [[nodiscard]] const std::optional<PayoutsBillingDescriptorValue>&
    get_billing_descriptor() const noexcept
    {
        return billing_descriptor;
    }

    void set_entity_type(PayoutEntityTypeValue value)
    {
        entity_type = std::move(value);
    }

    [[nodiscard]] const PayoutEntityTypeValue& get_entity_type() const noexcept
    {
        return entity_type;
    }

    void set_recurring(bool value)
    {
        recurring = std::move(value);
    }

    [[nodiscard]] const bool& get_recurring() const noexcept
    {
        return recurring;
    }

    void set_metadata(std::optional<SecretSerdeValueValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_funds_transfer_type(std::optional<PayoutFundsTransferTypeValue> value)
    {
        funds_transfer_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PayoutFundsTransferTypeValue>&
    get_funds_transfer_type() const noexcept
    {
        return funds_transfer_type;
    }

    void set_purpose(std::optional<PayoutPurposeValue> value)
    {
        purpose = std::move(value);
    }

    [[nodiscard]] const std::optional<PayoutPurposeValue>& get_purpose() const noexcept
    {
        return purpose;
    }

    void set_sender_details(std::optional<SenderDetailsValue> value)
    {
        sender_details = std::move(value);
    }

    [[nodiscard]] const std::optional<SenderDetailsValue>& get_sender_details() const noexcept
    {
        return sender_details;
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

    void set_status(PayoutStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const PayoutStatusValue& get_status() const noexcept
    {
        return status;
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

    void set_frm_message(std::optional<FrmMessageValue> value)
    {
        frm_message = std::move(value);
    }

    [[nodiscard]] const std::optional<FrmMessageValue>& get_frm_message() const noexcept
    {
        return frm_message;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_created(std::optional<PrimitiveDateTimeValue> value)
    {
        created = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_created() const noexcept
    {
        return created;
    }

    void set_connector_transaction_id(std::optional<std::string> value)
    {
        connector_transaction_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_transaction_id() const noexcept
    {
        return connector_transaction_id;
    }

    void set_connector_eligibility_reference_id(std::optional<std::string> value)
    {
        connector_eligibility_reference_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_connector_eligibility_reference_id() const noexcept
    {
        return connector_eligibility_reference_id;
    }

    void set_priority(std::optional<PayoutSendPriorityValue> value)
    {
        priority = std::move(value);
    }

    [[nodiscard]] const std::optional<PayoutSendPriorityValue>& get_priority() const noexcept
    {
        return priority;
    }

    void set_attempts(std::optional<std::vector<PayoutAttemptResponse>> value)
    {
        attempts = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PayoutAttemptResponse>>&
    get_attempts() const noexcept
    {
        return attempts;
    }

    void set_payout_link(std::optional<PayoutLinkResponse> value)
    {
        payout_link = std::move(value);
    }

    [[nodiscard]] const std::optional<PayoutLinkResponse>& get_payout_link() const noexcept
    {
        return payout_link;
    }

    void set_email(OptionalEncryptableEmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableEmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_name(OptionalEncryptableNameValue value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableNameValue& get_name() const noexcept
    {
        return name;
    }

    void set_phone(OptionalEncryptablePhoneValue value)
    {
        phone = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptablePhoneValue& get_phone() const noexcept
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

    void set_unified_code(std::optional<UnifiedCodeValue> value)
    {
        unified_code = std::move(value);
    }

    [[nodiscard]] const std::optional<UnifiedCodeValue>& get_unified_code() const noexcept
    {
        return unified_code;
    }

    void set_unified_message(std::optional<UnifiedMessageValue> value)
    {
        unified_message = std::move(value);
    }

    [[nodiscard]] const std::optional<UnifiedMessageValue>& get_unified_message() const noexcept
    {
        return unified_message;
    }

    void set_payout_method_id(std::optional<std::string> value)
    {
        payout_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payout_method_id() const noexcept
    {
        return payout_method_id;
    }

    PayoutIdValue payout_id{};
    MerchantIdValue merchant_id{};
    std::optional<std::string> merchant_order_reference_id{};
    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::optional<std::string> connector{};
    std::optional<PayoutTypeValue> payout_type{};
    std::optional<PayoutMethodDataResponse> payout_method_data{};
    std::optional<BankAdditionalDataValue> source_bank_data{};
    std::optional<AddressValue> billing{};
    bool auto_fulfill{};
    std::optional<CustomerIdValue> customer_id{};
    std::optional<CustomerDetailsResponseValue> customer{};
    std::optional<std::string> client_secret{};
    std::optional<std::string> return_url{};
    std::optional<CountryAlpha2Value> business_country{};
    std::optional<std::string> business_label{};
    std::optional<std::string> description{};
    std::optional<PayoutsBillingDescriptorValue> billing_descriptor{};
    PayoutEntityTypeValue entity_type{};
    bool recurring{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::optional<PayoutFundsTransferTypeValue> funds_transfer_type{};
    std::optional<PayoutPurposeValue> purpose{};
    std::optional<SenderDetailsValue> sender_details{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    PayoutStatusValue status{};
    std::optional<std::string> error_message{};
    std::optional<std::string> error_code{};
    std::optional<FrmMessageValue> frm_message{};
    ProfileIdValue profile_id{};
    std::optional<PrimitiveDateTimeValue> created{};
    std::optional<std::string> connector_transaction_id{};
    std::optional<std::string> connector_eligibility_reference_id{};
    std::optional<PayoutSendPriorityValue> priority{};
    std::optional<std::vector<PayoutAttemptResponse>> attempts{};
    std::optional<PayoutLinkResponse> payout_link{};
    OptionalEncryptableEmailValue email{};
    OptionalEncryptableNameValue name{};
    OptionalEncryptablePhoneValue phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<UnifiedCodeValue> unified_code{};
    std::optional<UnifiedMessageValue> unified_message{};
    std::optional<std::string> payout_method_id{};
};

enum class PayoutRequest
{
    PayoutActionRequest,
    PayoutCreateRequest,
    PayoutRetrieveRequest,
};

// ─── unified model ───
class Payouts : public core::behavior::Query<Payouts>
{
public:
    std::string account_type{};
    std::optional<AddressValue> address{};
    SecretSerdeValueValue amount{};
    std::string attempt_id{};
    PayoutStatusValue attempt_status{};
    std::optional<std::vector<PayoutAttemptResponse>> attempts{};
    std::optional<bool> auto_fulfill{};
    std::optional<AddressValue> billing{};
    std::optional<PayoutsBillingDescriptorValue> billing_descriptor{};
    std::optional<BrowserInformationValue> browser_info{};
    std::optional<CountryAlpha2Value> business_country{};
    std::optional<std::string> business_label{};
    std::optional<std::int32_t> business_profile_mcc{};
    std::optional<SecretValue> business_profile_name{};
    std::optional<std::string> business_profile_url{};
    std::string business_type{};
    std::optional<std::string> cancellation_reason{};
    std::optional<bool> capabilities_card_payments{};
    std::optional<bool> capabilities_transfers{};
    std::optional<SecretValue> card_holder_name{};
    std::optional<CardNetworkValue> card_network{};
    CardNumberValue card_number{};
    SecretSerdeValueValue client_secret{};
    std::optional<SecretValue> company_address_city{};
    std::optional<CountryAlpha2Value> company_address_country{};
    std::optional<SecretValue> company_address_line1{};
    std::optional<SecretValue> company_address_line2{};
    std::optional<SecretValue> company_address_postal_code{};
    std::optional<SecretValue> company_address_state{};
    std::optional<bool> company_owners_provided{};
    std::optional<SecretValue> company_phone{};
    std::optional<SecretValue> company_tax_id{};
    std::optional<bool> confirm{};
    std::vector<PayoutConnectorsValue> connector{};
    std::optional<std::string> connector_eligibility_reference_id{};
    std::optional<std::string> connector_payout_id{};
    std::optional<std::string> connector_transaction_id{};
    std::optional<PrimitiveDateTimeValue> created{};
    std::vector<CurrencyValue> currency{};
    SecretSerdeValueValue customer{};
    uuids::uuid customer_id{};
    std::vector<PayoutCreateResponse> data{};
    std::optional<SecretValue> date_of_birth{};
    std::optional<std::string> description{};
    SecretValue destination_account{};
    SecretSerdeValueValue email{};
    std::vector<EnabledPaymentMethodValue> enabled_payment_methods{};
    std::vector<PayoutEnabledPaymentMethodsInfo> enabled_payment_methods_with_required_fields{};
    std::optional<PayoutIdValue> ending_before{};
    std::optional<PayoutEntityTypeValue> entity_type{};
    SecretSerdeValueValue error_code{};
    SecretSerdeValueValue error_message{};
    std::optional<bool> expand_attempts{};
    SecretValue expiry_month{};
    SecretValue expiry_year{};
    std::optional<std::string> external_account_account_holder_type{};
    std::optional<SecretValue> first_name{};
    std::optional<bool> force_sync{};
    std::optional<UIWidgetFormLayoutValue> form_layout{};
    std::optional<FrmMessageValue> frm_message{};
    std::optional<PayoutFundsTransferTypeValue> funds_transfer_type{};
    PayoutIndividualDetails individual_details{};
    std::optional<SecretValue> individual_dob_day{};
    std::optional<SecretValue> individual_dob_month{};
    std::optional<SecretValue> individual_dob_year{};
    std::optional<SecretValue> individual_id_number{};
    std::optional<SecretValue> individual_ssn_last_4{};
    std::optional<SecretValue> last_name{};
    SecretValue link{};
    std::string locale{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    uuids::uuid merchant_id{};
    std::optional<std::string> merchant_order_reference_id{};
    std::optional<SecretSerdeValueValue> metadata{};
    SecretSerdeValueValue name{};
    SecretSerdeValueValue payment_method{};
    PaymentMethodTypeValue payment_method_type{};
    std::vector<PaymentMethodTypeInfo> payment_method_types_info{};
    std::string payout_attempt_id{};
    uuids::uuid payout_id{};
    SecretSerdeValueValue payout_link{};
    std::optional<PayoutCreatePayoutLinkConfig> payout_link_config{};
    uuids::uuid payout_link_id{};
    std::vector<PayoutTypeValue> payout_method{};
    SecretSerdeValueValue payout_method_data{};
    std::optional<std::string> payout_method_id{};
    std::optional<PaymentMethodTypeValue> payout_method_type{};
    std::optional<std::string> payout_token{};
    std::optional<PayoutTypeValue> payout_type{};
    SecretSerdeValueValue phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<PayoutSendPriorityValue> priority{};
    uuids::uuid profile_id{};
    std::optional<SecretValue> psp_customer_id{};
    SecretValue psp_token{};
    SecretValue publishable_key{};
    std::optional<PayoutPurposeValue> purpose{};
    std::optional<bool> recurring{};
    std::optional<SecretValue> reference_id{};
    std::optional<std::unordered_map<std::string, RequiredFieldInfoValue>> required_fields{};
    SecretSerdeValueValue return_url{};
    std::optional<serde::Value> routing{};
    std::optional<SenderDetailsValue> sender_details{};
    SecretSerdeValueValue session_expiry{};
    std::size_t size{};
    SecretSerdeValueValue source_bank_data{};
    std::optional<SourceOfFundsValue> source_of_funds{};
    std::optional<PayoutIdValue> starting_after{};
    std::vector<PayoutStatusValue> status{};
    std::unordered_map<std::string, std::int64_t> status_with_count{};
    std::optional<SecretValue> telephone_number{};
    std::optional<bool> test_mode{};
    PaymentMethodTypeValue token_type{};
    std::optional<std::int64_t> tos_acceptance_date{};
    std::optional<SecretValue> tos_acceptance_ip{};
    std::optional<std::int64_t> total_count{};
    SecretSerdeValueValue ui_config{};
    std::optional<UnifiedCodeValue> unified_code{};
    std::optional<UnifiedMessageValue> unified_message{};
    std::string value{};
    PayoutVendorDetails vendor_details{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Payouts>::audit_metadata(),
            core::behavior::Query<Payouts>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"account_type", &Payouts::account_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"address", &Payouts::address, serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &Payouts::amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"attempt_id", &Payouts::attempt_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"attempt_status", &Payouts::attempt_status, serde::FieldOptions{}>{},
                serde::FieldMeta<"attempts", &Payouts::attempts, serde::FieldOptions{}>{},
                serde::FieldMeta<"auto_fulfill", &Payouts::auto_fulfill, serde::FieldOptions{}>{},
                serde::FieldMeta<"billing", &Payouts::billing, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_descriptor",
                    &Payouts::billing_descriptor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"browser_info", &Payouts::browser_info, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_country",
                    &Payouts::business_country,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"business_label", &Payouts::business_label, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_profile_mcc",
                    &Payouts::business_profile_mcc,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_profile_name",
                    &Payouts::business_profile_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_profile_url",
                    &Payouts::business_profile_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"business_type", &Payouts::business_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cancellation_reason",
                    &Payouts::cancellation_reason,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "capabilities_card_payments",
                    &Payouts::capabilities_card_payments,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "capabilities_transfers",
                    &Payouts::capabilities_transfers,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_holder_name",
                    &Payouts::card_holder_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card_network", &Payouts::card_network, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_number", &Payouts::card_number, serde::FieldOptions{}>{},
                serde::FieldMeta<"client_secret", &Payouts::client_secret, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "company_address_city",
                    &Payouts::company_address_city,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "company_address_country",
                    &Payouts::company_address_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "company_address_line1",
                    &Payouts::company_address_line1,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "company_address_line2",
                    &Payouts::company_address_line2,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "company_address_postal_code",
                    &Payouts::company_address_postal_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "company_address_state",
                    &Payouts::company_address_state,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "company_owners_provided",
                    &Payouts::company_owners_provided,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"company_phone", &Payouts::company_phone, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"company_tax_id", &Payouts::company_tax_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"confirm", &Payouts::confirm, serde::FieldOptions{}>{},
                serde::FieldMeta<"connector", &Payouts::connector, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_eligibility_reference_id",
                    &Payouts::connector_eligibility_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_payout_id",
                    &Payouts::connector_payout_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Payouts::connector_transaction_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"created", &Payouts::created, serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &Payouts::currency, serde::FieldOptions{}>{},
                serde::FieldMeta<"customer", &Payouts::customer, serde::FieldOptions{}>{},
                serde::FieldMeta<"customer_id", &Payouts::customer_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"data", &Payouts::data, serde::FieldOptions{}>{},
                serde::FieldMeta<"date_of_birth", &Payouts::date_of_birth, serde::FieldOptions{}>{},
                serde::FieldMeta<"description", &Payouts::description, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "destination_account",
                    &Payouts::destination_account,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &Payouts::email, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enabled_payment_methods",
                    &Payouts::enabled_payment_methods,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enabled_payment_methods_with_required_fields",
                    &Payouts::enabled_payment_methods_with_required_fields,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"ending_before", &Payouts::ending_before, serde::FieldOptions{}>{},
                serde::FieldMeta<"entity_type", &Payouts::entity_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_code", &Payouts::error_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_message", &Payouts::error_message, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "expand_attempts",
                    &Payouts::expand_attempts,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"expiry_month", &Payouts::expiry_month, serde::FieldOptions{}>{},
                serde::FieldMeta<"expiry_year", &Payouts::expiry_year, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "external_account_account_holder_type",
                    &Payouts::external_account_account_holder_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"first_name", &Payouts::first_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"force_sync", &Payouts::force_sync, serde::FieldOptions{}>{},
                serde::FieldMeta<"form_layout", &Payouts::form_layout, serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_message", &Payouts::frm_message, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "funds_transfer_type",
                    &Payouts::funds_transfer_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "individual_details",
                    &Payouts::individual_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "individual_dob_day",
                    &Payouts::individual_dob_day,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "individual_dob_month",
                    &Payouts::individual_dob_month,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "individual_dob_year",
                    &Payouts::individual_dob_year,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "individual_id_number",
                    &Payouts::individual_id_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "individual_ssn_last_4",
                    &Payouts::individual_ssn_last_4,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"last_name", &Payouts::last_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"link", &Payouts::link, serde::FieldOptions{}>{},
                serde::FieldMeta<"locale", &Payouts::locale, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Payouts::merchant_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &Payouts::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_order_reference_id",
                    &Payouts::merchant_order_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"metadata", &Payouts::metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &Payouts::name, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_method", &Payouts::payment_method, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Payouts::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_types_info",
                    &Payouts::payment_method_types_info,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_attempt_id",
                    &Payouts::payout_attempt_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payout_id", &Payouts::payout_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"payout_link", &Payouts::payout_link, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_link_config",
                    &Payouts::payout_link_config,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payout_link_id", &Payouts::payout_link_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"payout_method", &Payouts::payout_method, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_method_data",
                    &Payouts::payout_method_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_method_id",
                    &Payouts::payout_method_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_method_type",
                    &Payouts::payout_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payout_token", &Payouts::payout_token, serde::FieldOptions{}>{},
                serde::FieldMeta<"payout_type", &Payouts::payout_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"phone", &Payouts::phone, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Payouts::phone_country_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"priority", &Payouts::priority, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Payouts::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "psp_customer_id",
                    &Payouts::psp_customer_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"psp_token", &Payouts::psp_token, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "publishable_key",
                    &Payouts::publishable_key,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"purpose", &Payouts::purpose, serde::FieldOptions{}>{},
                serde::FieldMeta<"recurring", &Payouts::recurring, serde::FieldOptions{}>{},
                serde::FieldMeta<"reference_id", &Payouts::reference_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "required_fields",
                    &Payouts::required_fields,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"return_url", &Payouts::return_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"routing", &Payouts::routing, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"sender_details", &Payouts::sender_details, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"session_expiry", &Payouts::session_expiry, serde::FieldOptions{}>{},
                serde::FieldMeta<"size", &Payouts::size, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "source_bank_data",
                    &Payouts::source_bank_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "source_of_funds",
                    &Payouts::source_of_funds,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"starting_after", &Payouts::starting_after, serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Payouts::status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "status_with_count",
                    &Payouts::status_with_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "telephone_number",
                    &Payouts::telephone_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"test_mode", &Payouts::test_mode, serde::FieldOptions{}>{},
                serde::FieldMeta<"token_type", &Payouts::token_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "tos_acceptance_date",
                    &Payouts::tos_acceptance_date,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "tos_acceptance_ip",
                    &Payouts::tos_acceptance_ip,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"total_count", &Payouts::total_count, serde::FieldOptions{}>{},
                serde::FieldMeta<"ui_config", &Payouts::ui_config, serde::FieldOptions{}>{},
                serde::FieldMeta<"unified_code", &Payouts::unified_code, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unified_message",
                    &Payouts::unified_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Payouts::value, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"vendor_details", &Payouts::vendor_details, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "payout_create_payout_link_config";
    }
};

} // namespace app::model::payouts
