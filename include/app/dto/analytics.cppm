module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:analytics;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::analytics {

class ActivePaymentsMetricsValue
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

class ApiEventDimensionsValue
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

class ApiEventFiltersValue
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

class ApiEventMetricsValue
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

class AuthEventDimensionsValue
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

class AuthEventFiltersValue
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

class AuthEventMetricsValue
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

class AuthEventsAnalyticsMetadata
{
public:
    void set_total_error_message_count(std::optional<std::uint64_t> value)
    {
        total_error_message_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>& get_total_error_message_count() const noexcept
    {
        return total_error_message_count;
    }

    std::optional<std::uint64_t> total_error_message_count{};
};

class AuthInfoValue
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

class DisputeDimensionsValue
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

class DisputeFiltersValue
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

class DisputeMetricsValue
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

class DisputesAnalyticsMetadata
{
public:
    void set_total_disputed_amount(std::optional<std::uint64_t> value)
    {
        total_disputed_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>& get_total_disputed_amount() const noexcept
    {
        return total_disputed_amount;
    }

    void set_total_dispute_lost_amount(std::optional<std::uint64_t> value)
    {
        total_dispute_lost_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>& get_total_dispute_lost_amount() const noexcept
    {
        return total_dispute_lost_amount;
    }

    std::optional<std::uint64_t> total_disputed_amount{};
    std::optional<std::uint64_t> total_dispute_lost_amount{};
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

class FrmDimensionsValue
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

class FrmFiltersValue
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

class FrmMetricsValue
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

enum class Granularity
{
    OneMin,
    FiveMin,
    FifteenMin,
    ThirtyMin,
    OneHour,
    OneDay,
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

class NameDescription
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

    void set_desc(std::string value)
    {
        desc = std::move(value);
    }

    [[nodiscard]] const std::string& get_desc() const noexcept
    {
        return desc;
    }

    std::string name{};
    std::string desc{};
};

class PaymentDimensionsValue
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

class PaymentDistributionsValue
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

class PaymentFiltersValue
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

class PaymentIntentDimensionsValue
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

class PaymentIntentFiltersValue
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

class PaymentIntentMetricsValue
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

class PaymentIntentsAnalyticsMetadata
{
public:
    void set_total_success_rate(std::optional<double> value)
    {
        total_success_rate = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_total_success_rate() const noexcept
    {
        return total_success_rate;
    }

    void set_total_success_rate_without_smart_retries(std::optional<double> value)
    {
        total_success_rate_without_smart_retries = std::move(value);
    }

    [[nodiscard]] const std::optional<double>&
    get_total_success_rate_without_smart_retries() const noexcept
    {
        return total_success_rate_without_smart_retries;
    }

    void set_total_smart_retried_amount(std::optional<std::uint64_t> value)
    {
        total_smart_retried_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_smart_retried_amount() const noexcept
    {
        return total_smart_retried_amount;
    }

    void set_total_smart_retried_amount_without_smart_retries(std::optional<std::uint64_t> value)
    {
        total_smart_retried_amount_without_smart_retries = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_smart_retried_amount_without_smart_retries() const noexcept
    {
        return total_smart_retried_amount_without_smart_retries;
    }

    void set_total_payment_processed_amount(std::optional<std::uint64_t> value)
    {
        total_payment_processed_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_amount() const noexcept
    {
        return total_payment_processed_amount;
    }

    void set_total_payment_processed_amount_without_smart_retries(
        std::optional<std::uint64_t> value
    )
    {
        total_payment_processed_amount_without_smart_retries = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_amount_without_smart_retries() const noexcept
    {
        return total_payment_processed_amount_without_smart_retries;
    }

    void set_total_smart_retried_amount_in_usd(std::optional<std::uint64_t> value)
    {
        total_smart_retried_amount_in_usd = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_smart_retried_amount_in_usd() const noexcept
    {
        return total_smart_retried_amount_in_usd;
    }

    void set_total_smart_retried_amount_without_smart_retries_in_usd(
        std::optional<std::uint64_t> value
    )
    {
        total_smart_retried_amount_without_smart_retries_in_usd = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_smart_retried_amount_without_smart_retries_in_usd() const noexcept
    {
        return total_smart_retried_amount_without_smart_retries_in_usd;
    }

    void set_total_payment_processed_amount_in_usd(std::optional<std::uint64_t> value)
    {
        total_payment_processed_amount_in_usd = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_amount_in_usd() const noexcept
    {
        return total_payment_processed_amount_in_usd;
    }

    void set_total_payment_processed_amount_without_smart_retries_in_usd(
        std::optional<std::uint64_t> value
    )
    {
        total_payment_processed_amount_without_smart_retries_in_usd = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_amount_without_smart_retries_in_usd() const noexcept
    {
        return total_payment_processed_amount_without_smart_retries_in_usd;
    }

    void set_total_payment_processed_count(std::optional<std::uint64_t> value)
    {
        total_payment_processed_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_count() const noexcept
    {
        return total_payment_processed_count;
    }

    void set_total_payment_processed_count_without_smart_retries(std::optional<std::uint64_t> value)
    {
        total_payment_processed_count_without_smart_retries = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_count_without_smart_retries() const noexcept
    {
        return total_payment_processed_count_without_smart_retries;
    }

    std::optional<double> total_success_rate{};
    std::optional<double> total_success_rate_without_smart_retries{};
    std::optional<std::uint64_t> total_smart_retried_amount{};
    std::optional<std::uint64_t> total_smart_retried_amount_without_smart_retries{};
    std::optional<std::uint64_t> total_payment_processed_amount{};
    std::optional<std::uint64_t> total_payment_processed_amount_without_smart_retries{};
    std::optional<std::uint64_t> total_smart_retried_amount_in_usd{};
    std::optional<std::uint64_t> total_smart_retried_amount_without_smart_retries_in_usd{};
    std::optional<std::uint64_t> total_payment_processed_amount_in_usd{};
    std::optional<std::uint64_t> total_payment_processed_amount_without_smart_retries_in_usd{};
    std::optional<std::uint64_t> total_payment_processed_count{};
    std::optional<std::uint64_t> total_payment_processed_count_without_smart_retries{};
};

class PaymentMetricsValue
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

class PaymentsAnalyticsMetadata
{
public:
    void set_total_payment_processed_amount(std::optional<std::uint64_t> value)
    {
        total_payment_processed_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_amount() const noexcept
    {
        return total_payment_processed_amount;
    }

    void set_total_payment_processed_amount_in_usd(std::optional<std::uint64_t> value)
    {
        total_payment_processed_amount_in_usd = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_amount_in_usd() const noexcept
    {
        return total_payment_processed_amount_in_usd;
    }

    void set_total_payment_processed_amount_without_smart_retries(
        std::optional<std::uint64_t> value
    )
    {
        total_payment_processed_amount_without_smart_retries = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_amount_without_smart_retries() const noexcept
    {
        return total_payment_processed_amount_without_smart_retries;
    }

    void set_total_payment_processed_amount_without_smart_retries_usd(
        std::optional<std::uint64_t> value
    )
    {
        total_payment_processed_amount_without_smart_retries_usd = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_amount_without_smart_retries_usd() const noexcept
    {
        return total_payment_processed_amount_without_smart_retries_usd;
    }

    void set_total_payment_processed_count(std::optional<std::uint64_t> value)
    {
        total_payment_processed_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_count() const noexcept
    {
        return total_payment_processed_count;
    }

    void set_total_payment_processed_count_without_smart_retries(std::optional<std::uint64_t> value)
    {
        total_payment_processed_count_without_smart_retries = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_payment_processed_count_without_smart_retries() const noexcept
    {
        return total_payment_processed_count_without_smart_retries;
    }

    void set_total_failure_reasons_count(std::optional<std::uint64_t> value)
    {
        total_failure_reasons_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_failure_reasons_count() const noexcept
    {
        return total_failure_reasons_count;
    }

    void set_total_failure_reasons_count_without_smart_retries(std::optional<std::uint64_t> value)
    {
        total_failure_reasons_count_without_smart_retries = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_failure_reasons_count_without_smart_retries() const noexcept
    {
        return total_failure_reasons_count_without_smart_retries;
    }

    std::optional<std::uint64_t> total_payment_processed_amount{};
    std::optional<std::uint64_t> total_payment_processed_amount_in_usd{};
    std::optional<std::uint64_t> total_payment_processed_amount_without_smart_retries{};
    std::optional<std::uint64_t> total_payment_processed_amount_without_smart_retries_usd{};
    std::optional<std::uint64_t> total_payment_processed_count{};
    std::optional<std::uint64_t> total_payment_processed_count_without_smart_retries{};
    std::optional<std::uint64_t> total_failure_reasons_count{};
    std::optional<std::uint64_t> total_failure_reasons_count_without_smart_retries{};
};

enum class QueryLimit
{
    Top5,
    Top10,
};

class RefundDimensionsValue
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

class RefundDistributionsValue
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

class RefundFiltersValue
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

class RefundMetricsValue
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

class RefundsAnalyticsMetadata
{
public:
    void set_total_refund_success_rate(std::optional<double> value)
    {
        total_refund_success_rate = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_total_refund_success_rate() const noexcept
    {
        return total_refund_success_rate;
    }

    void set_total_refund_processed_amount(std::optional<std::uint64_t> value)
    {
        total_refund_processed_amount = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_refund_processed_amount() const noexcept
    {
        return total_refund_processed_amount;
    }

    void set_total_refund_processed_amount_in_usd(std::optional<std::uint64_t> value)
    {
        total_refund_processed_amount_in_usd = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_refund_processed_amount_in_usd() const noexcept
    {
        return total_refund_processed_amount_in_usd;
    }

    void set_total_refund_processed_count(std::optional<std::uint64_t> value)
    {
        total_refund_processed_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_refund_processed_count() const noexcept
    {
        return total_refund_processed_count;
    }

    void set_total_refund_reason_count(std::optional<std::uint64_t> value)
    {
        total_refund_reason_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>& get_total_refund_reason_count() const noexcept
    {
        return total_refund_reason_count;
    }

    void set_total_refund_error_message_count(std::optional<std::uint64_t> value)
    {
        total_refund_error_message_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_total_refund_error_message_count() const noexcept
    {
        return total_refund_error_message_count;
    }

    std::optional<double> total_refund_success_rate{};
    std::optional<std::uint64_t> total_refund_processed_amount{};
    std::optional<std::uint64_t> total_refund_processed_amount_in_usd{};
    std::optional<std::uint64_t> total_refund_processed_count{};
    std::optional<std::uint64_t> total_refund_reason_count{};
    std::optional<std::uint64_t> total_refund_error_message_count{};
};

enum class ReportColumns
{
    Payment,
};

enum class ReportType
{
    V2Payments,
    RevenueRecovery,
};

class SdkEventDimensionsValue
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

class SdkEventFiltersValue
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

class SdkEventMetricsValue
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

class AnalyticsMetadata
{
public:
    void set_current_time_range(TimeRangeValue value)
    {
        current_time_range = std::move(value);
    }

    [[nodiscard]] const TimeRangeValue& get_current_time_range() const noexcept
    {
        return current_time_range;
    }

    TimeRangeValue current_time_range{};
};

class ApiEventFilterValue
{
public:
    void set_dimension(ApiEventDimensionsValue value)
    {
        dimension = std::move(value);
    }

    [[nodiscard]] const ApiEventDimensionsValue& get_dimension() const noexcept
    {
        return dimension;
    }

    void set_values(std::vector<std::string> value)
    {
        values = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_values() const noexcept
    {
        return values;
    }

    ApiEventDimensionsValue dimension{};
    std::vector<std::string> values{};
};

class AuthEventFilterValue
{
public:
    void set_dimension(AuthEventDimensionsValue value)
    {
        dimension = std::move(value);
    }

    [[nodiscard]] const AuthEventDimensionsValue& get_dimension() const noexcept
    {
        return dimension;
    }

    void set_values(std::vector<std::string> value)
    {
        values = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_values() const noexcept
    {
        return values;
    }

    AuthEventDimensionsValue dimension{};
    std::vector<std::string> values{};
};

class DisputeFilterValue
{
public:
    void set_dimension(DisputeDimensionsValue value)
    {
        dimension = std::move(value);
    }

    [[nodiscard]] const DisputeDimensionsValue& get_dimension() const noexcept
    {
        return dimension;
    }

    void set_values(std::vector<std::string> value)
    {
        values = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_values() const noexcept
    {
        return values;
    }

    DisputeDimensionsValue dimension{};
    std::vector<std::string> values{};
};

class FilterValue
{
public:
    void set_dimension(PaymentDimensionsValue value)
    {
        dimension = std::move(value);
    }

    [[nodiscard]] const PaymentDimensionsValue& get_dimension() const noexcept
    {
        return dimension;
    }

    void set_values(std::vector<std::string> value)
    {
        values = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_values() const noexcept
    {
        return values;
    }

    PaymentDimensionsValue dimension{};
    std::vector<std::string> values{};
};

class FrmFilterValue
{
public:
    void set_dimension(FrmDimensionsValue value)
    {
        dimension = std::move(value);
    }

    [[nodiscard]] const FrmDimensionsValue& get_dimension() const noexcept
    {
        return dimension;
    }

    void set_values(std::vector<std::string> value)
    {
        values = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_values() const noexcept
    {
        return values;
    }

    FrmDimensionsValue dimension{};
    std::vector<std::string> values{};
};

class MerchantWebhookUrl
{
public:
    void set_value(UrlValue v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const UrlValue& get_value() const noexcept
    {
        return value;
    }

    UrlValue value{};
};

class PaymentDistributionBody
{
public:
    void set_distribution_for(PaymentDistributionsValue value)
    {
        distribution_for = std::move(value);
    }

    [[nodiscard]] const PaymentDistributionsValue& get_distribution_for() const noexcept
    {
        return distribution_for;
    }

    void set_distribution_cardinality(QueryLimit value)
    {
        distribution_cardinality = std::move(value);
    }

    [[nodiscard]] const QueryLimit& get_distribution_cardinality() const noexcept
    {
        return distribution_cardinality;
    }

    PaymentDistributionsValue distribution_for{};
    QueryLimit distribution_cardinality{};
};

class PaymentIntentFilterValue
{
public:
    void set_dimension(PaymentIntentDimensionsValue value)
    {
        dimension = std::move(value);
    }

    [[nodiscard]] const PaymentIntentDimensionsValue& get_dimension() const noexcept
    {
        return dimension;
    }

    void set_values(std::vector<std::string> value)
    {
        values = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_values() const noexcept
    {
        return values;
    }

    PaymentIntentDimensionsValue dimension{};
    std::vector<std::string> values{};
};

class RefundDistributionBody
{
public:
    void set_distribution_for(RefundDistributionsValue value)
    {
        distribution_for = std::move(value);
    }

    [[nodiscard]] const RefundDistributionsValue& get_distribution_for() const noexcept
    {
        return distribution_for;
    }

    void set_distribution_cardinality(QueryLimit value)
    {
        distribution_cardinality = std::move(value);
    }

    [[nodiscard]] const QueryLimit& get_distribution_cardinality() const noexcept
    {
        return distribution_cardinality;
    }

    RefundDistributionsValue distribution_for{};
    QueryLimit distribution_cardinality{};
};

class RefundFilterValue
{
public:
    void set_dimension(RefundDimensionsValue value)
    {
        dimension = std::move(value);
    }

    [[nodiscard]] const RefundDimensionsValue& get_dimension() const noexcept
    {
        return dimension;
    }

    void set_values(std::vector<std::string> value)
    {
        values = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_values() const noexcept
    {
        return values;
    }

    RefundDimensionsValue dimension{};
    std::vector<std::string> values{};
};

class SdkEventFilterValue
{
public:
    void set_dimension(SdkEventDimensionsValue value)
    {
        dimension = std::move(value);
    }

    [[nodiscard]] const SdkEventDimensionsValue& get_dimension() const noexcept
    {
        return dimension;
    }

    void set_values(std::vector<std::string> value)
    {
        values = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_values() const noexcept
    {
        return values;
    }

    SdkEventDimensionsValue dimension{};
    std::vector<std::string> values{};
};

class TimeSeries
{
public:
    void set_granularity(Granularity value)
    {
        granularity = std::move(value);
    }

    [[nodiscard]] const Granularity& get_granularity() const noexcept
    {
        return granularity;
    }

    Granularity granularity{};
};

class GetDisputeMetricRequest
{
public:
    void set_time_series(std::optional<TimeSeries> value)
    {
        time_series = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeSeries>& get_time_series() const noexcept
    {
        return time_series;
    }

    void set_time_range(TimeRangeValue value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const TimeRangeValue& get_time_range() const noexcept
    {
        return time_range;
    }

    void set_group_by_names(std::vector<DisputeDimensionsValue> value)
    {
        group_by_names = std::move(value);
    }

    [[nodiscard]] const std::vector<DisputeDimensionsValue>& get_group_by_names() const noexcept
    {
        return group_by_names;
    }

    void set_filters(DisputeFiltersValue value)
    {
        filters = std::move(value);
    }

    [[nodiscard]] const DisputeFiltersValue& get_filters() const noexcept
    {
        return filters;
    }

    void set_metrics(std::vector<DisputeMetricsValue> value)
    {
        metrics = std::move(value);
    }

    [[nodiscard]] const std::vector<DisputeMetricsValue>& get_metrics() const noexcept
    {
        return metrics;
    }

    void set_delta(bool value)
    {
        delta = std::move(value);
    }

    [[nodiscard]] const bool& get_delta() const noexcept
    {
        return delta;
    }

    std::optional<TimeSeries> time_series{};
    std::vector<DisputeDimensionsValue> group_by_names{};
    std::vector<DisputeMetricsValue> metrics{};
    bool delta{};
    DisputeFiltersValue filters{};
    TimeRangeValue time_range{};
};

class GetPaymentIntentMetricRequest
{
public:
    void set_time_series(std::optional<TimeSeries> value)
    {
        time_series = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeSeries>& get_time_series() const noexcept
    {
        return time_series;
    }

    void set_time_range(TimeRangeValue value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const TimeRangeValue& get_time_range() const noexcept
    {
        return time_range;
    }

    void set_group_by_names(std::vector<PaymentIntentDimensionsValue> value)
    {
        group_by_names = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentIntentDimensionsValue>&
    get_group_by_names() const noexcept
    {
        return group_by_names;
    }

    void set_filters(PaymentIntentFiltersValue value)
    {
        filters = std::move(value);
    }

    [[nodiscard]] const PaymentIntentFiltersValue& get_filters() const noexcept
    {
        return filters;
    }

    void set_metrics(std::vector<PaymentIntentMetricsValue> value)
    {
        metrics = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentIntentMetricsValue>& get_metrics() const noexcept
    {
        return metrics;
    }

    void set_delta(bool value)
    {
        delta = std::move(value);
    }

    [[nodiscard]] const bool& get_delta() const noexcept
    {
        return delta;
    }

    std::optional<TimeSeries> time_series{};
    std::vector<PaymentIntentDimensionsValue> group_by_names{};
    std::vector<PaymentIntentMetricsValue> metrics{};
    bool delta{};
    PaymentIntentFiltersValue filters{};
    TimeRangeValue time_range{};
};

class GetPaymentMetricRequest
{
public:
    void set_time_series(std::optional<TimeSeries> value)
    {
        time_series = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeSeries>& get_time_series() const noexcept
    {
        return time_series;
    }

    void set_time_range(TimeRangeValue value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const TimeRangeValue& get_time_range() const noexcept
    {
        return time_range;
    }

    void set_group_by_names(std::vector<PaymentDimensionsValue> value)
    {
        group_by_names = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentDimensionsValue>& get_group_by_names() const noexcept
    {
        return group_by_names;
    }

    void set_filters(PaymentFiltersValue value)
    {
        filters = std::move(value);
    }

    [[nodiscard]] const PaymentFiltersValue& get_filters() const noexcept
    {
        return filters;
    }

    void set_metrics(std::vector<PaymentMetricsValue> value)
    {
        metrics = std::move(value);
    }

    [[nodiscard]] const std::vector<PaymentMetricsValue>& get_metrics() const noexcept
    {
        return metrics;
    }

    void set_distribution(std::optional<PaymentDistributionBody> value)
    {
        distribution = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentDistributionBody>& get_distribution() const noexcept
    {
        return distribution;
    }

    void set_delta(bool value)
    {
        delta = std::move(value);
    }

    [[nodiscard]] const bool& get_delta() const noexcept
    {
        return delta;
    }

    std::optional<TimeSeries> time_series{};
    std::vector<PaymentDimensionsValue> group_by_names{};
    std::vector<PaymentMetricsValue> metrics{};
    std::optional<PaymentDistributionBody> distribution{};
    bool delta{};
    PaymentFiltersValue filters{};
    TimeRangeValue time_range{};
};

class GetRefundMetricRequest
{
public:
    void set_time_series(std::optional<TimeSeries> value)
    {
        time_series = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeSeries>& get_time_series() const noexcept
    {
        return time_series;
    }

    void set_time_range(TimeRangeValue value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const TimeRangeValue& get_time_range() const noexcept
    {
        return time_range;
    }

    void set_group_by_names(std::vector<RefundDimensionsValue> value)
    {
        group_by_names = std::move(value);
    }

    [[nodiscard]] const std::vector<RefundDimensionsValue>& get_group_by_names() const noexcept
    {
        return group_by_names;
    }

    void set_filters(RefundFiltersValue value)
    {
        filters = std::move(value);
    }

    [[nodiscard]] const RefundFiltersValue& get_filters() const noexcept
    {
        return filters;
    }

    void set_metrics(std::vector<RefundMetricsValue> value)
    {
        metrics = std::move(value);
    }

    [[nodiscard]] const std::vector<RefundMetricsValue>& get_metrics() const noexcept
    {
        return metrics;
    }

    void set_distribution(std::optional<RefundDistributionBody> value)
    {
        distribution = std::move(value);
    }

    [[nodiscard]] const std::optional<RefundDistributionBody>& get_distribution() const noexcept
    {
        return distribution;
    }

    void set_delta(bool value)
    {
        delta = std::move(value);
    }

    [[nodiscard]] const bool& get_delta() const noexcept
    {
        return delta;
    }

    std::optional<TimeSeries> time_series{};
    std::vector<RefundDimensionsValue> group_by_names{};
    std::vector<RefundMetricsValue> metrics{};
    std::optional<RefundDistributionBody> distribution{};
    bool delta{};
    RefundFiltersValue filters{};
    TimeRangeValue time_range{};
};

class ReportRequest
{
public:
    void set_time_range(TimeRangeValue value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const TimeRangeValue& get_time_range() const noexcept
    {
        return time_range;
    }

    void set_emails(std::optional<std::vector<EmailValue>> value)
    {
        emails = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<EmailValue>>& get_emails() const noexcept
    {
        return emails;
    }

    void set_return_url(std::optional<MerchantWebhookUrl> value)
    {
        return_url = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantWebhookUrl>& get_return_url() const noexcept
    {
        return return_url;
    }

    void set_report_type(ReportType value)
    {
        report_type = std::move(value);
    }

    [[nodiscard]] const ReportType& get_report_type() const noexcept
    {
        return report_type;
    }

    void set_columns(std::optional<ReportColumns> value)
    {
        columns = std::move(value);
    }

    [[nodiscard]] const std::optional<ReportColumns>& get_columns() const noexcept
    {
        return columns;
    }

    std::optional<std::vector<EmailValue>> emails{};
    std::optional<MerchantWebhookUrl> return_url{};
    ReportType report_type{};
    std::optional<ReportColumns> columns{};
    TimeRangeValue time_range{};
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
class Analytics : public core::behavior::Query<Analytics>
{
public:
    SecretSerdeValueValue value{};
    std::optional<std::uint64_t> total_error_message_count{};
    std::optional<std::uint64_t> total_disputed_amount{};
    std::optional<std::uint64_t> total_dispute_lost_amount{};
    std::string name{};
    std::string desc{};
    std::optional<double> total_success_rate{};
    std::optional<double> total_success_rate_without_smart_retries{};
    std::optional<std::uint64_t> total_smart_retried_amount{};
    std::optional<std::uint64_t> total_smart_retried_amount_without_smart_retries{};
    std::optional<std::uint64_t> total_payment_processed_amount{};
    std::optional<std::uint64_t> total_payment_processed_amount_without_smart_retries{};
    std::optional<std::uint64_t> total_smart_retried_amount_in_usd{};
    std::optional<std::uint64_t> total_smart_retried_amount_without_smart_retries_in_usd{};
    std::optional<std::uint64_t> total_payment_processed_amount_in_usd{};
    std::optional<std::uint64_t> total_payment_processed_amount_without_smart_retries_in_usd{};
    std::optional<std::uint64_t> total_payment_processed_count{};
    std::optional<std::uint64_t> total_payment_processed_count_without_smart_retries{};
    std::optional<std::uint64_t> total_payment_processed_amount_without_smart_retries_usd{};
    std::optional<std::uint64_t> total_failure_reasons_count{};
    std::optional<std::uint64_t> total_failure_reasons_count_without_smart_retries{};
    std::optional<double> total_refund_success_rate{};
    std::optional<std::uint64_t> total_refund_processed_amount{};
    std::optional<std::uint64_t> total_refund_processed_amount_in_usd{};
    std::optional<std::uint64_t> total_refund_processed_count{};
    std::optional<std::uint64_t> total_refund_reason_count{};
    std::optional<std::uint64_t> total_refund_error_message_count{};
    std::int64_t count{};
    std::string status{};
    std::optional<std::string> refunds_status{};
    std::optional<std::string> dispute_status{};
    std::int64_t first_attempt{};
    TimeRangeValue current_time_range{};
    SecretSerdeValueValue dimension{};
    std::vector<std::string> values{};
    std::vector<ApiEventFilterValue> query_data{};
    SecretSerdeValueValue meta_data{};
    std::vector<ActivePaymentsMetricsValue> metrics{};
    std::vector<ApiEventDimensionsValue> group_by_names{};
    std::optional<std::vector<NameDescription>> download_dimensions{};
    std::vector<NameDescription> dimensions{};
    SecretSerdeValueValue distribution_for{};
    QueryLimit distribution_cardinality{};
    Granularity granularity{};
    std::optional<TimeSeries> time_series{};
    bool delta{};
    std::optional<SecretSerdeValueValue> distribution{};
    std::optional<std::vector<EmailValue>> emails{};
    std::optional<MerchantWebhookUrl> return_url{};
    ReportType report_type{};
    std::optional<ReportColumns> columns{};
    std::optional<GetPaymentIntentMetricRequest> payment_intent{};
    std::optional<GetPaymentMetricRequest> payment_attempt{};
    std::optional<GetRefundMetricRequest> refund{};
    std::optional<GetDisputeMetricRequest> dispute{};
    ReportRequest request{};
    std::optional<MerchantIdValue> merchant_id{};
    AuthInfoValue auth{};
    EmailValue email{};
    std::optional<std::string> payment_response_hash_key{};

    std::vector<serde::Value> data{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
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
    uuids::uuid authentication_id{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Analytics>::audit_metadata(),
            core::behavior::Query<Analytics>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &Analytics::value, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_error_message_count",
                    &Analytics::total_error_message_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_disputed_amount",
                    &Analytics::total_disputed_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_dispute_lost_amount",
                    &Analytics::total_dispute_lost_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &Analytics::name, serde::FieldOptions{}>{},
                serde::FieldMeta<"desc", &Analytics::desc, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_success_rate",
                    &Analytics::total_success_rate,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_success_rate_without_smart_retries",
                    &Analytics::total_success_rate_without_smart_retries,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_smart_retried_amount",
                    &Analytics::total_smart_retried_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_smart_retried_amount_without_smart_retries",
                    &Analytics::total_smart_retried_amount_without_smart_retries,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_payment_processed_amount",
                    &Analytics::total_payment_processed_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_payment_processed_amount_without_smart_retries",
                    &Analytics::total_payment_processed_amount_without_smart_retries,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_smart_retried_amount_in_usd",
                    &Analytics::total_smart_retried_amount_in_usd,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_smart_retried_amount_without_smart_retries_in_usd",
                    &Analytics::total_smart_retried_amount_without_smart_retries_in_usd,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_payment_processed_amount_in_usd",
                    &Analytics::total_payment_processed_amount_in_usd,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_payment_processed_amount_without_smart_retries_in_usd",
                    &Analytics::total_payment_processed_amount_without_smart_retries_in_usd,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_payment_processed_count",
                    &Analytics::total_payment_processed_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_payment_processed_count_without_smart_retries",
                    &Analytics::total_payment_processed_count_without_smart_retries,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_payment_processed_amount_without_smart_retries_usd",
                    &Analytics::total_payment_processed_amount_without_smart_retries_usd,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_failure_reasons_count",
                    &Analytics::total_failure_reasons_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_failure_reasons_count_without_smart_retries",
                    &Analytics::total_failure_reasons_count_without_smart_retries,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_refund_success_rate",
                    &Analytics::total_refund_success_rate,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_refund_processed_amount",
                    &Analytics::total_refund_processed_amount,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_refund_processed_amount_in_usd",
                    &Analytics::total_refund_processed_amount_in_usd,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_refund_processed_count",
                    &Analytics::total_refund_processed_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_refund_reason_count",
                    &Analytics::total_refund_reason_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_refund_error_message_count",
                    &Analytics::total_refund_error_message_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"count", &Analytics::count, serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Analytics::status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "refunds_status",
                    &Analytics::refunds_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "dispute_status",
                    &Analytics::dispute_status,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"first_attempt", &Analytics::first_attempt, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "current_time_range",
                    &Analytics::current_time_range,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"dimension", &Analytics::dimension, serde::FieldOptions{}>{},
                serde::FieldMeta<"values", &Analytics::values, serde::FieldOptions{}>{},
                serde::FieldMeta<"query_data", &Analytics::query_data, serde::FieldOptions{}>{},
                serde::FieldMeta<"meta_data", &Analytics::meta_data, serde::FieldOptions{}>{},
                serde::FieldMeta<"metrics", &Analytics::metrics, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "group_by_names",
                    &Analytics::group_by_names,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "download_dimensions",
                    &Analytics::download_dimensions,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"dimensions", &Analytics::dimensions, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "distribution_for",
                    &Analytics::distribution_for,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "distribution_cardinality",
                    &Analytics::distribution_cardinality,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"granularity", &Analytics::granularity, serde::FieldOptions{}>{},
                serde::FieldMeta<"time_series", &Analytics::time_series, serde::FieldOptions{}>{},
                serde::FieldMeta<"delta", &Analytics::delta, serde::FieldOptions{}>{},
                serde::FieldMeta<"distribution", &Analytics::distribution, serde::FieldOptions{}>{},
                serde::FieldMeta<"emails", &Analytics::emails, serde::FieldOptions{}>{},
                serde::FieldMeta<"return_url", &Analytics::return_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"report_type", &Analytics::report_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"columns", &Analytics::columns, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_intent",
                    &Analytics::payment_intent,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_attempt",
                    &Analytics::payment_attempt,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"refund", &Analytics::refund, serde::FieldOptions{}>{},
                serde::FieldMeta<"dispute", &Analytics::dispute, serde::FieldOptions{}>{},
                serde::FieldMeta<"request", &Analytics::request, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &Analytics::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"auth", &Analytics::auth, serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &Analytics::email, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_response_hash_key",
                    &Analytics::payment_response_hash_key,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Analytics::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 62}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Analytics::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 63}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Analytics::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 64}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Analytics::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 65}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Analytics::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 66}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Analytics::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 67}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Analytics::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 68}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Analytics::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 69}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Analytics::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 70}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Analytics::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 71}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Analytics::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 72}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Analytics::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 73}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Analytics::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 74}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Analytics::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 75}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Analytics::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 76}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Analytics::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 77}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Analytics::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 78}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Analytics::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 79}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Analytics::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 80}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Analytics::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 81}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Analytics::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 82}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Analytics::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 83}>()>{},
                serde::FieldMeta<
                    "address",
                    &Analytics::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 84}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Analytics::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 85}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Analytics::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 86}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Analytics::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 87}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Analytics::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 88}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Analytics::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 89}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Analytics::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 90}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Analytics::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 91}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Analytics::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 92}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Analytics::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 93}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "name_description";
    }
};

} // namespace app::dto::analytics
