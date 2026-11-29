module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:routing;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::model::routing {

enum class ComparisonType
{
    Equal,
    NotEqual,
    LessThan,
    LessThanEqual,
    GreaterThan,
    GreaterThanEqual,
};


enum class ContractBasedTimeScale
{
    Day,
    Month,
};

class CurrentBlockThreshold
{
public:
    void set_duration_in_mins(std::optional<std::uint64_t> value)
    {
        duration_in_mins = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>& get_duration_in_mins() const noexcept
    {
        return duration_in_mins;
    }

    void set_max_total_count(std::optional<std::uint64_t> value)
    {
        max_total_count = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>& get_max_total_count() const noexcept
    {
        return max_total_count;
    }

    std::optional<std::uint64_t> duration_in_mins{};
    std::optional<std::uint64_t> max_total_count{};
};

class DecisionEngineEliminationDataValue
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

enum class DecisionEngineRoutingTarget
{
    Volume,
    Rule,
    MultiObjective,
    Debit,
};

class DecisionEngineSuccessRateDataValue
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

class DynamicAlgorithmWithTimestamp
{
public:
    void set_algorithm_id(std::optional<std::string> value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_timestamp(std::int64_t value)
    {
        timestamp = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_timestamp() const noexcept
    {
        return timestamp;
    }

    std::optional<std::string> algorithm_id{};
    std::int64_t timestamp{};
};

enum class DynamicRoutingConfigParams
{
    PaymentMethod,
    PaymentMethodType,
    AuthenticationType,
    Currency,
    Country,
    CardNetwork,
    CardBin,
};

enum class DynamicRoutingFeatures
{
    Metrics,
    DynamicConnectorSelection,
    None,
};

enum class DynamicRoutingPayload
{
    SuccessBasedRoutingPayload,
    EliminationRoutingPayload,
};

enum class DynamicRoutingType
{
    SuccessRateBasedRouting,
    EliminationRouting,
    ContractBasedRouting,
};

class DynamicRoutingVolumeSplitQuery
{
public:
    void set_split(std::uint8_t value)
    {
        split = std::move(value);
    }

    [[nodiscard]] const std::uint8_t& get_split() const noexcept
    {
        return split;
    }

    std::uint8_t split{};
};

class EliminationAnalyserConfig
{
public:
    void set_bucket_size(std::optional<std::uint64_t> value)
    {
        bucket_size = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>& get_bucket_size() const noexcept
    {
        return bucket_size;
    }

    void set_bucket_leak_interval_in_secs(std::optional<std::uint64_t> value)
    {
        bucket_leak_interval_in_secs = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_bucket_leak_interval_in_secs() const noexcept
    {
        return bucket_leak_interval_in_secs;
    }

    std::optional<std::uint64_t> bucket_size{};
    std::optional<std::uint64_t> bucket_leak_interval_in_secs{};
};

class EliminationRoutingEventBucketConfig
{
public:
    void set_bucket_size(std::optional<std::uint64_t> value)
    {
        bucket_size = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>& get_bucket_size() const noexcept
    {
        return bucket_size;
    }

    void set_bucket_leak_interval_in_secs(std::optional<std::uint64_t> value)
    {
        bucket_leak_interval_in_secs = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint64_t>&
    get_bucket_leak_interval_in_secs() const noexcept
    {
        return bucket_leak_interval_in_secs;
    }

    std::optional<std::uint64_t> bucket_size{};
    std::optional<std::uint64_t> bucket_leak_interval_in_secs{};
};

class IfStatementValue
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

class LabelWithScoreEventResponse
{
public:
    void set_score(double value)
    {
        score = std::move(value);
    }

    [[nodiscard]] const double& get_score() const noexcept
    {
        return score;
    }

    void set_label(std::string value)
    {
        label = std::move(value);
    }

    [[nodiscard]] const std::string& get_label() const noexcept
    {
        return label;
    }

    double score{};
    std::string label{};
};

enum class LinkedRoutingConfigRetrieveResponse
{
    MerchantAccountBased,
    ProfileBased,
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


enum class RoutableChoiceSerde
{
    OnlyConnector,
    FullStruct,
};


enum class RoutingAlgorithmKind
{
    Single,
    Priority,
    VolumeSplit,
    Advanced,
    Dynamic,
    ThreeDsDecisionRule,
};

enum class RoutingAlgorithmSerde
{
    Single,
    Priority,
    VolumeSplit,
    Advanced,
    ThreeDsDecisionRule,
};

enum class RoutingAlgorithmWrapper
{
    Static,
    Dynamic,
};

enum class RoutingApproach
{
    Exploitation,
    Exploration,
    Elimination,
    ContractBased,
    Default,
};

class RoutingConfigName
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

class RoutingEntryResponse
{
public:
    void set_is_cutover(bool value)
    {
        is_cutover = std::move(value);
    }

    [[nodiscard]] const bool& get_is_cutover() const noexcept
    {
        return is_cutover;
    }

    void set_redirect_url(std::optional<std::string> value)
    {
        redirect_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_redirect_url() const noexcept
    {
        return redirect_url;
    }

    bool is_cutover{};
    std::optional<std::string> redirect_url{};
};

class RoutingIdValue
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

enum class RoutingKind
{
    Config,
    RoutingAlgorithm,
};

class RoutingMigrationPageTotals
{
public:
    void set_profiles(std::size_t value)
    {
        profiles = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_profiles() const noexcept
    {
        return profiles;
    }

    void set_pending(std::size_t value)
    {
        pending = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_pending() const noexcept
    {
        return pending;
    }

    void set_partial(std::size_t value)
    {
        partial = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_partial() const noexcept
    {
        return partial;
    }

    void set_migrated(std::size_t value)
    {
        migrated = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_migrated() const noexcept
    {
        return migrated;
    }

    void set_enabled(std::size_t value)
    {
        enabled = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_enabled() const noexcept
    {
        return enabled;
    }

    void set_enabled_without_rules(std::size_t value)
    {
        enabled_without_rules = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_enabled_without_rules() const noexcept
    {
        return enabled_without_rules;
    }

    void set_diverged(std::size_t value)
    {
        diverged = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_diverged() const noexcept
    {
        return diverged;
    }

    void set_unknown(std::size_t value)
    {
        unknown = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_unknown() const noexcept
    {
        return unknown;
    }

    std::size_t profiles{};
    std::size_t pending{};
    std::size_t partial{};
    std::size_t migrated{};
    std::size_t enabled{};
    std::size_t enabled_without_rules{};
    std::size_t diverged{};
    std::size_t unknown{};
};

enum class RoutingMigrationState
{
    Pending,
    Partial,
    Diverged,
    Migrated,
    Enabled,
    EnabledWithoutRules,
    Unknown,
};

class RoutingMigrationStatusQuery
{
public:
    void set_limit(std::optional<std::uint32_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::optional<std::uint32_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_offset() const noexcept
    {
        return offset;
    }

    std::optional<std::uint32_t> limit{};
    std::optional<std::uint32_t> offset{};
};

enum class RoutingResultSource
{
    DecisionEngine,
    HyperswitchRouting,
};

enum class RoutingType
{
    Static,
    Dynamic,
};

class RoutingVolumeSplitResponse
{
public:
    void set_split(std::uint8_t value)
    {
        split = std::move(value);
    }

    [[nodiscard]] const std::uint8_t& get_split() const noexcept
    {
        return split;
    }

    std::uint8_t split{};
};

class RuleMigrationTotals
{
public:
    void set_profiles(std::size_t value)
    {
        profiles = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_profiles() const noexcept
    {
        return profiles;
    }

    void set_rules_migrated(std::size_t value)
    {
        rules_migrated = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_rules_migrated() const noexcept
    {
        return rules_migrated;
    }

    void set_rules_skipped(std::size_t value)
    {
        rules_skipped = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_rules_skipped() const noexcept
    {
        return rules_skipped;
    }

    void set_rules_failed(std::size_t value)
    {
        rules_failed = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_rules_failed() const noexcept
    {
        return rules_failed;
    }

    void set_rules_not_applicable(std::size_t value)
    {
        rules_not_applicable = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_rules_not_applicable() const noexcept
    {
        return rules_not_applicable;
    }

    void set_profiles_not_attempted(std::size_t value)
    {
        profiles_not_attempted = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_profiles_not_attempted() const noexcept
    {
        return profiles_not_attempted;
    }

    std::size_t profiles{};
    std::size_t rules_migrated{};
    std::size_t rules_skipped{};
    std::size_t rules_failed{};
    std::size_t rules_not_applicable{};
    std::size_t profiles_not_attempted{};
};

enum class StaticRoutingAlgorithm
{
    Single,
    Priority,
    VolumeSplit,
    Advanced,
    ThreeDsDecisionRule,
};

enum class StraightThroughAlgorithm
{
    Single,
    Priority,
    VolumeSplit,
};

enum class StraightThroughAlgorithmInner
{
    Single,
    Priority,
    VolumeSplit,
};

enum class StraightThroughAlgorithmSerde
{
    Direct,
    Nested,
};

enum class SuccessRateSpecificityLevel
{
    Merchant,
    Global,
};

class ThreeDSDecisionRuleValue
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

class ThreeDSDecisionValue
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

class TransactionTypeValue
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

enum class ValueType
{
    Number,
    EnumVariant,
    MetadataVariant,
    StrValue,
    GlobalRef,
    NumberArray,
    EnumVariantArray,
    NumberComparisonArray,
};

class CalSuccessRateConfigEventRequest
{
public:
    void set_min_aggregates_size(std::optional<std::uint32_t> value)
    {
        min_aggregates_size = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_min_aggregates_size() const noexcept
    {
        return min_aggregates_size;
    }

    void set_default_success_rate(std::optional<double> value)
    {
        default_success_rate = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_default_success_rate() const noexcept
    {
        return default_success_rate;
    }

    void set_specificity_level(SuccessRateSpecificityLevel value)
    {
        specificity_level = std::move(value);
    }

    [[nodiscard]] const SuccessRateSpecificityLevel& get_specificity_level() const noexcept
    {
        return specificity_level;
    }

    void set_exploration_percent(std::optional<double> value)
    {
        exploration_percent = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_exploration_percent() const noexcept
    {
        return exploration_percent;
    }

    std::optional<std::uint32_t> min_aggregates_size{};
    std::optional<double> default_success_rate{};
    SuccessRateSpecificityLevel specificity_level{};
    std::optional<double> exploration_percent{};
};

class CalSuccessRateEventResponse
{
public:
    void set_labels_with_score(std::vector<LabelWithScoreEventResponse> value)
    {
        labels_with_score = std::move(value);
    }

    [[nodiscard]] const std::vector<LabelWithScoreEventResponse>&
    get_labels_with_score() const noexcept
    {
        return labels_with_score;
    }

    void set_routing_approach(RoutingApproach value)
    {
        routing_approach = std::move(value);
    }

    [[nodiscard]] const RoutingApproach& get_routing_approach() const noexcept
    {
        return routing_approach;
    }

    std::vector<LabelWithScoreEventResponse> labels_with_score{};
    RoutingApproach routing_approach{};
};

class ContractBasedRoutingConfigBody
{
public:
    void set_constants(std::optional<std::vector<double>> value)
    {
        constants = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<double>>& get_constants() const noexcept
    {
        return constants;
    }

    void set_time_scale(std::optional<ContractBasedTimeScale> value)
    {
        time_scale = std::move(value);
    }

    [[nodiscard]] const std::optional<ContractBasedTimeScale>& get_time_scale() const noexcept
    {
        return time_scale;
    }

    std::optional<std::vector<double>> constants{};
    std::optional<ContractBasedTimeScale> time_scale{};
};

class ContractRoutingAlgorithm
{
public:
    void set_algorithm_id_with_timestamp(DynamicAlgorithmWithTimestamp value)
    {
        algorithm_id_with_timestamp = std::move(value);
    }

    [[nodiscard]] const DynamicAlgorithmWithTimestamp&
    get_algorithm_id_with_timestamp() const noexcept
    {
        return algorithm_id_with_timestamp;
    }

    void set_enabled_feature(DynamicRoutingFeatures value)
    {
        enabled_feature = std::move(value);
    }

    [[nodiscard]] const DynamicRoutingFeatures& get_enabled_feature() const noexcept
    {
        return enabled_feature;
    }

    DynamicAlgorithmWithTimestamp algorithm_id_with_timestamp{};
    DynamicRoutingFeatures enabled_feature{};
};

class CreateDynamicRoutingQuery
{
public:
    void set_enable(DynamicRoutingFeatures value)
    {
        enable = std::move(value);
    }

    [[nodiscard]] const DynamicRoutingFeatures& get_enable() const noexcept
    {
        return enable;
    }

    DynamicRoutingFeatures enable{};
};

class CreateDynamicRoutingWrapper
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_feature_to_enable(DynamicRoutingFeatures value)
    {
        feature_to_enable = std::move(value);
    }

    [[nodiscard]] const DynamicRoutingFeatures& get_feature_to_enable() const noexcept
    {
        return feature_to_enable;
    }

    void set_payload(std::optional<DynamicRoutingPayload> value)
    {
        payload = std::move(value);
    }

    [[nodiscard]] const std::optional<DynamicRoutingPayload>& get_payload() const noexcept
    {
        return payload;
    }

    ProfileIdValue profile_id{};
    DynamicRoutingFeatures feature_to_enable{};
    std::optional<DynamicRoutingPayload> payload{};
};

class DynamicRoutingUpdateConfigQuery
{
public:
    void set_algorithm_id(RoutingIdValue value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    RoutingIdValue algorithm_id{};
    ProfileIdValue profile_id{};
};

class EliminationRoutingAlgorithm
{
public:
    void set_algorithm_id_with_timestamp(DynamicAlgorithmWithTimestamp value)
    {
        algorithm_id_with_timestamp = std::move(value);
    }

    [[nodiscard]] const DynamicAlgorithmWithTimestamp&
    get_algorithm_id_with_timestamp() const noexcept
    {
        return algorithm_id_with_timestamp;
    }

    void set_enabled_feature(DynamicRoutingFeatures value)
    {
        enabled_feature = std::move(value);
    }

    [[nodiscard]] const DynamicRoutingFeatures& get_enabled_feature() const noexcept
    {
        return enabled_feature;
    }

    DynamicAlgorithmWithTimestamp algorithm_id_with_timestamp{};
    DynamicRoutingFeatures enabled_feature{};
};

class EliminationRoutingConfig
{
public:
    void set_params(std::optional<std::vector<DynamicRoutingConfigParams>> value)
    {
        params = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DynamicRoutingConfigParams>>&
    get_params() const noexcept
    {
        return params;
    }

    void set_elimination_analyser_config(std::optional<EliminationAnalyserConfig> value)
    {
        elimination_analyser_config = std::move(value);
    }

    [[nodiscard]] const std::optional<EliminationAnalyserConfig>&
    get_elimination_analyser_config() const noexcept
    {
        return elimination_analyser_config;
    }

    void set_decision_engine_configs(std::optional<DecisionEngineEliminationDataValue> value)
    {
        decision_engine_configs = std::move(value);
    }

    [[nodiscard]] const std::optional<DecisionEngineEliminationDataValue>&
    get_decision_engine_configs() const noexcept
    {
        return decision_engine_configs;
    }

    std::optional<std::vector<DynamicRoutingConfigParams>> params{};
    std::optional<EliminationAnalyserConfig> elimination_analyser_config{};
    std::optional<DecisionEngineEliminationDataValue> decision_engine_configs{};
};

class EliminationRoutingEventRequest
{
public:
    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    void set_params(std::string value)
    {
        params = std::move(value);
    }

    [[nodiscard]] const std::string& get_params() const noexcept
    {
        return params;
    }

    void set_labels(std::vector<std::string> value)
    {
        labels = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_labels() const noexcept
    {
        return labels;
    }

    void set_config(std::optional<EliminationRoutingEventBucketConfig> value)
    {
        config = std::move(value);
    }

    [[nodiscard]] const std::optional<EliminationRoutingEventBucketConfig>&
    get_config() const noexcept
    {
        return config;
    }

    std::string params{};
    std::vector<std::string> labels{};
    std::optional<EliminationRoutingEventBucketConfig> config{};
    std::string id{};
};

class LabelInformation
{
public:
    void set_label(std::string value)
    {
        label = std::move(value);
    }

    [[nodiscard]] const std::string& get_label() const noexcept
    {
        return label;
    }

    void set_target_count(std::uint64_t value)
    {
        target_count = std::move(value);
    }

    [[nodiscard]] const std::uint64_t& get_target_count() const noexcept
    {
        return target_count;
    }

    void set_target_time(std::uint64_t value)
    {
        target_time = std::move(value);
    }

    [[nodiscard]] const std::uint64_t& get_target_time() const noexcept
    {
        return target_time;
    }

    void set_mca_id(MerchantConnectorAccountIdValue value)
    {
        mca_id = std::move(value);
    }

    [[nodiscard]] const MerchantConnectorAccountIdValue& get_mca_id() const noexcept
    {
        return mca_id;
    }

    std::string label{};
    std::uint64_t target_count{};
    std::uint64_t target_time{};
    MerchantConnectorAccountIdValue mca_id{};
};

class MerchantRoutingAlgorithm
{
public:
    void set_id(RoutingIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_description(std::string value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::string& get_description() const noexcept
    {
        return description;
    }

    void set_algorithm(RoutingAlgorithmWrapper value)
    {
        algorithm = std::move(value);
    }

    [[nodiscard]] const RoutingAlgorithmWrapper& get_algorithm() const noexcept
    {
        return algorithm;
    }

    void set_created_at(std::int64_t value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_modified_at(std::int64_t value)
    {
        modified_at = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_modified_at() const noexcept
    {
        return modified_at;
    }

    void set_algorithm_for(TransactionTypeValue value)
    {
        algorithm_for = std::move(value);
    }

    [[nodiscard]] const TransactionTypeValue& get_algorithm_for() const noexcept
    {
        return algorithm_for;
    }

    ProfileIdValue profile_id{};
    std::string name{};
    std::string description{};
    RoutingAlgorithmWrapper algorithm{};
    std::int64_t modified_at{};
    TransactionTypeValue algorithm_for{};
    RoutingIdValue id{};
    std::int64_t created_at{};
};

class NumberComparison
{
public:
    void set_comparison_type(ComparisonType value)
    {
        comparison_type = std::move(value);
    }

    [[nodiscard]] const ComparisonType& get_comparison_type() const noexcept
    {
        return comparison_type;
    }

    void set_number(std::uint64_t value)
    {
        number = std::move(value);
    }

    [[nodiscard]] const std::uint64_t& get_number() const noexcept
    {
        return number;
    }

    ComparisonType comparison_type{};
    std::uint64_t number{};
};

class ProgramThreeDsDecisionRule
{
public:
    void set_default_selection(ThreeDSDecisionRuleValue value)
    {
        default_selection = std::move(value);
    }

    [[nodiscard]] const ThreeDSDecisionRuleValue& get_default_selection() const noexcept
    {
        return default_selection;
    }

    void set_rules(std::vector<std::string> value)
    {
        rules = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_rules() const noexcept
    {
        return rules;
    }

    void set_metadata(std::unordered_map<std::string, serde::Value> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, serde::Value>& get_metadata() const noexcept
    {
        return metadata;
    }

    ThreeDSDecisionRuleValue default_selection{};
    std::vector<std::string> rules{};
    std::unordered_map<std::string, serde::Value> metadata{};
};

class RoutingActivatePayload
{
public:
    void set_transaction_type(std::optional<TransactionTypeValue> value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<TransactionTypeValue>& get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    std::optional<TransactionTypeValue> transaction_type{};
};

class RoutingAlgorithmId
{
public:
    void set_routing_algorithm_id(RoutingIdValue value)
    {
        routing_algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_routing_algorithm_id() const noexcept
    {
        return routing_algorithm_id;
    }

    RoutingIdValue routing_algorithm_id{};
};

class RoutingAlgorithmRef
{
public:
    void set_algorithm_id(std::optional<RoutingIdValue> value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const std::optional<RoutingIdValue>& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_timestamp(std::int64_t value)
    {
        timestamp = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_timestamp() const noexcept
    {
        return timestamp;
    }

    void set_config_algo_id(std::optional<std::string> value)
    {
        config_algo_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_config_algo_id() const noexcept
    {
        return config_algo_id;
    }

    void set_surcharge_config_algo_id(std::optional<std::string> value)
    {
        surcharge_config_algo_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_surcharge_config_algo_id() const noexcept
    {
        return surcharge_config_algo_id;
    }

    std::optional<RoutingIdValue> algorithm_id{};
    std::int64_t timestamp{};
    std::optional<std::string> config_algo_id{};
    std::optional<std::string> surcharge_config_algo_id{};
};

class RoutingConfigRequest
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

    void set_description(std::string value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::string& get_description() const noexcept
    {
        return description;
    }

    void set_algorithm(StaticRoutingAlgorithm value)
    {
        algorithm = std::move(value);
    }

    [[nodiscard]] const StaticRoutingAlgorithm& get_algorithm() const noexcept
    {
        return algorithm;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    std::string name{};
    std::string description{};
    StaticRoutingAlgorithm algorithm{};
    ProfileIdValue profile_id{};
};

class RoutingDictionaryRecord
{
public:
    void set_id(RoutingIdValue value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_id() const noexcept
    {
        return id;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_kind(RoutingAlgorithmKind value)
    {
        kind = std::move(value);
    }

    [[nodiscard]] const RoutingAlgorithmKind& get_kind() const noexcept
    {
        return kind;
    }

    void set_description(std::string value)
    {
        description = std::move(value);
    }

    [[nodiscard]] const std::string& get_description() const noexcept
    {
        return description;
    }

    void set_created_at(std::int64_t value)
    {
        created_at = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_created_at() const noexcept
    {
        return created_at;
    }

    void set_modified_at(std::int64_t value)
    {
        modified_at = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_modified_at() const noexcept
    {
        return modified_at;
    }

    void set_algorithm_for(std::optional<TransactionTypeValue> value)
    {
        algorithm_for = std::move(value);
    }

    [[nodiscard]] const std::optional<TransactionTypeValue>& get_algorithm_for() const noexcept
    {
        return algorithm_for;
    }

    void set_decision_engine_routing_id(std::optional<std::string> value)
    {
        decision_engine_routing_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_decision_engine_routing_id() const noexcept
    {
        return decision_engine_routing_id;
    }

    ProfileIdValue profile_id{};
    std::string name{};
    RoutingAlgorithmKind kind{};
    std::string description{};
    std::int64_t modified_at{};
    std::optional<TransactionTypeValue> algorithm_for{};
    std::optional<std::string> decision_engine_routing_id{};
    RoutingIdValue id{};
    std::int64_t created_at{};
};

class RoutingEntryRequest
{
public:
    void set_target(std::optional<DecisionEngineRoutingTarget> value)
    {
        target = std::move(value);
    }

    [[nodiscard]] const std::optional<DecisionEngineRoutingTarget>& get_target() const noexcept
    {
        return target;
    }

    std::optional<DecisionEngineRoutingTarget> target{};
};

class RoutingMigrationProfileStatus
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_rules_hyperswitch(std::int64_t value)
    {
        rules_hyperswitch = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_rules_hyperswitch() const noexcept
    {
        return rules_hyperswitch;
    }

    void set_rules_out_of_scope(std::int64_t value)
    {
        rules_out_of_scope = std::move(value);
    }

    [[nodiscard]] const std::int64_t& get_rules_out_of_scope() const noexcept
    {
        return rules_out_of_scope;
    }

    void set_rules_decision_engine(std::optional<std::int64_t> value)
    {
        rules_decision_engine = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_rules_decision_engine() const noexcept
    {
        return rules_decision_engine;
    }

    void set_rules_missing_in_decision_engine(std::vector<std::string> value)
    {
        rules_missing_in_decision_engine = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>&
    get_rules_missing_in_decision_engine() const noexcept
    {
        return rules_missing_in_decision_engine;
    }

    void set_rules_only_in_decision_engine(std::vector<std::string> value)
    {
        rules_only_in_decision_engine = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_rules_only_in_decision_engine() const noexcept
    {
        return rules_only_in_decision_engine;
    }

    void set_routing_source(std::optional<RoutingResultSource> value)
    {
        routing_source = std::move(value);
    }

    [[nodiscard]] const std::optional<RoutingResultSource>& get_routing_source() const noexcept
    {
        return routing_source;
    }

    void set_state(RoutingMigrationState value)
    {
        state = std::move(value);
    }

    [[nodiscard]] const RoutingMigrationState& get_state() const noexcept
    {
        return state;
    }

    ProfileIdValue profile_id{};
    MerchantIdValue merchant_id{};
    std::int64_t rules_hyperswitch{};
    std::int64_t rules_out_of_scope{};
    std::optional<std::int64_t> rules_decision_engine{};
    std::vector<std::string> rules_missing_in_decision_engine{};
    std::vector<std::string> rules_only_in_decision_engine{};
    std::optional<RoutingResultSource> routing_source{};
    RoutingMigrationState state{};
};

class RoutingRetrieveLinkQuery
{
public:
    void set_profile_id(std::optional<ProfileIdValue> value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::optional<ProfileIdValue>& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_transaction_type(std::optional<TransactionTypeValue> value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<TransactionTypeValue>& get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    std::optional<ProfileIdValue> profile_id{};
    std::optional<TransactionTypeValue> transaction_type{};
};

class RoutingRetrieveQuery
{
public:
    void set_limit(std::optional<std::uint16_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint16_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::optional<std::uint8_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint8_t>& get_offset() const noexcept
    {
        return offset;
    }

    void set_transaction_type(std::optional<TransactionTypeValue> value)
    {
        transaction_type = std::move(value);
    }

    [[nodiscard]] const std::optional<TransactionTypeValue>& get_transaction_type() const noexcept
    {
        return transaction_type;
    }

    std::optional<TransactionTypeValue> transaction_type{};
    std::optional<std::uint16_t> limit{};
    std::optional<std::uint8_t> offset{};
};

class RoutingVolumeSplit
{
public:
    void set_routing_type(RoutingType value)
    {
        routing_type = std::move(value);
    }

    [[nodiscard]] const RoutingType& get_routing_type() const noexcept
    {
        return routing_type;
    }

    void set_split(std::uint8_t value)
    {
        split = std::move(value);
    }

    [[nodiscard]] const std::uint8_t& get_split() const noexcept
    {
        return split;
    }

    RoutingType routing_type{};
    std::uint8_t split{};
};

class RuleMigrationError
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_algorithm_id(RoutingIdValue value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_error(std::string value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::string& get_error() const noexcept
    {
        return error;
    }

    ProfileIdValue profile_id{};
    RoutingIdValue algorithm_id{};
    std::string error{};
};

class RuleMigrationNotApplicable
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_algorithm_id(RoutingIdValue value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_kind(RoutingAlgorithmKind value)
    {
        kind = std::move(value);
    }

    [[nodiscard]] const RoutingAlgorithmKind& get_kind() const noexcept
    {
        return kind;
    }

    void set_reason(std::string value)
    {
        reason = std::move(value);
    }

    [[nodiscard]] const std::string& get_reason() const noexcept
    {
        return reason;
    }

    ProfileIdValue profile_id{};
    RoutingIdValue algorithm_id{};
    RoutingAlgorithmKind kind{};
    std::string reason{};
};

class RuleMigrationQuery
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_limit(std::optional<std::uint32_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::optional<std::uint32_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_offset() const noexcept
    {
        return offset;
    }

    ProfileIdValue profile_id{};
    MerchantIdValue merchant_id{};
    std::optional<std::uint32_t> limit{};
    std::optional<std::uint32_t> offset{};
};

class RuleMigrationRequest
{
public:
    void set_profile_ids(std::vector<ProfileIdValue> value)
    {
        profile_ids = std::move(value);
    }

    [[nodiscard]] const std::vector<ProfileIdValue>& get_profile_ids() const noexcept
    {
        return profile_ids;
    }

    void set_limit(std::optional<std::uint32_t> value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::optional<std::uint32_t> value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_offset() const noexcept
    {
        return offset;
    }

    std::vector<ProfileIdValue> profile_ids{};
    std::optional<std::uint32_t> limit{};
    std::optional<std::uint32_t> offset{};
};

class RuleMigrationResponse
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_euclid_algorithm_id(RoutingIdValue value)
    {
        euclid_algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_euclid_algorithm_id() const noexcept
    {
        return euclid_algorithm_id;
    }

    void set_decision_engine_algorithm_id(std::string value)
    {
        decision_engine_algorithm_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_decision_engine_algorithm_id() const noexcept
    {
        return decision_engine_algorithm_id;
    }

    void set_is_active_rule(bool value)
    {
        is_active_rule = std::move(value);
    }

    [[nodiscard]] const bool& get_is_active_rule() const noexcept
    {
        return is_active_rule;
    }

    ProfileIdValue profile_id{};
    RoutingIdValue euclid_algorithm_id{};
    std::string decision_engine_algorithm_id{};
    bool is_active_rule{};
};

class RuleMigrationSkipped
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_algorithm_id(RoutingIdValue value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_decision_engine_algorithm_id(std::string value)
    {
        decision_engine_algorithm_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_decision_engine_algorithm_id() const noexcept
    {
        return decision_engine_algorithm_id;
    }

    void set_linked_active_rule(bool value)
    {
        linked_active_rule = std::move(value);
    }

    [[nodiscard]] const bool& get_linked_active_rule() const noexcept
    {
        return linked_active_rule;
    }

    ProfileIdValue profile_id{};
    RoutingIdValue algorithm_id{};
    std::string decision_engine_algorithm_id{};
    bool linked_active_rule{};
};

class RuleThreeDsDecisionRule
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

    void set_connector_selection(ThreeDSDecisionValue value)
    {
        connector_selection = std::move(value);
    }

    [[nodiscard]] const ThreeDSDecisionValue& get_connector_selection() const noexcept
    {
        return connector_selection;
    }

    void set_statements(std::vector<std::string> value)
    {
        statements = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_statements() const noexcept
    {
        return statements;
    }

    std::string name{};
    ThreeDSDecisionValue connector_selection{};
    std::vector<std::string> statements{};
};

class SuccessBasedAlgorithm
{
public:
    void set_algorithm_id_with_timestamp(DynamicAlgorithmWithTimestamp value)
    {
        algorithm_id_with_timestamp = std::move(value);
    }

    [[nodiscard]] const DynamicAlgorithmWithTimestamp&
    get_algorithm_id_with_timestamp() const noexcept
    {
        return algorithm_id_with_timestamp;
    }

    void set_enabled_feature(DynamicRoutingFeatures value)
    {
        enabled_feature = std::move(value);
    }

    [[nodiscard]] const DynamicRoutingFeatures& get_enabled_feature() const noexcept
    {
        return enabled_feature;
    }

    DynamicAlgorithmWithTimestamp algorithm_id_with_timestamp{};
    DynamicRoutingFeatures enabled_feature{};
};

class SuccessBasedRoutingConfigBody
{
public:
    void set_min_aggregates_size(std::optional<std::uint32_t> value)
    {
        min_aggregates_size = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_min_aggregates_size() const noexcept
    {
        return min_aggregates_size;
    }

    void set_default_success_rate(std::optional<double> value)
    {
        default_success_rate = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_default_success_rate() const noexcept
    {
        return default_success_rate;
    }

    void set_max_aggregates_size(std::optional<std::uint32_t> value)
    {
        max_aggregates_size = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_max_aggregates_size() const noexcept
    {
        return max_aggregates_size;
    }

    void set_current_block_threshold(std::optional<CurrentBlockThreshold> value)
    {
        current_block_threshold = std::move(value);
    }

    [[nodiscard]] const std::optional<CurrentBlockThreshold>&
    get_current_block_threshold() const noexcept
    {
        return current_block_threshold;
    }

    void set_specificity_level(SuccessRateSpecificityLevel value)
    {
        specificity_level = std::move(value);
    }

    [[nodiscard]] const SuccessRateSpecificityLevel& get_specificity_level() const noexcept
    {
        return specificity_level;
    }

    void set_exploration_percent(std::optional<double> value)
    {
        exploration_percent = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_exploration_percent() const noexcept
    {
        return exploration_percent;
    }

    void set_shuffle_on_tie_during_exploitation(std::optional<bool> value)
    {
        shuffle_on_tie_during_exploitation = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_shuffle_on_tie_during_exploitation() const noexcept
    {
        return shuffle_on_tie_during_exploitation;
    }

    std::optional<std::uint32_t> min_aggregates_size{};
    std::optional<double> default_success_rate{};
    std::optional<std::uint32_t> max_aggregates_size{};
    std::optional<CurrentBlockThreshold> current_block_threshold{};
    SuccessRateSpecificityLevel specificity_level{};
    std::optional<double> exploration_percent{};
    std::optional<bool> shuffle_on_tie_during_exploitation{};
};

class ToggleDynamicRoutingPath
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    ProfileIdValue profile_id{};
};

class ToggleDynamicRoutingQuery
{
public:
    void set_enable(DynamicRoutingFeatures value)
    {
        enable = std::move(value);
    }

    [[nodiscard]] const DynamicRoutingFeatures& get_enable() const noexcept
    {
        return enable;
    }

    DynamicRoutingFeatures enable{};
};

class ToggleDynamicRoutingWrapper
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_feature_to_enable(DynamicRoutingFeatures value)
    {
        feature_to_enable = std::move(value);
    }

    [[nodiscard]] const DynamicRoutingFeatures& get_feature_to_enable() const noexcept
    {
        return feature_to_enable;
    }

    ProfileIdValue profile_id{};
    DynamicRoutingFeatures feature_to_enable{};
};

class CalSuccessRateEventRequest
{
public:
    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    void set_params(std::string value)
    {
        params = std::move(value);
    }

    [[nodiscard]] const std::string& get_params() const noexcept
    {
        return params;
    }

    void set_labels(std::vector<std::string> value)
    {
        labels = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_labels() const noexcept
    {
        return labels;
    }

    void set_config(std::optional<CalSuccessRateConfigEventRequest> value)
    {
        config = std::move(value);
    }

    [[nodiscard]] const std::optional<CalSuccessRateConfigEventRequest>& get_config() const noexcept
    {
        return config;
    }

    std::string params{};
    std::vector<std::string> labels{};
    std::optional<CalSuccessRateConfigEventRequest> config{};
    std::string id{};
};

class ContractBasedRoutingConfig
{
public:
    void set_config(std::optional<ContractBasedRoutingConfigBody> value)
    {
        config = std::move(value);
    }

    [[nodiscard]] const std::optional<ContractBasedRoutingConfigBody>& get_config() const noexcept
    {
        return config;
    }

    void set_label_info(std::optional<std::vector<LabelInformation>> value)
    {
        label_info = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<LabelInformation>>&
    get_label_info() const noexcept
    {
        return label_info;
    }

    std::optional<ContractBasedRoutingConfigBody> config{};
    std::optional<std::vector<LabelInformation>> label_info{};
};

enum class DynamicRoutingAlgorithm
{
    EliminationBasedAlgorithm,
    SuccessBasedAlgorithm,
    ContractBasedAlgorithm,
};

class DynamicRoutingAlgorithmRef
{
public:
    void set_success_based_algorithm(std::optional<SuccessBasedAlgorithm> value)
    {
        success_based_algorithm = std::move(value);
    }

    [[nodiscard]] const std::optional<SuccessBasedAlgorithm>&
    get_success_based_algorithm() const noexcept
    {
        return success_based_algorithm;
    }

    void set_dynamic_routing_volume_split(std::optional<std::uint8_t> value)
    {
        dynamic_routing_volume_split = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint8_t>&
    get_dynamic_routing_volume_split() const noexcept
    {
        return dynamic_routing_volume_split;
    }

    void set_elimination_routing_algorithm(std::optional<EliminationRoutingAlgorithm> value)
    {
        elimination_routing_algorithm = std::move(value);
    }

    [[nodiscard]] const std::optional<EliminationRoutingAlgorithm>&
    get_elimination_routing_algorithm() const noexcept
    {
        return elimination_routing_algorithm;
    }

    void set_contract_based_routing(std::optional<ContractRoutingAlgorithm> value)
    {
        contract_based_routing = std::move(value);
    }

    [[nodiscard]] const std::optional<ContractRoutingAlgorithm>&
    get_contract_based_routing() const noexcept
    {
        return contract_based_routing;
    }

    void set_is_merchant_created_in_decision_engine(bool value)
    {
        is_merchant_created_in_decision_engine = std::move(value);
    }

    [[nodiscard]] const bool& get_is_merchant_created_in_decision_engine() const noexcept
    {
        return is_merchant_created_in_decision_engine;
    }

    std::optional<SuccessBasedAlgorithm> success_based_algorithm{};
    std::optional<std::uint8_t> dynamic_routing_volume_split{};
    std::optional<EliminationRoutingAlgorithm> elimination_routing_algorithm{};
    std::optional<ContractRoutingAlgorithm> contract_based_routing{};
    bool is_merchant_created_in_decision_engine{};
};

class EliminationRoutingPayloadWrapper
{
public:
    void set_updated_config(EliminationRoutingConfig value)
    {
        updated_config = std::move(value);
    }

    [[nodiscard]] const EliminationRoutingConfig& get_updated_config() const noexcept
    {
        return updated_config;
    }

    void set_algorithm_id(RoutingIdValue value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    EliminationRoutingConfig updated_config{};
    RoutingIdValue algorithm_id{};
    ProfileIdValue profile_id{};
};

class ProfileDefaultRoutingConfig
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_connectors(std::vector<RoutableConnectorChoice> value)
    {
        connectors = std::move(value);
    }

    [[nodiscard]] const std::vector<RoutableConnectorChoice>& get_connectors() const noexcept
    {
        return connectors;
    }

    ProfileIdValue profile_id{};
    std::vector<RoutableConnectorChoice> connectors{};
};

class RoutingDictionary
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

    void set_active_id(std::optional<std::string> value)
    {
        active_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_active_id() const noexcept
    {
        return active_id;
    }

    void set_records(std::vector<RoutingDictionaryRecord> value)
    {
        records = std::move(value);
    }

    [[nodiscard]] const std::vector<RoutingDictionaryRecord>& get_records() const noexcept
    {
        return records;
    }

    MerchantIdValue merchant_id{};
    std::optional<std::string> active_id{};
    std::vector<RoutingDictionaryRecord> records{};
};

class RoutingEvaluateRequest
{
public:
    void set_created_by(std::string value)
    {
        created_by = std::move(value);
    }

    [[nodiscard]] const std::string& get_created_by() const noexcept
    {
        return created_by;
    }

    void set_payment_id(std::optional<std::string> value)
    {
        payment_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_id() const noexcept
    {
        return payment_id;
    }

    void set_parameters(std::unordered_map<std::string, std::optional<ValueType>> value)
    {
        parameters = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::optional<ValueType>>&
    get_parameters() const noexcept
    {
        return parameters;
    }

    void set_fallback_output(std::vector<DeRoutableConnectorChoice> value)
    {
        fallback_output = std::move(value);
    }

    [[nodiscard]] const std::vector<DeRoutableConnectorChoice>& get_fallback_output() const noexcept
    {
        return fallback_output;
    }

    void set_algorithm_for(std::optional<TransactionTypeValue> value)
    {
        algorithm_for = std::move(value);
    }

    [[nodiscard]] const std::optional<TransactionTypeValue>& get_algorithm_for() const noexcept
    {
        return algorithm_for;
    }

    std::string created_by{};
    std::optional<std::string> payment_id{};
    std::unordered_map<std::string, std::optional<ValueType>> parameters{};
    std::vector<DeRoutableConnectorChoice> fallback_output{};
    std::optional<TransactionTypeValue> algorithm_for{};
};

class RoutingEvaluateResponse
{
public:
    void set_status(std::string value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::string& get_status() const noexcept
    {
        return status;
    }

    void set_output(serde::Value value)
    {
        output = std::move(value);
    }

    [[nodiscard]] const serde::Value& get_output() const noexcept
    {
        return output;
    }

    void set_evaluated_output(std::vector<RoutableConnectorChoice> value)
    {
        evaluated_output = std::move(value);
    }

    [[nodiscard]] const std::vector<RoutableConnectorChoice>& get_evaluated_output() const noexcept
    {
        return evaluated_output;
    }

    void set_eligible_connectors(std::vector<RoutableConnectorChoice> value)
    {
        eligible_connectors = std::move(value);
    }

    [[nodiscard]] const std::vector<RoutableConnectorChoice>&
    get_eligible_connectors() const noexcept
    {
        return eligible_connectors;
    }

    std::string status{};
    serde::Value output{};
    std::vector<RoutableConnectorChoice> evaluated_output{};
    std::vector<RoutableConnectorChoice> eligible_connectors{};
};

class RoutingLinkWrapper
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_algorithm_id(RoutingAlgorithmId value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingAlgorithmId& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    ProfileIdValue profile_id{};
    RoutingAlgorithmId algorithm_id{};
};

class RoutingMigrationStatusResponse
{
public:
    void set_profiles(std::vector<RoutingMigrationProfileStatus> value)
    {
        profiles = std::move(value);
    }

    [[nodiscard]] const std::vector<RoutingMigrationProfileStatus>& get_profiles() const noexcept
    {
        return profiles;
    }

    void set_limit(std::uint32_t value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_limit() const noexcept
    {
        return limit;
    }

    void set_offset(std::uint32_t value)
    {
        offset = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_offset() const noexcept
    {
        return offset;
    }

    void set_has_more(bool value)
    {
        has_more = std::move(value);
    }

    [[nodiscard]] const bool& get_has_more() const noexcept
    {
        return has_more;
    }

    void set_page_totals(RoutingMigrationPageTotals value)
    {
        page_totals = std::move(value);
    }

    [[nodiscard]] const RoutingMigrationPageTotals& get_page_totals() const noexcept
    {
        return page_totals;
    }

    std::vector<RoutingMigrationProfileStatus> profiles{};
    bool has_more{};
    RoutingMigrationPageTotals page_totals{};
    std::uint32_t limit{};
    std::uint32_t offset{};
};

class RoutingPayloadWrapper
{
public:
    void set_updated_config(std::vector<RoutableConnectorChoice> value)
    {
        updated_config = std::move(value);
    }

    [[nodiscard]] const std::vector<RoutableConnectorChoice>& get_updated_config() const noexcept
    {
        return updated_config;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    std::vector<RoutableConnectorChoice> updated_config{};
    ProfileIdValue profile_id{};
};

class RoutingRetrieveLinkQueryWrapper
{
public:
    void set_routing_query(RoutingRetrieveQuery value)
    {
        routing_query = std::move(value);
    }

    [[nodiscard]] const RoutingRetrieveQuery& get_routing_query() const noexcept
    {
        return routing_query;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    RoutingRetrieveQuery routing_query{};
    ProfileIdValue profile_id{};
};

class RoutingRetrieveResponse
{
public:
    void set_algorithm(std::optional<MerchantRoutingAlgorithm> value)
    {
        algorithm = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantRoutingAlgorithm>& get_algorithm() const noexcept
    {
        return algorithm;
    }

    std::optional<MerchantRoutingAlgorithm> algorithm{};
};

class RoutingVolumeSplitWrapper
{
public:
    void set_routing_info(RoutingVolumeSplit value)
    {
        routing_info = std::move(value);
    }

    [[nodiscard]] const RoutingVolumeSplit& get_routing_info() const noexcept
    {
        return routing_info;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    RoutingVolumeSplit routing_info{};
    ProfileIdValue profile_id{};
};

class RuleMigrationProfileResult
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_merchant_id(std::optional<MerchantIdValue> value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantIdValue>& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_success(std::vector<RuleMigrationResponse> value)
    {
        success = std::move(value);
    }

    [[nodiscard]] const std::vector<RuleMigrationResponse>& get_success() const noexcept
    {
        return success;
    }

    void set_skipped(std::vector<RuleMigrationSkipped> value)
    {
        skipped = std::move(value);
    }

    [[nodiscard]] const std::vector<RuleMigrationSkipped>& get_skipped() const noexcept
    {
        return skipped;
    }

    void set_errors(std::vector<RuleMigrationError> value)
    {
        errors = std::move(value);
    }

    [[nodiscard]] const std::vector<RuleMigrationError>& get_errors() const noexcept
    {
        return errors;
    }

    void set_not_applicable(std::vector<RuleMigrationNotApplicable> value)
    {
        not_applicable = std::move(value);
    }

    [[nodiscard]] const std::vector<RuleMigrationNotApplicable>& get_not_applicable() const noexcept
    {
        return not_applicable;
    }

    void set_not_attempted(std::optional<std::string> value)
    {
        not_attempted = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_not_attempted() const noexcept
    {
        return not_attempted;
    }

    ProfileIdValue profile_id{};
    std::optional<MerchantIdValue> merchant_id{};
    std::vector<RuleMigrationResponse> success{};
    std::vector<RuleMigrationSkipped> skipped{};
    std::vector<RuleMigrationError> errors{};
    std::vector<RuleMigrationNotApplicable> not_applicable{};
    std::optional<std::string> not_attempted{};
};

class SuccessBasedRoutingConfig
{
public:
    void set_params(std::optional<std::vector<DynamicRoutingConfigParams>> value)
    {
        params = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DynamicRoutingConfigParams>>&
    get_params() const noexcept
    {
        return params;
    }

    void set_config(std::optional<SuccessBasedRoutingConfigBody> value)
    {
        config = std::move(value);
    }

    [[nodiscard]] const std::optional<SuccessBasedRoutingConfigBody>& get_config() const noexcept
    {
        return config;
    }

    void set_decision_engine_configs(std::optional<DecisionEngineSuccessRateDataValue> value)
    {
        decision_engine_configs = std::move(value);
    }

    [[nodiscard]] const std::optional<DecisionEngineSuccessRateDataValue>&
    get_decision_engine_configs() const noexcept
    {
        return decision_engine_configs;
    }

    std::optional<std::vector<DynamicRoutingConfigParams>> params{};
    std::optional<SuccessBasedRoutingConfigBody> config{};
    std::optional<DecisionEngineSuccessRateDataValue> decision_engine_configs{};
};

class CalContractScoreEventRequest
{
public:
    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    void set_params(std::string value)
    {
        params = std::move(value);
    }

    [[nodiscard]] const std::string& get_params() const noexcept
    {
        return params;
    }

    void set_labels(std::vector<std::string> value)
    {
        labels = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_labels() const noexcept
    {
        return labels;
    }

    void set_config(std::optional<ContractBasedRoutingConfig> value)
    {
        config = std::move(value);
    }

    [[nodiscard]] const std::optional<ContractBasedRoutingConfig>& get_config() const noexcept
    {
        return config;
    }

    std::string params{};
    std::vector<std::string> labels{};
    std::optional<ContractBasedRoutingConfig> config{};
    std::string id{};
};

class ContractBasedRoutingPayloadWrapper
{
public:
    void set_updated_config(ContractBasedRoutingConfig value)
    {
        updated_config = std::move(value);
    }

    [[nodiscard]] const ContractBasedRoutingConfig& get_updated_config() const noexcept
    {
        return updated_config;
    }

    void set_algorithm_id(RoutingIdValue value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    ContractBasedRoutingConfig updated_config{};
    RoutingIdValue algorithm_id{};
    ProfileIdValue profile_id{};
};

class ContractBasedRoutingSetupPayloadWrapper
{
public:
    void set_config(std::optional<ContractBasedRoutingConfig> value)
    {
        config = std::move(value);
    }

    [[nodiscard]] const std::optional<ContractBasedRoutingConfig>& get_config() const noexcept
    {
        return config;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_features_to_enable(DynamicRoutingFeatures value)
    {
        features_to_enable = std::move(value);
    }

    [[nodiscard]] const DynamicRoutingFeatures& get_features_to_enable() const noexcept
    {
        return features_to_enable;
    }

    std::optional<ContractBasedRoutingConfig> config{};
    ProfileIdValue profile_id{};
    DynamicRoutingFeatures features_to_enable{};
};

class RuleMigrationResult
{
public:
    void set_profiles(std::vector<RuleMigrationProfileResult> value)
    {
        profiles = std::move(value);
    }

    [[nodiscard]] const std::vector<RuleMigrationProfileResult>& get_profiles() const noexcept
    {
        return profiles;
    }

    void set_totals(RuleMigrationTotals value)
    {
        totals = std::move(value);
    }

    [[nodiscard]] const RuleMigrationTotals& get_totals() const noexcept
    {
        return totals;
    }

    std::vector<RuleMigrationProfileResult> profiles{};
    RuleMigrationTotals totals{};
};

class SuccessBasedRoutingPayloadWrapper
{
public:
    void set_updated_config(SuccessBasedRoutingConfig value)
    {
        updated_config = std::move(value);
    }

    [[nodiscard]] const SuccessBasedRoutingConfig& get_updated_config() const noexcept
    {
        return updated_config;
    }

    void set_algorithm_id(RoutingIdValue value)
    {
        algorithm_id = std::move(value);
    }

    [[nodiscard]] const RoutingIdValue& get_algorithm_id() const noexcept
    {
        return algorithm_id;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    SuccessBasedRoutingConfig updated_config{};
    RoutingIdValue algorithm_id{};
    ProfileIdValue profile_id{};
};

// ─── unified model ───

class Routing : public core::behavior::Query<Routing>
{
public:
    std::optional<std::uint64_t> duration_in_mins{};
    std::optional<std::uint64_t> max_total_count{};
    std::string value{};
    std::optional<uuids::uuid> algorithm_id{};
    std::int64_t timestamp{};
    std::uint8_t split{};
    std::optional<std::uint64_t> bucket_size{};
    std::optional<std::uint64_t> bucket_leak_interval_in_secs{};
    double score{};
    std::string label{};
    bool is_cutover{};
    std::optional<std::string> redirect_url{};
    std::vector<serde::Value> profiles{};
    std::size_t pending{};
    std::size_t partial{};
    std::size_t migrated{};
    std::size_t enabled{};
    std::size_t enabled_without_rules{};
    std::size_t diverged{};
    std::size_t unknown{};
    std::size_t rules_migrated{};
    std::size_t rules_skipped{};
    std::size_t rules_failed{};
    std::size_t rules_not_applicable{};
    std::size_t profiles_not_attempted{};
    std::optional<std::uint32_t> min_aggregates_size{};
    std::optional<double> default_success_rate{};
    SuccessRateSpecificityLevel specificity_level{};
    std::optional<double> exploration_percent{};
    std::vector<LabelWithScoreEventResponse> labels_with_score{};
    RoutingApproach routing_approach{};
    std::optional<std::vector<double>> constants{};
    std::optional<ContractBasedTimeScale> time_scale{};
    DynamicAlgorithmWithTimestamp algorithm_id_with_timestamp{};
    DynamicRoutingFeatures enabled_feature{};
    DynamicRoutingFeatures enable{};
    std::optional<uuids::uuid> profile_id{};
    DynamicRoutingFeatures feature_to_enable{};
    std::optional<DynamicRoutingPayload> payload{};
    std::vector<DynamicRoutingConfigParams> params{};
    std::optional<EliminationAnalyserConfig> elimination_analyser_config{};
    std::optional<DecisionEngineEliminationDataValue> decision_engine_configs{};
    std::vector<std::string> labels{};
    std::optional<EliminationRoutingEventBucketConfig> config{};
    std::uint64_t target_count{};
    std::uint64_t target_time{};
    MerchantConnectorAccountIdValue mca_id{};
    std::string name{};
    std::string description{};
    std::optional<RoutingAlgorithmWrapper> algorithm{};
    std::int64_t modified_at{};
    std::optional<TransactionTypeValue> algorithm_for{};
    ComparisonType comparison_type{};
    std::uint64_t number{};
    ThreeDSDecisionRuleValue default_selection{};
    std::vector<std::string> rules{};
    std::unordered_map<std::string, serde::Value> metadata{};
    std::optional<TransactionTypeValue> transaction_type{};
    RoutingIdValue routing_algorithm_id{};
    std::optional<std::string> config_algo_id{};
    std::optional<std::string> surcharge_config_algo_id{};
    RoutingAlgorithmKind kind{};
    std::optional<std::string> decision_engine_routing_id{};
    std::optional<DecisionEngineRoutingTarget> target{};
    std::optional<uuids::uuid> merchant_id{};
    std::int64_t rules_hyperswitch{};
    std::int64_t rules_out_of_scope{};
    std::optional<std::int64_t> rules_decision_engine{};
    std::vector<std::string> rules_missing_in_decision_engine{};
    std::vector<std::string> rules_only_in_decision_engine{};
    std::optional<RoutingResultSource> routing_source{};
    RoutingMigrationState state{};
    RoutingType routing_type{};
    std::string error{};
    std::string reason{};
    std::vector<ProfileIdValue> profile_ids{};
    RoutingIdValue euclid_algorithm_id{};
    std::string decision_engine_algorithm_id{};
    bool is_active_rule{};
    bool linked_active_rule{};
    ThreeDSDecisionValue connector_selection{};
    std::vector<std::string> statements{};
    std::optional<std::uint32_t> max_aggregates_size{};
    std::optional<CurrentBlockThreshold> current_block_threshold{};
    std::optional<bool> shuffle_on_tie_during_exploitation{};
    std::optional<std::vector<LabelInformation>> label_info{};
    std::optional<SuccessBasedAlgorithm> success_based_algorithm{};
    std::optional<std::uint8_t> dynamic_routing_volume_split{};
    std::optional<EliminationRoutingAlgorithm> elimination_routing_algorithm{};
    std::optional<ContractRoutingAlgorithm> contract_based_routing{};
    bool is_merchant_created_in_decision_engine{};
    std::vector<RoutableConnectorChoice> updated_config{};
    std::vector<RoutableConnectorChoice> connectors{};
    std::optional<std::string> active_id{};
    std::vector<RoutingDictionaryRecord> records{};
    std::string created_by{};
    std::optional<std::string> payment_id{};
    std::unordered_map<std::string, std::optional<ValueType>> parameters{};
    std::vector<DeRoutableConnectorChoice> fallback_output{};
    std::string status{};
    serde::Value output{};
    std::vector<RoutableConnectorChoice> evaluated_output{};
    std::vector<RoutableConnectorChoice> eligible_connectors{};
    bool has_more{};
    RoutingMigrationPageTotals page_totals{};
    RoutingRetrieveQuery routing_query{};
    RoutingVolumeSplit routing_info{};
    std::vector<RuleMigrationResponse> success{};
    std::vector<RuleMigrationSkipped> skipped{};
    std::vector<RuleMigrationError> errors{};
    std::vector<RuleMigrationNotApplicable> not_applicable{};
    std::optional<std::string> not_attempted{};
    DynamicRoutingFeatures features_to_enable{};
    RuleMigrationTotals totals{};
    ThreeDSDecisionRuleValue defaultSelection{};
    ThreeDSDecisionValue connectorSelection{};

    /** @brief Reflection source; every entry names a plain public data member. */
    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Routing>::audit_metadata(),
            core::behavior::Query<Routing>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "duration_in_mins",
                    &Routing::duration_in_mins,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "max_total_count",
                    &Routing::max_total_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &Routing::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"algorithm_id", &Routing::algorithm_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"timestamp", &Routing::timestamp, serde::FieldOptions{}>{},
                serde::FieldMeta<"split", &Routing::split, serde::FieldOptions{}>{},
                serde::FieldMeta<"bucket_size", &Routing::bucket_size, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "bucket_leak_interval_in_secs",
                    &Routing::bucket_leak_interval_in_secs,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"score", &Routing::score, serde::FieldOptions{}>{},
                serde::FieldMeta<"label", &Routing::label, serde::FieldOptions{}>{},
                serde::FieldMeta<"is_cutover", &Routing::is_cutover, serde::FieldOptions{}>{},
                serde::FieldMeta<"redirect_url", &Routing::redirect_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"profiles", &Routing::profiles, serde::FieldOptions{}>{},
                serde::FieldMeta<"pending", &Routing::pending, serde::FieldOptions{}>{},
                serde::FieldMeta<"partial", &Routing::partial, serde::FieldOptions{}>{},
                serde::FieldMeta<"migrated", &Routing::migrated, serde::FieldOptions{}>{},
                serde::FieldMeta<"enabled", &Routing::enabled, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enabled_without_rules",
                    &Routing::enabled_without_rules,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"diverged", &Routing::diverged, serde::FieldOptions{}>{},
                serde::FieldMeta<"unknown", &Routing::unknown, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"rules_migrated", &Routing::rules_migrated, serde::FieldOptions{}>{},
                serde::FieldMeta<"rules_skipped", &Routing::rules_skipped, serde::FieldOptions{}>{},
                serde::FieldMeta<"rules_failed", &Routing::rules_failed, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "rules_not_applicable",
                    &Routing::rules_not_applicable,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "profiles_not_attempted",
                    &Routing::profiles_not_attempted,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "min_aggregates_size",
                    &Routing::min_aggregates_size,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_success_rate",
                    &Routing::default_success_rate,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "specificity_level",
                    &Routing::specificity_level,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "exploration_percent",
                    &Routing::exploration_percent,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "labels_with_score",
                    &Routing::labels_with_score,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_approach",
                    &Routing::routing_approach,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"constants", &Routing::constants, serde::FieldOptions{}>{},
                serde::FieldMeta<"time_scale", &Routing::time_scale, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "algorithm_id_with_timestamp",
                    &Routing::algorithm_id_with_timestamp,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enabled_feature",
                    &Routing::enabled_feature,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"enable", &Routing::enable, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Routing::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "feature_to_enable",
                    &Routing::feature_to_enable,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payload", &Routing::payload, serde::FieldOptions{}>{},
                serde::FieldMeta<"params", &Routing::params, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "elimination_analyser_config",
                    &Routing::elimination_analyser_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "decision_engine_configs",
                    &Routing::decision_engine_configs,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"labels", &Routing::labels, serde::FieldOptions{}>{},
                serde::FieldMeta<"config", &Routing::config, serde::FieldOptions{}>{},
                serde::FieldMeta<"target_count", &Routing::target_count, serde::FieldOptions{}>{},
                serde::FieldMeta<"target_time", &Routing::target_time, serde::FieldOptions{}>{},
                serde::FieldMeta<"mca_id", &Routing::mca_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &Routing::name, serde::FieldOptions{}>{},
                serde::FieldMeta<"description", &Routing::description, serde::FieldOptions{}>{},
                serde::FieldMeta<"algorithm", &Routing::algorithm, serde::FieldOptions{}>{},
                serde::FieldMeta<"modified_at", &Routing::modified_at, serde::FieldOptions{}>{},
                serde::FieldMeta<"algorithm_for", &Routing::algorithm_for, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "comparison_type",
                    &Routing::comparison_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"number", &Routing::number, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_selection",
                    &Routing::default_selection,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"rules", &Routing::rules, serde::FieldOptions{}>{},
                serde::FieldMeta<"metadata", &Routing::metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_type",
                    &Routing::transaction_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_algorithm_id",
                    &Routing::routing_algorithm_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"config_algo_id", &Routing::config_algo_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge_config_algo_id",
                    &Routing::surcharge_config_algo_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"kind", &Routing::kind, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "decision_engine_routing_id",
                    &Routing::decision_engine_routing_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"target", &Routing::target, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &Routing::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "rules_hyperswitch",
                    &Routing::rules_hyperswitch,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "rules_out_of_scope",
                    &Routing::rules_out_of_scope,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "rules_decision_engine",
                    &Routing::rules_decision_engine,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "rules_missing_in_decision_engine",
                    &Routing::rules_missing_in_decision_engine,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "rules_only_in_decision_engine",
                    &Routing::rules_only_in_decision_engine,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"routing_source", &Routing::routing_source, serde::FieldOptions{}>{},
                serde::FieldMeta<"state", &Routing::state, serde::FieldOptions{}>{},
                serde::FieldMeta<"routing_type", &Routing::routing_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"error", &Routing::error, serde::FieldOptions{}>{},
                serde::FieldMeta<"reason", &Routing::reason, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_ids", &Routing::profile_ids, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "euclid_algorithm_id",
                    &Routing::euclid_algorithm_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "decision_engine_algorithm_id",
                    &Routing::decision_engine_algorithm_id,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"is_active_rule", &Routing::is_active_rule, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "linked_active_rule",
                    &Routing::linked_active_rule,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_selection",
                    &Routing::connector_selection,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"statements", &Routing::statements, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "max_aggregates_size",
                    &Routing::max_aggregates_size,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "current_block_threshold",
                    &Routing::current_block_threshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "shuffle_on_tie_during_exploitation",
                    &Routing::shuffle_on_tie_during_exploitation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"label_info", &Routing::label_info, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "success_based_algorithm",
                    &Routing::success_based_algorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "dynamic_routing_volume_split",
                    &Routing::dynamic_routing_volume_split,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "elimination_routing_algorithm",
                    &Routing::elimination_routing_algorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "contract_based_routing",
                    &Routing::contract_based_routing,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_merchant_created_in_decision_engine",
                    &Routing::is_merchant_created_in_decision_engine,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"updated_config", &Routing::updated_config, serde::FieldOptions{}>{},
                serde::FieldMeta<"connectors", &Routing::connectors, serde::FieldOptions{}>{},
                serde::FieldMeta<"active_id", &Routing::active_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"records", &Routing::records, serde::FieldOptions{}>{},
                serde::FieldMeta<"created_by", &Routing::created_by, serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_id", &Routing::payment_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"parameters", &Routing::parameters, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "fallback_output",
                    &Routing::fallback_output,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Routing::status, serde::FieldOptions{}>{},
                serde::FieldMeta<"output", &Routing::output, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "evaluated_output",
                    &Routing::evaluated_output,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "eligible_connectors",
                    &Routing::eligible_connectors,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"has_more", &Routing::has_more, serde::FieldOptions{}>{},
                serde::FieldMeta<"page_totals", &Routing::page_totals, serde::FieldOptions{}>{},
                serde::FieldMeta<"routing_query", &Routing::routing_query, serde::FieldOptions{}>{},
                serde::FieldMeta<"routing_info", &Routing::routing_info, serde::FieldOptions{}>{},
                serde::FieldMeta<"success", &Routing::success, serde::FieldOptions{}>{},
                serde::FieldMeta<"skipped", &Routing::skipped, serde::FieldOptions{}>{},
                serde::FieldMeta<"errors", &Routing::errors, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"not_applicable", &Routing::not_applicable, serde::FieldOptions{}>{},
                serde::FieldMeta<"not_attempted", &Routing::not_attempted, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "features_to_enable",
                    &Routing::features_to_enable,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"totals", &Routing::totals, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "defaultSelection",
                    &Routing::defaultSelection,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connectorSelection",
                    &Routing::connectorSelection,
                    serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "routing_config_request";
    }
};

} // namespace app::model::routing
