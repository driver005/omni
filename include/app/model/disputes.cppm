module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:disputes;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::model::disputes {

// ─── helper enums / row types retained from the original ───
class AdditionalDetailsValue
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

class DisputeStageValue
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

class DisputeStatusValue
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

enum class EvidenceType
{
    CancellationPolicy,
    CustomerCommunication,
    CustomerSignature,
    Receipt,
    RefundPolicy,
    ServiceDocumentation,
    ShippingDocumentation,
    InvoiceShowingDistinctTransactions,
    RecurringTransactionAgreement,
    UncategorizedFile,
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

class PaymentIdValue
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

class StringMinorUnitValue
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

class PlatformDisputeListItem
{
public:
    void set_dispute_id(std::string value)
    {
        dispute_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_dispute_id() const noexcept
    {
        return dispute_id;
    }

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

    void set_processor_merchant_id(std::optional<MerchantIdValue> value)
    {
        processor_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_processor_merchant_id() const noexcept
    {
        return processor_merchant_id;
    }

    void set_amount(StringMinorUnitValue value)
    {
        amount = std::move(value);
    }

    [[nodiscard]] const StringMinorUnitValue& get_amount() const noexcept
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

    void set_dispute_stage(DisputeStageValue value)
    {
        dispute_stage = std::move(value);
    }

    [[nodiscard]] const DisputeStageValue& get_dispute_stage() const noexcept
    {
        return dispute_stage;
    }

    void set_dispute_status(DisputeStatusValue value)
    {
        dispute_status = std::move(value);
    }

    [[nodiscard]] const DisputeStatusValue& get_dispute_status() const noexcept
    {
        return dispute_status;
    }

    void set_connector(std::string value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector() const noexcept
    {
        return connector;
    }

    void set_connector_status(std::string value)
    {
        connector_status = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector_status() const noexcept
    {
        return connector_status;
    }

    void set_connector_dispute_id(std::string value)
    {
        connector_dispute_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_connector_dispute_id() const noexcept
    {
        return connector_dispute_id;
    }

    void set_connector_reason(std::optional<std::string> value)
    {
        connector_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_reason() const noexcept
    {
        return connector_reason;
    }

    void set_connector_reason_code(std::optional<std::string> value)
    {
        connector_reason_code = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_reason_code() const noexcept
    {
        return connector_reason_code;
    }

    void set_challenge_required_by(std::optional<PrimitiveDateTimeValue> value)
    {
        challenge_required_by = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_challenge_required_by() const noexcept
    {
        return challenge_required_by;
    }

    void set_connector_created_at(std::optional<PrimitiveDateTimeValue> value)
    {
        connector_created_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_connector_created_at() const noexcept
    {
        return connector_created_at;
    }

    void set_connector_updated_at(std::optional<PrimitiveDateTimeValue> value)
    {
        connector_updated_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_connector_updated_at() const noexcept
    {
        return connector_updated_at;
    }

    void set_created_at(PrimitiveDateTimeValue value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created_at() const noexcept
    {
        return created_at;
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

    std::string dispute_id{};
    PaymentIdValue payment_id{};
    std::string attempt_id{};
    MerchantIdValue merchant_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    StringMinorUnitValue amount{};
    CurrencyValue currency{};
    DisputeStageValue dispute_stage{};
    DisputeStatusValue dispute_status{};
    std::string connector{};
    std::string connector_status{};
    std::string connector_dispute_id{};
    std::optional<std::string> connector_reason{};
    std::optional<std::string> connector_reason_code{};
    std::optional<PrimitiveDateTimeValue> challenge_required_by{};
    std::optional<PrimitiveDateTimeValue> connector_created_at{};
    std::optional<PrimitiveDateTimeValue> connector_updated_at{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    PrimitiveDateTimeValue created_at{};
};

// ─── unified model ───
class DisputeListGetConstraints
{
public:
    void set_dispute_id(std::optional<std::string> value)
    {
        dispute_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_dispute_id() const noexcept
    {
        return dispute_id;
    }

    void set_payment_id(std::optional<PaymentIdValue> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIdValue>& get_payment_id() const noexcept
    {
        return payment_id;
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

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_dispute_status(std::optional<std::vector<DisputeStatusValue>> value)
    {
        dispute_status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DisputeStatusValue>>&
    get_dispute_status() const noexcept
    {
        return dispute_status;
    }

    void set_dispute_stage(std::optional<std::vector<DisputeStageValue>> value)
    {
        dispute_stage = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DisputeStageValue>>&
    get_dispute_stage() const noexcept
    {
        return dispute_stage;
    }

    void set_reason(std::optional<std::string> value)
    {
        reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_reason() const noexcept
    {
        return reason;
    }

    void set_connector(std::optional<std::vector<std::string>> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_connector() const noexcept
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

    void set_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_time_range(std::optional<TimeRangeValue> value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeRangeValue>& get_time_range() const noexcept
    {
        return time_range;
    }

    std::optional<std::string> dispute_id{};
    std::optional<PaymentIdValue> payment_id{};
    PageSizeValue limit{};
    PageOffsetValue offset{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<std::vector<DisputeStatusValue>> dispute_status{};
    std::optional<std::vector<DisputeStageValue>> dispute_stage{};
    std::optional<std::string> reason{};
    std::optional<std::vector<std::string>> connector{};
    std::optional<std::vector<CurrencyValue>> currency{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    std::optional<TimeRangeValue> time_range{};
};

class PlatformDisputeListConstraints
{
public:
    void set_dispute_id(std::optional<std::string> value)
    {
        dispute_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_dispute_id() const noexcept
    {
        return dispute_id;
    }

    void set_payment_id(std::optional<PaymentIdValue> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentIdValue>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_processor_merchant_id(std::optional<MerchantIdValue> value)
    {
        processor_merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_processor_merchant_id() const noexcept
    {
        return processor_merchant_id;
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

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_dispute_status(std::optional<std::vector<DisputeStatusValue>> value)
    {
        dispute_status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DisputeStatusValue>>&
    get_dispute_status() const noexcept
    {
        return dispute_status;
    }

    void set_dispute_stage(std::optional<std::vector<DisputeStageValue>> value)
    {
        dispute_stage = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DisputeStageValue>>&
    get_dispute_stage() const noexcept
    {
        return dispute_stage;
    }

    void set_reason(std::optional<std::string> value)
    {
        reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_reason() const noexcept
    {
        return reason;
    }

    void set_connector(std::optional<std::vector<std::string>> value)
    {
        connector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_connector() const noexcept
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

    void set_merchant_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        merchant_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_merchant_connector_id() const noexcept
    {
        return merchant_connector_id;
    }

    void set_time_range(std::optional<TimeRangeValue> value)
    {
        time_range = std::move(value);
    }

    [[nodiscard]] const std::optional<TimeRangeValue>& get_time_range() const noexcept
    {
        return time_range;
    }

    std::optional<std::string> dispute_id{};
    std::optional<PaymentIdValue> payment_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    PageSizeValue limit{};
    PageOffsetValue offset{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<std::vector<DisputeStatusValue>> dispute_status{};
    std::optional<std::vector<DisputeStageValue>> dispute_stage{};
    std::optional<std::string> reason{};
    std::optional<std::vector<std::string>> connector{};
    std::optional<std::vector<CurrencyValue>> currency{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    std::optional<TimeRangeValue> time_range{};
};

class PlatformDisputeListFilters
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

    void set_dispute_status(std::vector<DisputeStatusValue> value)
    {
        dispute_status = std::move(value);
    }

    [[nodiscard]] const std::vector<DisputeStatusValue>& get_dispute_status() const noexcept
    {
        return dispute_status;
    }

    void set_dispute_stage(std::vector<DisputeStageValue> value)
    {
        dispute_stage = std::move(value);
    }

    [[nodiscard]] const std::vector<DisputeStageValue>& get_dispute_stage() const noexcept
    {
        return dispute_stage;
    }

    std::unordered_map<std::string, std::vector<MerchantConnectorInfoValue>> connector{};
    std::vector<CurrencyValue> currency{};
    std::vector<DisputeStatusValue> dispute_status{};
    std::vector<DisputeStageValue> dispute_stage{};
};

class DisputeListFilters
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

    void set_dispute_status(std::vector<DisputeStatusValue> value)
    {
        dispute_status = std::move(value);
    }

    [[nodiscard]] const std::vector<DisputeStatusValue>& get_dispute_status() const noexcept
    {
        return dispute_status;
    }

    void set_dispute_stage(std::vector<DisputeStageValue> value)
    {
        dispute_stage = std::move(value);
    }

    [[nodiscard]] const std::vector<DisputeStageValue>& get_dispute_stage() const noexcept
    {
        return dispute_stage;
    }

    std::unordered_map<std::string, std::vector<MerchantConnectorInfoValue>> connector{};
    std::vector<CurrencyValue> currency{};
    std::vector<DisputeStatusValue> dispute_status{};
    std::vector<DisputeStageValue> dispute_stage{};
};

class TimeRange : public core::behavior::Serializer<TimeRange>
{
public:
    void set_start_time(std::optional<std::string> value)
    {
        start_time = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_start_time() const noexcept
    {
        return start_time;
    }

    void set_end_time(std::optional<std::string> value)
    {
        end_time = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_end_time() const noexcept
    {
        return end_time;
    }

    std::optional<std::string> start_time{};
    std::optional<std::string> end_time{};
};


class Disputes : public core::behavior::Query<Disputes>
{
public:
    std::optional<std::string> access_activity_log{};
    std::optional<AdditionalDetailsValue> additional_details{};
    StringMinorUnitValue amount{};
    std::string attempt_id{};
    std::optional<std::string> billing_address{};
    std::optional<std::string> cancellation_policy{};
    std::optional<std::string> cancellation_policy_disclosure{};
    std::optional<std::string> cancellation_rebuttal{};
    std::optional<PrimitiveDateTimeValue> challenge_required_by{};
    std::vector<std::string> connector{};
    std::optional<PrimitiveDateTimeValue> connector_created_at{};
    std::string connector_dispute_id{};
    std::optional<std::string> connector_reason{};
    std::optional<std::string> connector_reason_code{};
    std::string connector_status{};
    std::optional<PrimitiveDateTimeValue> connector_updated_at{};
    std::size_t count{};
    std::vector<CurrencyValue> currency{};
    std::optional<std::string> customer_communication{};
    std::optional<std::string> customer_email_address{};
    std::optional<std::string> customer_name{};
    std::optional<std::string> customer_purchase_ip{};
    std::optional<std::string> customer_signature{};
    std::vector<PlatformDisputeListItem> data{};
    uuids::uuid dispute_id{};
    std::vector<DisputeStageValue> dispute_stage{};
    std::vector<DisputeStatusValue> dispute_status{};
    EvidenceType evidence_type{};
    std::string fetch_from{};
    std::string fetch_till{};
    FileMetadataResponseValue file_metadata_response{};
    std::optional<bool> force_sync{};
    std::optional<std::string> invoice_showing_distinct_transactions{};
    bool is_already_refunded{};
    std::optional<MerchantConnectorAccountIdValue> merchant_connector_id{};
    MerchantIdValue merchant_id{};
    uuids::uuid payment_id{};
    std::optional<MerchantIdValue> processor_merchant_id{};
    std::optional<std::string> product_description{};
    std::optional<ProfileIdValue> profile_id{};
    std::optional<std::string> reason{};
    std::optional<std::string> receipt{};
    std::optional<std::string> recurring_transaction_agreement{};
    std::optional<std::string> refund_policy{};
    std::optional<std::string> refund_policy_disclosure{};
    std::optional<std::string> refund_refusal_explanation{};
    std::optional<std::string> service_date{};
    std::optional<std::string> service_documentation{};
    std::optional<std::string> shipping_address{};
    std::optional<std::string> shipping_carrier{};
    std::optional<std::string> shipping_date{};
    std::optional<std::string> shipping_documentation{};
    std::optional<std::string> shipping_tracking_number{};
    std::unordered_map<std::string, std::int64_t> status_with_count{};
    std::int64_t total_count{};
    std::optional<std::string> uncategorized_file{};
    std::optional<std::string> uncategorized_text{};
    std::string value{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Disputes>::audit_metadata(),
            core::behavior::Query<Disputes>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "access_activity_log",
                    &Disputes::access_activity_log,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "additional_details",
                    &Disputes::additional_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &Disputes::amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"attempt_id", &Disputes::attempt_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_address",
                    &Disputes::billing_address,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cancellation_policy",
                    &Disputes::cancellation_policy,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cancellation_policy_disclosure",
                    &Disputes::cancellation_policy_disclosure,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cancellation_rebuttal",
                    &Disputes::cancellation_rebuttal,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "challenge_required_by",
                    &Disputes::challenge_required_by,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"connector", &Disputes::connector, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_created_at",
                    &Disputes::connector_created_at,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_dispute_id",
                    &Disputes::connector_dispute_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_reason",
                    &Disputes::connector_reason,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_reason_code",
                    &Disputes::connector_reason_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_status",
                    &Disputes::connector_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_updated_at",
                    &Disputes::connector_updated_at,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"count", &Disputes::count, serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &Disputes::currency, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_communication",
                    &Disputes::customer_communication,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_email_address",
                    &Disputes::customer_email_address,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"customer_name", &Disputes::customer_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_purchase_ip",
                    &Disputes::customer_purchase_ip,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_signature",
                    &Disputes::customer_signature,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"data", &Disputes::data, serde::FieldOptions{}>{},
                serde::FieldMeta<"dispute_id", &Disputes::dispute_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"dispute_stage", &Disputes::dispute_stage, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"dispute_status", &Disputes::dispute_status, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"evidence_type", &Disputes::evidence_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"fetch_from", &Disputes::fetch_from, serde::FieldOptions{}>{},
                serde::FieldMeta<"fetch_till", &Disputes::fetch_till, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "file_metadata_response",
                    &Disputes::file_metadata_response,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"force_sync", &Disputes::force_sync, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "invoice_showing_distinct_transactions",
                    &Disputes::invoice_showing_distinct_transactions,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_already_refunded",
                    &Disputes::is_already_refunded,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Disputes::merchant_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &Disputes::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_id", &Disputes::payment_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "processor_merchant_id",
                    &Disputes::processor_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "product_description",
                    &Disputes::product_description,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Disputes::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"reason", &Disputes::reason, serde::FieldOptions{}>{},
                serde::FieldMeta<"receipt", &Disputes::receipt, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recurring_transaction_agreement",
                    &Disputes::recurring_transaction_agreement,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"refund_policy", &Disputes::refund_policy, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "refund_policy_disclosure",
                    &Disputes::refund_policy_disclosure,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "refund_refusal_explanation",
                    &Disputes::refund_refusal_explanation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"service_date", &Disputes::service_date, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "service_documentation",
                    &Disputes::service_documentation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "shipping_address",
                    &Disputes::shipping_address,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "shipping_carrier",
                    &Disputes::shipping_carrier,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"shipping_date", &Disputes::shipping_date, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "shipping_documentation",
                    &Disputes::shipping_documentation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "shipping_tracking_number",
                    &Disputes::shipping_tracking_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "status_with_count",
                    &Disputes::status_with_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"total_count", &Disputes::total_count, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "uncategorized_file",
                    &Disputes::uncategorized_file,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "uncategorized_text",
                    &Disputes::uncategorized_text,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Disputes::value, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "dispute_response";
    }
};

} // namespace app::model::disputes
