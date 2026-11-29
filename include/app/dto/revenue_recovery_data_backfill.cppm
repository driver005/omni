module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:revenue_recovery_data_backfill;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::revenue_recovery_data_backfill {

class AdditionalCardInfoValue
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

class CardNetworkValue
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

class CsvParsingError
{
public:
    void set_row_number(std::size_t value)
    {
        row_number = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_row_number() const noexcept
    {
        return row_number;
    }

    void set_error(std::string value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::string& get_error() const noexcept
    {
        return error;
    }

    std::size_t row_number{};
    std::string error{};
};

class GlobalPaymentIdValue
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


enum class RedisKeyType
{
    Status,
    Tokens,
};

class RetryStatsMigrationRecord
{
public:
    void set_cluster_key(std::string value)
    {
        cluster_key = std::move(value);
    }

    [[nodiscard]] const std::string& get_cluster_key() const noexcept
    {
        return cluster_key;
    }

    void set_stats(std::string value)
    {
        stats = std::move(value);
    }

    [[nodiscard]] const std::string& get_stats() const noexcept
    {
        return stats;
    }

    std::string cluster_key{};
    std::string stats{};
};


enum class ScheduledAtUpdate
{
    SetToNull,
    SetToDateTime,
};

class TempFileValue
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

class AccountUpdateHistoryRecord
{
public:
    void set_old_token(std::string value)
    {
        old_token = std::move(value);
    }

    [[nodiscard]] const std::string& get_old_token() const noexcept
    {
        return old_token;
    }

    void set_new_token(std::string value)
    {
        new_token = std::move(value);
    }

    [[nodiscard]] const std::string& get_new_token() const noexcept
    {
        return new_token;
    }

    void set_updated_at(PrimitiveDateTimeValue value)
    {
        updated_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_updated_at() const noexcept
    {
        return updated_at;
    }

    void set_old_token_info(std::optional<AdditionalCardInfoValue> value)
    {
        old_token_info = std::move(value);
    }

    [[nodiscard]] const std::optional<AdditionalCardInfoValue>& get_old_token_info() const noexcept
    {
        return old_token_info;
    }

    void set_new_token_info(std::optional<AdditionalCardInfoValue> value)
    {
        new_token_info = std::move(value);
    }

    [[nodiscard]] const std::optional<AdditionalCardInfoValue>& get_new_token_info() const noexcept
    {
        return new_token_info;
    }

    std::string old_token{};
    std::string new_token{};
    std::optional<AdditionalCardInfoValue> old_token_info{};
    std::optional<AdditionalCardInfoValue> new_token_info{};
    PrimitiveDateTimeValue updated_at{};
};

enum class BackfillError
{
    InvalidCardType,
    DatabaseError,
    RedisError,
    CsvParsingError,
    FileProcessingError,
};

class RevenueRecoveryBackfillRequest
{
public:
    void set_bin_number(std::optional<std::string> value)
    {
        bin_number = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_bin_number() const noexcept
    {
        return bin_number;
    }

    void set_customer_id_resp(std::string value)
    {
        customer_id_resp = std::move(value);
    }

    [[nodiscard]] const std::string& get_customer_id_resp() const noexcept
    {
        return customer_id_resp;
    }

    void set_connector_payment_id(std::optional<std::string> value)
    {
        connector_payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_connector_payment_id() const noexcept
    {
        return connector_payment_id;
    }

    void set_token(std::optional<std::string> value)
    {
        token = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_token() const noexcept
    {
        return token;
    }

    void set_exp_date(std::optional<std::string> value)
    {
        exp_date = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_exp_date() const noexcept
    {
        return exp_date;
    }

    void set_card_network(std::optional<CardNetworkValue> value)
    {
        card_network = std::move(value);
    }

    [[nodiscard]] const std::optional<CardNetworkValue>& get_card_network() const noexcept
    {
        return card_network;
    }

    void set_payment_method_sub_type(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_sub_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_sub_type() const noexcept
    {
        return payment_method_sub_type;
    }

    void set_clean_bank_name(std::optional<std::string> value)
    {
        clean_bank_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_clean_bank_name() const noexcept
    {
        return clean_bank_name;
    }

    void set_country_name(std::optional<std::string> value)
    {
        country_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_country_name() const noexcept
    {
        return country_name;
    }

    void set_daily_retry_history(std::optional<std::string> value)
    {
        daily_retry_history = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_daily_retry_history() const noexcept
    {
        return daily_retry_history;
    }

    void set_is_active(std::optional<bool> value)
    {
        is_active = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_active() const noexcept
    {
        return is_active;
    }

    void set_account_update_history(std::optional<std::vector<AccountUpdateHistoryRecord>> value)
    {
        account_update_history = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<AccountUpdateHistoryRecord>>&
    get_account_update_history() const noexcept
    {
        return account_update_history;
    }

    std::optional<std::string> bin_number{};
    std::string customer_id_resp{};
    std::optional<std::string> connector_payment_id{};
    std::optional<std::string> token{};
    std::optional<std::string> exp_date{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<PaymentMethodTypeValue> payment_method_sub_type{};
    std::optional<std::string> clean_bank_name{};
    std::optional<std::string> country_name{};
    std::optional<std::string> daily_retry_history{};
    std::optional<bool> is_active{};
    std::optional<std::vector<AccountUpdateHistoryRecord>> account_update_history{};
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
class RevenueRecoveryDataBackfill : public core::behavior::Query<RevenueRecoveryDataBackfill>
{
public:
    std::string value{};
    std::optional<std::string> cutoff_time{};
    std::size_t row_number{};
    std::string error{};
    bool exists{};
    std::int64_t ttl_seconds{};
    std::optional<serde::Value> data{};
    std::string cluster_key{};
    std::string stats{};
    std::size_t processed_records{};
    SecretSerdeValueValue failed_records{};
    bool unlocked{};
    bool updated{};
    std::string message{};
    std::string old_token{};
    std::string new_token{};
    std::optional<AdditionalCardInfoValue> old_token_info{};
    std::optional<AdditionalCardInfoValue> new_token_info{};
    RedisKeyType key_type{};
    std::vector<std::pair<std::size_t, RetryStatsMigrationRecord>> records{};
    TempFileValue file{};
    std::vector<CsvParsingError> row_errors{};
    std::string connector_customer_id{};
    GlobalPaymentIdValue payment_intent_id{};
    std::string payment_processor_token{};
    std::optional<ScheduledAtUpdate> scheduled_at{};
    std::optional<bool> is_hard_decline{};
    std::optional<std::string> error_code{};
    std::optional<std::string> card_type{};
    std::optional<std::string> card_exp_month{};
    std::optional<std::string> card_exp_year{};
    std::optional<CardNetworkValue> card_network{};
    std::optional<std::string> card_issuer{};
    std::optional<std::string> card_issuing_country{};
    std::optional<SecretSerdeValueValue> daily_retry_history{};
    std::optional<bool> is_active{};
    std::optional<std::vector<AccountUpdateHistoryRecord>> account_update_history{};
    std::optional<std::string> bin_number{};
    std::string customer_id_resp{};
    std::optional<std::string> connector_payment_id{};
    std::optional<std::string> token{};
    std::optional<std::string> exp_date{};
    std::optional<PaymentMethodTypeValue> payment_method_sub_type{};
    std::optional<std::string> clean_bank_name{};
    std::optional<std::string> country_name{};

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
    std::optional<std::string> client_secret{};
    std::optional<std::string> return_url{};
    uuids::uuid authentication_id{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<RevenueRecoveryDataBackfill>::audit_metadata(),
            core::behavior::Query<RevenueRecoveryDataBackfill>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "value",
                    &RevenueRecoveryDataBackfill::value,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cutoff_time",
                    &RevenueRecoveryDataBackfill::cutoff_time,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "row_number",
                    &RevenueRecoveryDataBackfill::row_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "error",
                    &RevenueRecoveryDataBackfill::error,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "exists",
                    &RevenueRecoveryDataBackfill::exists,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "ttl_seconds",
                    &RevenueRecoveryDataBackfill::ttl_seconds,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"data", &RevenueRecoveryDataBackfill::data, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "cluster_key",
                    &RevenueRecoveryDataBackfill::cluster_key,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "stats",
                    &RevenueRecoveryDataBackfill::stats,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "processed_records",
                    &RevenueRecoveryDataBackfill::processed_records,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "failed_records",
                    &RevenueRecoveryDataBackfill::failed_records,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "unlocked",
                    &RevenueRecoveryDataBackfill::unlocked,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "updated",
                    &RevenueRecoveryDataBackfill::updated,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "message",
                    &RevenueRecoveryDataBackfill::message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "old_token",
                    &RevenueRecoveryDataBackfill::old_token,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "new_token",
                    &RevenueRecoveryDataBackfill::new_token,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "old_token_info",
                    &RevenueRecoveryDataBackfill::old_token_info,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "new_token_info",
                    &RevenueRecoveryDataBackfill::new_token_info,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "key_type",
                    &RevenueRecoveryDataBackfill::key_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "records",
                    &RevenueRecoveryDataBackfill::records,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"file", &RevenueRecoveryDataBackfill::file, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "row_errors",
                    &RevenueRecoveryDataBackfill::row_errors,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_customer_id",
                    &RevenueRecoveryDataBackfill::connector_customer_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_intent_id",
                    &RevenueRecoveryDataBackfill::payment_intent_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_processor_token",
                    &RevenueRecoveryDataBackfill::payment_processor_token,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "scheduled_at",
                    &RevenueRecoveryDataBackfill::scheduled_at,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_hard_decline",
                    &RevenueRecoveryDataBackfill::is_hard_decline,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "error_code",
                    &RevenueRecoveryDataBackfill::error_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_type",
                    &RevenueRecoveryDataBackfill::card_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_exp_month",
                    &RevenueRecoveryDataBackfill::card_exp_month,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_exp_year",
                    &RevenueRecoveryDataBackfill::card_exp_year,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_network",
                    &RevenueRecoveryDataBackfill::card_network,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_issuer",
                    &RevenueRecoveryDataBackfill::card_issuer,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_issuing_country",
                    &RevenueRecoveryDataBackfill::card_issuing_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "daily_retry_history",
                    &RevenueRecoveryDataBackfill::daily_retry_history,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_active",
                    &RevenueRecoveryDataBackfill::is_active,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "account_update_history",
                    &RevenueRecoveryDataBackfill::account_update_history,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "bin_number",
                    &RevenueRecoveryDataBackfill::bin_number,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_id_resp",
                    &RevenueRecoveryDataBackfill::customer_id_resp,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_payment_id",
                    &RevenueRecoveryDataBackfill::connector_payment_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "token",
                    &RevenueRecoveryDataBackfill::token,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "exp_date",
                    &RevenueRecoveryDataBackfill::exp_date,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_sub_type",
                    &RevenueRecoveryDataBackfill::payment_method_sub_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "clean_bank_name",
                    &RevenueRecoveryDataBackfill::clean_bank_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "country_name",
                    &RevenueRecoveryDataBackfill::country_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "count",
                    &RevenueRecoveryDataBackfill::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &RevenueRecoveryDataBackfill::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &RevenueRecoveryDataBackfill::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &RevenueRecoveryDataBackfill::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &RevenueRecoveryDataBackfill::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &RevenueRecoveryDataBackfill::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &RevenueRecoveryDataBackfill::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &RevenueRecoveryDataBackfill::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 53}>()>{},
                serde::FieldMeta<
                    "connector",
                    &RevenueRecoveryDataBackfill::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 54}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &RevenueRecoveryDataBackfill::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 55}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &RevenueRecoveryDataBackfill::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 56}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &RevenueRecoveryDataBackfill::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 57}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &RevenueRecoveryDataBackfill::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 58}>()>{},
                serde::FieldMeta<
                    "amount",
                    &RevenueRecoveryDataBackfill::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 59}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &RevenueRecoveryDataBackfill::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 60}>()>{},
                serde::FieldMeta<
                    "currency",
                    &RevenueRecoveryDataBackfill::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 61}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &RevenueRecoveryDataBackfill::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 62}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &RevenueRecoveryDataBackfill::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 63}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &RevenueRecoveryDataBackfill::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 64}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &RevenueRecoveryDataBackfill::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 65}>()>{},
                serde::FieldMeta<
                    "email",
                    &RevenueRecoveryDataBackfill::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 66}>()>{},
                serde::FieldMeta<
                    "name",
                    &RevenueRecoveryDataBackfill::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 67}>()>{},
                serde::FieldMeta<
                    "phone",
                    &RevenueRecoveryDataBackfill::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 68}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &RevenueRecoveryDataBackfill::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 69}>()>{},
                serde::FieldMeta<
                    "address",
                    &RevenueRecoveryDataBackfill::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 70}>()>{},
                serde::FieldMeta<
                    "billing",
                    &RevenueRecoveryDataBackfill::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 71}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &RevenueRecoveryDataBackfill::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 72}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &RevenueRecoveryDataBackfill::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 73}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &RevenueRecoveryDataBackfill::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 74}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &RevenueRecoveryDataBackfill::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 75}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &RevenueRecoveryDataBackfill::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 76}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &RevenueRecoveryDataBackfill::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 77}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &RevenueRecoveryDataBackfill::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 78}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "account_update_history_record";
    }
};

} // namespace app::dto::revenue_recovery_data_backfill
