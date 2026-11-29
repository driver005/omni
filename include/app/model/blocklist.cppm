module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:blocklist;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::model::blocklist {

class BatchBlocklistJobTypeValue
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

class BlocklistDataKindValue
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

class BlocklistLookupDataValue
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

enum class BlocklistRequest
{
    CardBin,
    Fingerprint,
    ExtendedCardBin,
    GenericCardBin,
};

class BlocklistTransactionTypeValue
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

class Card
{
public:
    void set_card_number(std::string value)
    {
        card_number = std::move(value);
    }

    [[nodiscard]] const std::string& get_card_number() const noexcept
    {
        return card_number;
    }

    std::string card_number{};
};

class GenerateFingerprintRequest
{
public:
    void set_data(std::string value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::string& get_data() const noexcept
    {
        return data;
    }

    void set_key(std::string value)
    {
        key = std::move(value);
    }

    [[nodiscard]] const std::string& get_key() const noexcept
    {
        return key;
    }

    std::string data{};
    std::string key{};
};

class GenerateFingerprintResponsePayload
{
public:
    void set_fingerprint_id(std::string value)
    {
        fingerprint_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_fingerprint_id() const noexcept
    {
        return fingerprint_id;
    }

    std::string fingerprint_id{};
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

class ToggleBlocklistQuery
{
public:
    void set_status(bool value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const bool& get_status() const noexcept
    {
        return status;
    }

    bool status{};
};

class ToggleBlocklistResponse
{
public:
    void set_blocklist_guard_status(std::string value)
    {
        blocklist_guard_status = std::move(value);
    }

    [[nodiscard]] const std::string& get_blocklist_guard_status() const noexcept
    {
        return blocklist_guard_status;
    }

    std::string blocklist_guard_status{};
};

class BatchBlocklistUploadQuery
{
public:
    void set_transaction_type(std::optional<BlocklistTransactionTypeValue> value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<BlocklistTransactionTypeValue>&
    get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    std::optional<BlocklistTransactionTypeValue> transaction_type{};
};

class BatchBlocklistUploadResponse
{
public:
    void set_job_id(std::string value)
    {
        job_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_job_id() const noexcept
    {
        return job_id;
    }

    void set_total_rows(std::uint32_t value)
    {
        total_rows = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_total_rows() const noexcept
    {
        return total_rows;
    }

    void set_status(BatchBlocklistJobStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const BatchBlocklistJobStatusValue& get_status() const noexcept
    {
        return status;
    }

    std::string job_id{};
    std::uint32_t total_rows{};
    BatchBlocklistJobStatusValue status{};
};

class BlocklistCountQuery
{
public:
    void set_data_kind(BlocklistDataKindValue value)
    {
        data_kind = std::move(value);
    }

    [[nodiscard]] const BlocklistDataKindValue& get_data_kind() const noexcept
    {
        return data_kind;
    }

    void set_transaction_type(std::optional<BlocklistTransactionTypeValue> value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<BlocklistTransactionTypeValue>&
    get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    BlocklistDataKindValue data_kind{};
    std::optional<BlocklistTransactionTypeValue> transaction_type{};
};

class BlocklistCountResponse
{
public:
    void set_data_kind(BlocklistDataKindValue value)
    {
        data_kind = std::move(value);
    }

    [[nodiscard]] const BlocklistDataKindValue& get_data_kind() const noexcept
    {
        return data_kind;
    }

    void set_total_count(std::size_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_total_count() const noexcept
    {
        return total_count;
    }

    // Upstream api_models:126 uses BTreeMap<usize, usize>; keys are ordered numerically.
    void set_counts_by_length(std::optional<std::map<std::string, std::size_t>> value)
    {
        counts_by_length = std::move(value);
    }

    [[nodiscard]] const std::optional<std::map<std::string, std::size_t>>&
    get_counts_by_length() const noexcept
    {
        return counts_by_length;
    }

    BlocklistDataKindValue data_kind{};
    std::size_t total_count{};
    std::optional<std::map<std::string, std::size_t>> counts_by_length{};
};

class BlocklistEntryRequest
{
public:
    void set_entry(BlocklistRequest value)
    {
        entry = std::move(value);
    }

    [[nodiscard]] const BlocklistRequest& get_entry() const noexcept
    {
        return entry;
    }

    void set_transaction_type(BlocklistTransactionTypeValue value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const BlocklistTransactionTypeValue& get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    BlocklistRequest entry{};
    BlocklistTransactionTypeValue transaction_type{};
};

class BlocklistExportQuery
{
public:
    void set_transaction_type(std::optional<BlocklistTransactionTypeValue> value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<BlocklistTransactionTypeValue>&
    get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    std::optional<BlocklistTransactionTypeValue> transaction_type{};
};

class BlocklistExportResponse
{
public:
    void set_export_id(std::string value)
    {
        export_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_export_id() const noexcept
    {
        return export_id;
    }

    void set_status(BatchBlocklistJobStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const BatchBlocklistJobStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_file_name(std::string value)
    {
        file_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_file_name() const noexcept
    {
        return file_name;
    }

    std::string export_id{};
    BatchBlocklistJobStatusValue status{};
    std::string file_name{};
};

class BlocklistLookupQuery
{
public:
    void set_data(BlocklistLookupDataValue value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const BlocklistLookupDataValue& get_data() const noexcept
    {
        return data;
    }

    void set_transaction_type(std::optional<BlocklistTransactionTypeValue> value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<BlocklistTransactionTypeValue>&
    get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    BlocklistLookupDataValue data{};
    std::optional<BlocklistTransactionTypeValue> transaction_type{};
};

class BlocklistLookupResponse
{
public:
    void set_data(std::string value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::string& get_data() const noexcept
    {
        return data;
    }

    void set_blocked(bool value)
    {
        blocked = std::move(value);
    }

    [[nodiscard]] const bool& get_blocked() const noexcept
    {
        return blocked;
    }

    void set_transaction_types(std::vector<BlocklistTransactionTypeValue> value)
    {
        transaction_types = std::move(value);
    }

    [[nodiscard]] const std::vector<BlocklistTransactionTypeValue>&
    get_transaction_types() const noexcept
    {
        return transaction_types;
    }

    std::string data{};
    bool blocked{};
    std::vector<BlocklistTransactionTypeValue> transaction_types{};
};

class BlocklistResponse
{
public:
    void set_fingerprint_id(std::string value)
    {
        fingerprint_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_fingerprint_id() const noexcept
    {
        return fingerprint_id;
    }

    void set_data_kind(BlocklistDataKindValue value)
    {
        data_kind = std::move(value);
    }

    [[nodiscard]] const BlocklistDataKindValue& get_data_kind() const noexcept
    {
        return data_kind;
    }

    void set_transaction_type(BlocklistTransactionTypeValue value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const BlocklistTransactionTypeValue& get_transaction_type() const noexcept
    {
        return transaction_type;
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

    std::string fingerprint_id{};
    BlocklistDataKindValue data_kind{};
    BlocklistTransactionTypeValue transaction_type{};
    std::optional<ProfileIdValue> profile_id{};
    PrimitiveDateTimeValue created_at{};
};

class BlocklistRowError
{
public:
    void set_row_index(std::size_t value)
    {
        row_index = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_row_index() const noexcept
    {
        return row_index;
    }

    void set_data_kind(BlocklistDataKindValue value)
    {
        data_kind = std::move(value);
    }

    [[nodiscard]] const BlocklistDataKindValue& get_data_kind() const noexcept
    {
        return data_kind;
    }

    void set_data(std::string value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::string& get_data() const noexcept
    {
        return data;
    }

    void set_reason(std::string value)
    {
        reason = std::move(value);
    }

    [[nodiscard]] const std::string& get_reason() const noexcept
    {
        return reason;
    }

    std::size_t row_index{};
    BlocklistDataKindValue data_kind{};
    std::string data{};
    std::string reason{};
};

class CloneBlocklistEntriesRequest
{
public:
    void set_target_profile_ids(std::vector<ProfileIdValue> value)
    {
        target_profile_ids = std::move(value);
    }

    [[nodiscard]] const std::vector<ProfileIdValue>& get_target_profile_ids() const noexcept
    {
        return target_profile_ids;
    }

    void set_transaction_type(std::optional<BlocklistTransactionTypeValue> value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<BlocklistTransactionTypeValue>&
    get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    std::vector<ProfileIdValue> target_profile_ids{};
    std::optional<BlocklistTransactionTypeValue> transaction_type{};
};

class CloneBlocklistEntriesResponse
{
public:
    void set_source_profile_id(ProfileIdValue value)
    {
        source_profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_source_profile_id() const noexcept
    {
        return source_profile_id;
    }

    void set_job_id(std::string value)
    {
        job_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_job_id() const noexcept
    {
        return job_id;
    }

    void set_status(BatchBlocklistJobStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const BatchBlocklistJobStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_target_profile_ids(std::vector<ProfileIdValue> value)
    {
        target_profile_ids = std::move(value);
    }

    [[nodiscard]] const std::vector<ProfileIdValue>& get_target_profile_ids() const noexcept
    {
        return target_profile_ids;
    }

    ProfileIdValue source_profile_id{};
    std::string job_id{};
    BatchBlocklistJobStatusValue status{};
    std::vector<ProfileIdValue> target_profile_ids{};
};

class ListBatchBlocklistJobsQuery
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

    void set_job_type(std::optional<BatchBlocklistJobTypeValue> value)
    {
        job_type = std::move(value);
    }

    [[nodiscard]] const std::optional<BatchBlocklistJobTypeValue>& get_job_type() const noexcept
    {
        return job_type;
    }

    std::optional<BatchBlocklistJobTypeValue> job_type{};
    PageOffsetValue offset{};
    PageSizeValue limit{};
};

class ListBlocklistQuery
{
public:
    void set_data_kind(BlocklistDataKindValue value)
    {
        data_kind = std::move(value);
    }

    [[nodiscard]] const BlocklistDataKindValue& get_data_kind() const noexcept
    {
        return data_kind;
    }

    void set_transaction_type(BlocklistTransactionTypeValue value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const BlocklistTransactionTypeValue& get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    void set_limit(std::uint16_t value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::uint16_t value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_offset() const noexcept
    {
        return offset;
    }

    BlocklistDataKindValue data_kind{};
    BlocklistTransactionTypeValue transaction_type{};
    std::uint16_t limit{};
    std::uint16_t offset{};
};

class ListBlocklistResponse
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

    void set_total_count(std::size_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_total_count() const noexcept
    {
        return total_count;
    }

    void set_data(std::vector<BlocklistResponse> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<BlocklistResponse>& get_data() const noexcept
    {
        return data;
    }

    std::size_t count{};
    std::size_t total_count{};
    std::vector<BlocklistResponse> data{};
};

class BatchBlocklistJobStatusResponse
{
public:
    void set_job_id(std::string value)
    {
        job_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_job_id() const noexcept
    {
        return job_id;
    }

    void set_merchant_id(std::string value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_job_type(BatchBlocklistJobTypeValue value)
    {
        job_type = std::move(value);
    }

    [[nodiscard]] const BatchBlocklistJobTypeValue& get_job_type() const noexcept
    {
        return job_type;
    }

    void set_file_name(std::optional<std::string> value)
    {
        file_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_file_name() const noexcept
    {
        return file_name;
    }

    void set_status(BatchBlocklistJobStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const BatchBlocklistJobStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_total_rows(std::uint32_t value)
    {
        total_rows = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_total_rows() const noexcept
    {
        return total_rows;
    }

    void set_succeeded_rows(std::uint32_t value)
    {
        succeeded_rows = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_succeeded_rows() const noexcept
    {
        return succeeded_rows;
    }

    void set_failed_rows(std::uint32_t value)
    {
        failed_rows = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_failed_rows() const noexcept
    {
        return failed_rows;
    }

    void set_metadata(std::optional<ProfileCloneJobMetadata> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileCloneJobMetadata>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_created_at(PrimitiveDateTimeValue value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_updated_at(PrimitiveDateTimeValue value)
    {
        updated_at = std::move(value);
    }

    [[nodiscard]] const PrimitiveDateTimeValue& get_updated_at() const noexcept
    {
        return updated_at;
    }

    void set_expires_at(std::optional<PrimitiveDateTimeValue> value)
    {
        expires_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>& get_expires_at() const noexcept
    {
        return expires_at;
    }

    void set_downloadable(bool value)
    {
        downloadable = std::move(value);
    }

    [[nodiscard]] const bool& get_downloadable() const noexcept
    {
        return downloadable;
    }

    void set_error_message(std::optional<std::string> value)
    {
        error_message = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error_message() const noexcept
    {
        return error_message;
    }

    void set_download_url(std::optional<std::string> value)
    {
        download_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_download_url() const noexcept
    {
        return download_url;
    }

    void set_download_url_expires_at(std::optional<PrimitiveDateTimeValue> value)
    {
        download_url_expires_at = std::move(value);
    }

    [[nodiscard]] const std::optional<PrimitiveDateTimeValue>&
    get_download_url_expires_at() const noexcept
    {
        return download_url_expires_at;
    }

    std::string job_id{};
    std::string merchant_id{};
    std::optional<ProfileIdValue> profile_id{};
    BatchBlocklistJobTypeValue job_type{};
    std::optional<std::string> file_name{};
    BatchBlocklistJobStatusValue status{};
    std::uint32_t total_rows{};
    std::uint32_t succeeded_rows{};
    std::uint32_t failed_rows{};
    std::optional<ProfileCloneJobMetadata> metadata{};
    std::optional<PrimitiveDateTimeValue> expires_at{};
    bool downloadable{};
    std::optional<std::string> error_message{};
    std::optional<std::string> download_url{};
    std::optional<PrimitiveDateTimeValue> download_url_expires_at{};
    PrimitiveDateTimeValue created_at{};
    PrimitiveDateTimeValue updated_at{};
};

class ListBatchBlocklistJobsResponse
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

    void set_total_count(std::size_t value)
    {
        total_count = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_total_count() const noexcept
    {
        return total_count;
    }

    void set_data(std::vector<BatchBlocklistJobStatusResponse> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::vector<BatchBlocklistJobStatusResponse>& get_data() const noexcept
    {
        return data;
    }

    std::size_t count{};
    std::size_t total_count{};
    std::vector<BatchBlocklistJobStatusResponse> data{};
};

// ─── unified model ───

class Blocklist : public core::behavior::Query<Blocklist>
{
public:
    std::string value{};
    std::string card_number{};
    std::vector<serde::Value> data{};
    std::string key{};
    std::string fingerprint_id{};
    bool status{};
    std::string blocklist_guard_status{};
    std::optional<BlocklistTransactionTypeValue> transaction_type{};
    std::string job_id{};
    std::uint32_t total_rows{};
    BlocklistDataKindValue data_kind{};
    std::size_t total_count{};
    std::optional<std::map<std::string, std::size_t>> counts_by_length{};
    BlocklistRequest entry{};
    std::string export_id{};
    std::optional<std::string> file_name{};
    bool blocked{};
    std::vector<BlocklistTransactionTypeValue> transaction_types{};
    std::optional<ProfileIdValue> profile_id{};
    std::size_t row_index{};
    std::string reason{};
    std::vector<ProfileIdValue> target_profile_ids{};
    ProfileIdValue source_profile_id{};
    std::optional<BatchBlocklistJobTypeValue> job_type{};
    std::size_t count{};
    std::string merchant_id{};
    std::uint32_t succeeded_rows{};
    std::uint32_t failed_rows{};
    std::optional<ProfileCloneJobMetadata> metadata{};
    std::optional<PrimitiveDateTimeValue> expires_at{};
    bool downloadable{};
    std::optional<std::string> error_message{};
    std::optional<std::string> download_url{};
    std::optional<PrimitiveDateTimeValue> download_url_expires_at{};

    /** @brief Reflection source; every entry names a plain public data member. */
    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Blocklist>::audit_metadata(),
            core::behavior::Query<Blocklist>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &Blocklist::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_number", &Blocklist::card_number, serde::FieldOptions{}>{},
                serde::FieldMeta<"data", &Blocklist::data, serde::FieldOptions{}>{},
                serde::FieldMeta<"key", &Blocklist::key, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "fingerprint_id",
                    &Blocklist::fingerprint_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Blocklist::status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "blocklist_guard_status",
                    &Blocklist::blocklist_guard_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_type",
                    &Blocklist::transaction_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"job_id", &Blocklist::job_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"total_rows", &Blocklist::total_rows, serde::FieldOptions{}>{},
                serde::FieldMeta<"data_kind", &Blocklist::data_kind, serde::FieldOptions{}>{},
                serde::FieldMeta<"total_count", &Blocklist::total_count, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "counts_by_length",
                    &Blocklist::counts_by_length,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"entry", &Blocklist::entry, serde::FieldOptions{}>{},
                serde::FieldMeta<"export_id", &Blocklist::export_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"file_name", &Blocklist::file_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"blocked", &Blocklist::blocked, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_types",
                    &Blocklist::transaction_types,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Blocklist::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"row_index", &Blocklist::row_index, serde::FieldOptions{}>{},
                serde::FieldMeta<"reason", &Blocklist::reason, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "target_profile_ids",
                    &Blocklist::target_profile_ids,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "source_profile_id",
                    &Blocklist::source_profile_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"job_type", &Blocklist::job_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"count", &Blocklist::count, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &Blocklist::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "succeeded_rows",
                    &Blocklist::succeeded_rows,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"failed_rows", &Blocklist::failed_rows, serde::FieldOptions{}>{},
                serde::FieldMeta<"metadata", &Blocklist::metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<"expires_at", &Blocklist::expires_at, serde::FieldOptions{}>{},
                serde::FieldMeta<"downloadable", &Blocklist::downloadable, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"error_message", &Blocklist::error_message, serde::FieldOptions{}>{},
                serde::FieldMeta<"download_url", &Blocklist::download_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "download_url_expires_at",
                    &Blocklist::download_url_expires_at,
                    serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "generate_fingerprint_request";
    }
};

} // namespace app::model::blocklist
