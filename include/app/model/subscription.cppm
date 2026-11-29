module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:subscription;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::model::subscription {

// ─── helper enums / row types retained from the original ───
enum class AccountReceivablesHandling
{
    NoAction,
    SchedulePaymentCollection,
    WriteOff
};

class AddressValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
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
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class CancelOption
{
    Immediately,
    EndOfTerm,
    SpecificDate
};

class CaptureMethodValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class ChargesHandling
{
    InvoiceImmediately,
    AddToUnbilledCharges
};

class ClientSecret
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class CreditOption
{
    None,
    Prorate,
    Full
};

class CurrencyValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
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
    void set_value(std::string value)
    {
        value = std::move(value);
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
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class FutureUsageValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class IntentStatusValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class InvoiceIdValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class InvoiceStatusValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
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
        value = std::move(value);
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
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class NextActionDataValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class PauseOption
{
    Immediately,
    EndOfTerm,
    SpecificDate
};

class PaymentExperienceValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class PaymentIdValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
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
        value = std::move(value);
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
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class PaymentTypeValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class PeriodUnit
{
    Day,
    Week,
    Month,
    Year
};

class PrimitiveDateTimeValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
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
        value = std::move(value);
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
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class RefundableCreditsHandling
{
    NoAction,
    ScheduleRefund
};

enum class ResumeOption
{
    Immediately,
    SpecificDate
};

class SubscriptionIdValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class SubscriptionItemType
{
    Plan,
    Addon
};

class SubscriptionStatusValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

enum class UnpaidInvoicesHandling
{
    NoAction,
    SchedulePaymentCollection
};

class UrlValue
{
public:
    void set_value(std::string value)
    {
        value = std::move(value);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class ConfirmSubscriptionPaymentDetails
{
public:
    void set_shipping(std::optional<AddressValue> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressValue>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_billing(std::optional<AddressValue> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressValue>& get_billing() const noexcept
    {
        return billing;
    }

    void set_payment_method(PaymentMethodValue value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const PaymentMethodValue& get_payment_method() const noexcept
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

    void set_payment_method_data(std::optional<PaymentMethodDataRequestValue> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodDataRequestValue>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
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

    void set_payment_type(std::optional<PaymentTypeValue> value)
    {
        payment_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentTypeValue>& get_payment_type() const noexcept
    {
        return payment_type;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    std::optional<AddressValue> shipping{};
    std::optional<AddressValue> billing{};
    PaymentMethodValue payment_method{};
    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<PaymentMethodDataRequestValue> payment_method_data{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};
    std::optional<PaymentTypeValue> payment_type{};
    std::optional<std::string> payment_token{};
};

class CreateSubscriptionPaymentDetails
{
public:
    void set_return_url(UrlValue value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const UrlValue& get_return_url() const noexcept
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

    void set_payment_type(std::optional<PaymentTypeValue> value)
    {
        payment_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentTypeValue>& get_payment_type() const noexcept
    {
        return payment_type;
    }

    UrlValue return_url{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<PaymentTypeValue> payment_type{};
};

class Invoice
{
public:
    void set_id(InvoiceIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const InvoiceIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_subscription_id(SubscriptionIdValue value)
    {
        subscription_id = std::move(value);
    }

    [[nodiscard]] const SubscriptionIdValue& get_subscription_id() const noexcept
    {
        return subscription_id;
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

    void set_merchant_connector_id(MerchantConnectorAccountIdValue value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const MerchantConnectorAccountIdValue& get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_payment_intent_id(std::optional<PaymentIdValue> value)
    {
        payment_intent_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIdValue>& get_payment_intent_id() const noexcept
    {
        return payment_intent_id;
    }

    void set_payment_method_id(std::optional<std::string> value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    void set_customer_id(CustomerIdValue value)
    {
        customer_id = std::move(value);
    }

    [[nodiscard]] const CustomerIdValue& get_customer_id() const noexcept
    {
        return customer_id;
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

    void set_status(InvoiceStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const InvoiceStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_billing_processor_invoice_id(std::optional<std::string> value)
    {
        billing_processor_invoice_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_billing_processor_invoice_id() const noexcept
    {
        return billing_processor_invoice_id;
    }

    SubscriptionIdValue subscription_id{};
    MerchantIdValue merchant_id{};
    ProfileIdValue profile_id{};
    MerchantConnectorAccountIdValue merchant_connector_id{};
    std::optional<PaymentIdValue> payment_intent_id{};
    std::optional<std::string> payment_method_id{};
    CustomerIdValue customer_id{};
    MinorUnitValue amount{};
    CurrencyValue currency{};
    InvoiceStatusValue status{};
    std::optional<std::string> billing_processor_invoice_id{};
    InvoiceIdValue id{};
};

class PaymentDetails
{
public:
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

    void set_payment_method_data(std::optional<PaymentMethodDataRequestValue> value)
    {
        payment_method_data = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodDataRequestValue>&
    get_payment_method_data() const noexcept
    {
        return payment_method_data;
    }

    void set_setup_future_usage(std::optional<FutureUsageValue> value)
    {
        setup_future_usage = std::move(value);
    }

    [[nodiscard]] const std::optional<FutureUsageValue>& get_setup_future_usage() const noexcept
    {
        return setup_future_usage;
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

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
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

    void set_payment_type(std::optional<PaymentTypeValue> value)
    {
        payment_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentTypeValue>& get_payment_type() const noexcept
    {
        return payment_type;
    }

    void set_payment_method_id(std::optional<std::string> value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    std::optional<PaymentMethodValue> payment_method{};
    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<PaymentMethodDataRequestValue> payment_method_data{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};
    std::optional<UrlValue> return_url{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<PaymentTypeValue> payment_type{};
    std::optional<std::string> payment_method_id{};
};

class PaymentResponseData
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

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_connector(std::optional<std::string> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector() const noexcept
    {
        return connector;
    }

    void set_payment_method_id(std::optional<std::string> value)
    {
        payment_method_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_id() const noexcept
    {
        return payment_method_id;
    }

    void set_return_url(std::optional<UrlValue> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<UrlValue>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_next_action(std::optional<NextActionDataValue> value)
    {
        next_action = std::move(value);
    }

    [[nodiscard]] const std::optional<NextActionDataValue>& get_next_action() const noexcept
    {
        return next_action;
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

    void set_payment_method_type(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_client_secret(std::optional<std::string> value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_billing(std::optional<AddressValue> value)
    {
        billing = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressValue>& get_billing() const noexcept
    {
        return billing;
    }

    void set_shipping(std::optional<AddressValue> value)
    {
        shipping = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressValue>& get_shipping() const noexcept
    {
        return shipping;
    }

    void set_payment_type(std::optional<PaymentTypeValue> value)
    {
        payment_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentTypeValue>& get_payment_type() const noexcept
    {
        return payment_type;
    }

    void set_payment_token(std::optional<std::string> value)
    {
        payment_token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_token() const noexcept
    {
        return payment_token;
    }

    PaymentIdValue payment_id{};
    IntentStatusValue status{};
    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<std::string> connector{};
    std::optional<std::string> payment_method_id{};
    std::optional<UrlValue> return_url{};
    std::optional<NextActionDataValue> next_action{};
    std::optional<PaymentExperienceValue> payment_experience{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<std::string> client_secret{};
    std::optional<AddressValue> billing{};
    std::optional<AddressValue> shipping{};
    std::optional<PaymentTypeValue> payment_type{};
    std::optional<std::string> payment_token{};
};

class SubscriptionItemPrices
{
public:
    void set_price_id(std::string value)
    {
        price_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_price_id() const noexcept
    {
        return price_id;
    }

    void set_item_id(std::optional<std::string> value)
    {
        item_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_item_id() const noexcept
    {
        return item_id;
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

    void set_interval(PeriodUnit value)
    {
        interval = value;
    }

    [[nodiscard]] const PeriodUnit& get_interval() const noexcept
    {
        return interval;
    }

    void set_interval_count(std::int64_t value)
    {
        interval_count = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_interval_count() const noexcept
    {
        return interval_count;
    }

    void set_trial_period(std::optional<std::int64_t> value)
    {
        trial_period = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_trial_period() const noexcept
    {
        return trial_period;
    }

    void set_trial_period_unit(std::optional<PeriodUnit> value)
    {
        trial_period_unit = std::move(value);
    }

    [[nodiscard]] const std::optional<PeriodUnit>& get_trial_period_unit() const noexcept
    {
        return trial_period_unit;
    }

    std::string price_id{};
    std::optional<std::string> item_id{};
    MinorUnitValue amount{};
    CurrencyValue currency{};
    PeriodUnit interval{};
    std::int64_t interval_count{};
    std::optional<std::int64_t> trial_period{};
    std::optional<PeriodUnit> trial_period_unit{};
};

class SubscriptionLineItem
{
public:
    void set_item_id(std::string value)
    {
        item_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_item_id() const noexcept
    {
        return item_id;
    }

    void set_item_type(std::string value)
    {
        item_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_item_type() const noexcept
    {
        return item_type;
    }

    void set_description(std::string value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::string& get_description() const noexcept
    {
        return description;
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

    void set_quantity(std::int64_t value)
    {
        quantity = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_quantity() const noexcept
    {
        return quantity;
    }

    std::string item_id{};
    std::string item_type{};
    std::string description{};
    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::int64_t quantity{};
};

enum class UnbilledChargesOption
{
    Invoice,
    Delete
};

// ─── shared serde value used for merged field conflicts ───
struct SecretSerdeValueValue
{
    std::string value{};

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }
};

// ─── unified model ───
class Subscription : public core::behavior::Query<Subscription>
{
public:
    std::optional<AccountReceivablesHandling> account_receivables_handling{};
    MinorUnitValue amount{};
    std::optional<AuthenticationTypeValue> authentication_type{};
    std::optional<AddressValue> billing{};
    std::optional<std::string> billing_processor_invoice_id{};
    std::optional<std::string> billing_processor_subscription_id{};
    std::optional<PrimitiveDateTimeValue> cancel_at{};
    std::optional<CancelOption> cancel_option{};
    std::optional<std::string> cancel_reason_code{};
    std::optional<PrimitiveDateTimeValue> cancelled_at{};
    std::optional<CaptureMethodValue> capture_method{};
    std::optional<ChargesHandling> charges_handling{};
    SecretSerdeValueValue client_secret{};
    bool confirm{};
    std::optional<std::string> connector{};
    std::optional<std::string> coupon{};
    std::optional<std::string> coupon_code{};
    std::optional<CreditOption> credit_option_for_current_term_charges{};
    CurrencyValue currency{};
    std::optional<CustomerAcceptanceValue> customer_acceptance{};
    uuids::uuid customer_id{};
    std::optional<std::string> description{};
    std::optional<std::string> error_code{};
    std::optional<std::string> error_message{};
    PeriodUnit interval{};
    std::int64_t interval_count{};
    std::optional<Invoice> invoice{};
    uuids::uuid item_id{};
    uuids::uuid item_price_id{};
    SecretSerdeValueValue item_type{};
    std::vector<SubscriptionLineItem> line_items{};
    MerchantConnectorAccountIdValue merchant_connector_id{};
    MerchantIdValue merchant_id{};
    std::optional<std::string> merchant_reference_id{};
    std::string name{};
    std::optional<NextActionDataValue> next_action{};
    std::optional<PrimitiveDateTimeValue> next_billing_at{};
    std::optional<bool> off_session{};
    std::optional<PrimitiveDateTimeValue> pause_at{};
    std::optional<PauseOption> pause_option{};
    std::optional<PrimitiveDateTimeValue> paused_at{};
    std::optional<PaymentResponseData> payment{};
    SecretSerdeValueValue payment_details{};
    std::optional<PaymentExperienceValue> payment_experience{};
    PaymentIdValue payment_id{};
    std::optional<PaymentIdValue> payment_intent_id{};
    std::optional<PaymentMethodValue> payment_method{};
    std::optional<PaymentMethodDataRequestValue> payment_method_data{};
    std::optional<std::string> payment_method_id{};
    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<std::string> payment_token{};
    std::optional<PaymentTypeValue> payment_type{};
    uuids::uuid plan_id{};
    uuids::uuid price_id{};
    uuids::uuid profile_id{};
    std::int64_t quantity{};
    std::optional<RecurringDetailsValue> recurring_details{};
    std::optional<RefundableCreditsHandling> refundable_credits_handling{};
    std::optional<PrimitiveDateTimeValue> resume_date{};
    std::optional<ResumeOption> resume_option{};
    std::optional<UrlValue> return_url{};
    std::optional<FutureUsageValue> setup_future_usage{};
    std::optional<AddressValue> shipping{};
    SecretSerdeValueValue status{};
    SubscriptionIdValue subscription_id{};
    std::optional<std::int64_t> trial_period{};
    std::optional<PeriodUnit> trial_period_unit{};
    std::optional<UnbilledChargesOption> unbilled_charges_option{};
    std::optional<UnpaidInvoicesHandling> unpaid_invoices_handling{};
    std::string value{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Subscription>::audit_metadata(),
            core::behavior::Query<Subscription>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "account_receivables_handling",
                    &Subscription::account_receivables_handling,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &Subscription::amount, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_type",
                    &Subscription::authentication_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"billing", &Subscription::billing, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_processor_invoice_id",
                    &Subscription::billing_processor_invoice_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_processor_subscription_id",
                    &Subscription::billing_processor_subscription_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"cancel_at", &Subscription::cancel_at, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cancel_option",
                    &Subscription::cancel_option,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cancel_reason_code",
                    &Subscription::cancel_reason_code,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"cancelled_at", &Subscription::cancelled_at, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "capture_method",
                    &Subscription::capture_method,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "charges_handling",
                    &Subscription::charges_handling,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "client_secret",
                    &Subscription::client_secret,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"confirm", &Subscription::confirm, serde::FieldOptions{}>{},
                serde::FieldMeta<"connector", &Subscription::connector, serde::FieldOptions{}>{},
                serde::FieldMeta<"coupon", &Subscription::coupon, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"coupon_code", &Subscription::coupon_code, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "credit_option_for_current_term_charges",
                    &Subscription::credit_option_for_current_term_charges,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &Subscription::currency, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_acceptance",
                    &Subscription::customer_acceptance,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"customer_id", &Subscription::customer_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"description", &Subscription::description, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_code", &Subscription::error_code, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "error_message",
                    &Subscription::error_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"interval", &Subscription::interval, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "interval_count",
                    &Subscription::interval_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"invoice", &Subscription::invoice, serde::FieldOptions{}>{},
                serde::FieldMeta<"item_id", &Subscription::item_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "item_price_id",
                    &Subscription::item_price_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"item_type", &Subscription::item_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"line_items", &Subscription::line_items, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Subscription::merchant_connector_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"merchant_id", &Subscription::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Subscription::merchant_reference_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &Subscription::name, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"next_action", &Subscription::next_action, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "next_billing_at",
                    &Subscription::next_billing_at,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"off_session", &Subscription::off_session, serde::FieldOptions{}>{},
                serde::FieldMeta<"pause_at", &Subscription::pause_at, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"pause_option", &Subscription::pause_option, serde::FieldOptions{}>{},
                serde::FieldMeta<"paused_at", &Subscription::paused_at, serde::FieldOptions{}>{},
                serde::FieldMeta<"payment", &Subscription::payment, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_details",
                    &Subscription::payment_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_experience",
                    &Subscription::payment_experience,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_id", &Subscription::payment_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_intent_id",
                    &Subscription::payment_intent_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method",
                    &Subscription::payment_method,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Subscription::payment_method_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_id",
                    &Subscription::payment_method_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Subscription::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_token",
                    &Subscription::payment_token,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_type", &Subscription::payment_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"plan_id", &Subscription::plan_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"price_id", &Subscription::price_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Subscription::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"quantity", &Subscription::quantity, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recurring_details",
                    &Subscription::recurring_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "refundable_credits_handling",
                    &Subscription::refundable_credits_handling,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"resume_date", &Subscription::resume_date, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "resume_option",
                    &Subscription::resume_option,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"return_url", &Subscription::return_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "setup_future_usage",
                    &Subscription::setup_future_usage,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"shipping", &Subscription::shipping, serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Subscription::status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "subscription_id",
                    &Subscription::subscription_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"trial_period", &Subscription::trial_period, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "trial_period_unit",
                    &Subscription::trial_period_unit,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unbilled_charges_option",
                    &Subscription::unbilled_charges_option,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unpaid_invoices_handling",
                    &Subscription::unpaid_invoices_handling,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Subscription::value, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "create_subscription_request";
    }
};

} // namespace app::model::subscription
