module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_model:open_router;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::model::open_router {

// ─── helper enums / row types retained from the original ───
enum class AlgorithmType
{
    SuccessRate,
    Elimination,
    DebitRouting,
};

class CardNetworkValue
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

class CardTypeValue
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

class CountryAlpha2Value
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

enum class DecisionEngineConfigVariant
{
    SuccessRate,
    Elimination,
};

enum class DecisionEngineDynamicAlgorithmType
{
    SuccessRate,
    Elimination,
};

class DecisionEngineGatewayWiseExtraScore
{
public:
    void set_gateway_name(std::string value)
    {
        gateway_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_gateway_name() const noexcept
    {
        return gateway_name;
    }

    void set_gateway_sigma_factor(double value)
    {
        gateway_sigma_factor = std::move(value);
    }

    [[nodiscard]] const double& get_gateway_sigma_factor() const noexcept
    {
        return gateway_sigma_factor;
    }

    std::string gateway_name{};
    double gateway_sigma_factor{};
};

class DecisionEngineMerchantCategoryCodeValue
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

enum class GrantLevel
{
    Profile,
    Merchant,
    Org,
};

class HierarchyProfile
{
public:
    void set_profile_id(std::string value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_profile_name(std::optional<std::string> value)
    {
        profile_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_profile_name() const noexcept
    {
        return profile_name;
    }

    std::string profile_id{};
    std::optional<std::string> profile_name{};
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

class PaymentIdValue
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

class PriorityLogicData
{
public:
    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    void set_status(std::optional<std::string> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_status() const noexcept
    {
        return status;
    }

    void set_failure_reason(std::optional<std::string> value)
    {
        failure_reason = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_failure_reason() const noexcept
    {
        return failure_reason;
    }

    std::optional<std::string> name{};
    std::optional<std::string> status{};
    std::optional<std::string> failure_reason{};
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

enum class RankingAlgorithm
{
    SrBasedRouting,
    PlBasedRouting,
    NtwBasedRouting,
};

class RegulatedNameValue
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

enum class TxnStatus
{
    Started,
    AuthenticationFailed,
    JuspayDeclined,
    PendingVbv,
    VBVSuccessful,
    Authorized,
    AuthorizationFailed,
    Charged,
    Authorizing,
    CODInitiated,
    Voided,
    VoidedPostCharge,
    VoidInitiated,
    Nop,
    CaptureInitiated,
    CaptureFailed,
    VoidFailed,
    AutoRefunded,
    PartialCharged,
    ToBeCharged,
    Pending,
    Failure,
    Declined,
};

class UnifiedError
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

    void set_user_message(std::string value)
    {
        user_message = std::move(value);
    }

    [[nodiscard]] const std::string& get_user_message() const noexcept
    {
        return user_message;
    }

    void set_developer_message(std::string value)
    {
        developer_message = std::move(value);
    }

    [[nodiscard]] const std::string& get_developer_message() const noexcept
    {
        return developer_message;
    }

    std::string code{};
    std::string user_message{};
    std::string developer_message{};
};

class CoBadgedCardNetworksInfo
{
public:
    void set_network(CardNetworkValue value)
    {
        network = std::move(value);
    }

    [[nodiscard]] const CardNetworkValue& get_network() const noexcept
    {
        return network;
    }

    void set_saving_percentage(std::optional<double> value)
    {
        saving_percentage = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_saving_percentage() const noexcept
    {
        return saving_percentage;
    }

    CardNetworkValue network{};
    std::optional<double> saving_percentage{};
};

class DebitRoutingRequestData
{
public:
    void set_co_badged_card_networks_info(std::vector<CardNetworkValue> value)
    {
        co_badged_card_networks_info = std::move(value);
    }

    [[nodiscard]] const std::vector<CardNetworkValue>&
    get_co_badged_card_networks_info() const noexcept
    {
        return co_badged_card_networks_info;
    }

    void set_issuer_country(CountryAlpha2Value value)
    {
        issuer_country = std::move(value);
    }

    [[nodiscard]] const CountryAlpha2Value& get_issuer_country() const noexcept
    {
        return issuer_country;
    }

    void set_is_regulated(bool value)
    {
        is_regulated = std::move(value);
    }

    [[nodiscard]] const bool& get_is_regulated() const noexcept
    {
        return is_regulated;
    }

    void set_regulated_name(std::optional<RegulatedNameValue> value)
    {
        regulated_name = std::move(value);
    }

    [[nodiscard]] const std::optional<RegulatedNameValue>& get_regulated_name() const noexcept
    {
        return regulated_name;
    }

    void set_card_type(CardTypeValue value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const CardTypeValue& get_card_type() const noexcept
    {
        return card_type;
    }

    std::vector<CardNetworkValue> co_badged_card_networks_info{};
    CountryAlpha2Value issuer_country{};
    bool is_regulated{};
    std::optional<RegulatedNameValue> regulated_name{};
    CardTypeValue card_type{};
};

class DecisionEngineSRSubLevelInputConfig
{
public:
    void set_payment_method_type(std::optional<std::string> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method_type() const noexcept
    {
        return payment_method_type;
    }

    void set_payment_method(std::optional<std::string> value)
    {
        payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_method() const noexcept
    {
        return payment_method;
    }

    void set_latency_threshold(std::optional<double> value)
    {
        latency_threshold = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_latency_threshold() const noexcept
    {
        return latency_threshold;
    }

    void set_bucket_size(std::optional<std::int32_t> value)
    {
        bucket_size = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int32_t>& get_bucket_size() const noexcept
    {
        return bucket_size;
    }

    void set_hedging_percent(std::optional<double> value)
    {
        hedging_percent = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_hedging_percent() const noexcept
    {
        return hedging_percent;
    }

    void set_lower_reset_factor(std::optional<double> value)
    {
        lower_reset_factor = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_lower_reset_factor() const noexcept
    {
        return lower_reset_factor;
    }

    void set_upper_reset_factor(std::optional<double> value)
    {
        upper_reset_factor = std::move(value);
    }

    [[nodiscard]] const std::optional<double>& get_upper_reset_factor() const noexcept
    {
        return upper_reset_factor;
    }

    void set_gateway_extra_score(
        std::optional<std::vector<DecisionEngineGatewayWiseExtraScore>> value
    )
    {
        gateway_extra_score = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DecisionEngineGatewayWiseExtraScore>>&
    get_gateway_extra_score() const noexcept
    {
        return gateway_extra_score;
    }

    std::optional<std::string> payment_method_type{};
    std::optional<std::string> payment_method{};
    std::optional<double> latency_threshold{};
    std::optional<std::int32_t> bucket_size{};
    std::optional<double> hedging_percent{};
    std::optional<double> lower_reset_factor{};
    std::optional<double> upper_reset_factor{};
    std::optional<std::vector<DecisionEngineGatewayWiseExtraScore>> gateway_extra_score{};
};

class HierarchyMerchant
{
public:
    void set_merchant_id(std::string value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_merchant_name(std::optional<std::string> value)
    {
        merchant_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_merchant_name() const noexcept
    {
        return merchant_name;
    }

    void set_profiles(std::vector<HierarchyProfile> value)
    {
        profiles = std::move(value);
    }

    [[nodiscard]] const std::vector<HierarchyProfile>& get_profiles() const noexcept
    {
        return profiles;
    }

    std::string merchant_id{};
    std::optional<std::string> merchant_name{};
    std::vector<HierarchyProfile> profiles{};
};

class PaymentInfo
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

    void set_currency(CurrencyValue value)
    {
        currency = std::move(value);
    }

    [[nodiscard]] const CurrencyValue& get_currency() const noexcept
    {
        return currency;
    }

    void set_preferred_connectors(std::optional<std::vector<std::string>> value)
    {
        preferred_connectors = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>&
    get_preferred_connectors() const noexcept
    {
        return preferred_connectors;
    }

    void set_payment_type(std::string value)
    {
        payment_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_type() const noexcept
    {
        return payment_type;
    }

    void set_metadata(std::optional<std::string> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_payment_method_type(std::string value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_payment_method_type() const noexcept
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

    void set_card_isin(std::optional<std::string> value)
    {
        card_isin = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_card_isin() const noexcept
    {
        return card_isin;
    }

    PaymentIdValue payment_id{};
    MinorUnitValue amount{};
    CurrencyValue currency{};
    std::optional<std::vector<std::string>> preferred_connectors{};
    std::string payment_type{};
    std::optional<std::string> metadata{};
    std::string payment_method_type{};
    PaymentMethodValue payment_method{};
    std::optional<std::string> card_isin{};
};

class PriorityLogicOutput
{
public:
    void set_is_enforcement(std::optional<bool> value)
    {
        is_enforcement = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_enforcement() const noexcept
    {
        return is_enforcement;
    }

    void set_gws(std::optional<std::vector<std::string>> value)
    {
        gws = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_gws() const noexcept
    {
        return gws;
    }

    void set_priority_logic_tag(std::optional<std::string> value)
    {
        priority_logic_tag = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_priority_logic_tag() const noexcept
    {
        return priority_logic_tag;
    }

    void set_gateway_reference_ids(
        std::optional<std::unordered_map<std::string, std::string>> value
    )
    {
        gateway_reference_ids = std::move(value);
    }

    [[nodiscard]] const std::optional<std::unordered_map<std::string, std::string>>&
    get_gateway_reference_ids() const noexcept
    {
        return gateway_reference_ids;
    }

    void set_primary_logic(std::optional<PriorityLogicData> value)
    {
        primary_logic = std::move(value);
    }

    [[nodiscard]] const std::optional<PriorityLogicData>& get_primary_logic() const noexcept
    {
        return primary_logic;
    }

    void set_fallback_logic(std::optional<PriorityLogicData> value)
    {
        fallback_logic = std::move(value);
    }

    [[nodiscard]] const std::optional<PriorityLogicData>& get_fallback_logic() const noexcept
    {
        return fallback_logic;
    }

    std::optional<bool> is_enforcement{};
    std::optional<std::vector<std::string>> gws{};
    std::optional<std::string> priority_logic_tag{};
    std::optional<std::unordered_map<std::string, std::string>> gateway_reference_ids{};
    std::optional<PriorityLogicData> primary_logic{};
    std::optional<PriorityLogicData> fallback_logic{};
};

class CoBadgedCardNetworks
{
public:
    void set_value(std::vector<CoBadgedCardNetworksInfo> value)
    {
        this->value = std::move(value);
    }

    [[nodiscard]] const std::vector<CoBadgedCardNetworksInfo>& get_value() const noexcept
    {
        return value;
    }

    std::vector<CoBadgedCardNetworksInfo> value{};
};

class HierarchyOrg
{
public:
    void set_org_id(std::string value)
    {
        org_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_org_id() const noexcept
    {
        return org_id;
    }

    void set_org_name(std::optional<std::string> value)
    {
        org_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_org_name() const noexcept
    {
        return org_name;
    }

    void set_merchants(std::vector<HierarchyMerchant> value)
    {
        merchants = std::move(value);
    }

    [[nodiscard]] const std::vector<HierarchyMerchant>& get_merchants() const noexcept
    {
        return merchants;
    }

    std::string org_id{};
    std::optional<std::string> org_name{};
    std::vector<HierarchyMerchant> merchants{};
};

class DebitRoutingOutput
{
public:
    void set_co_badged_card_networks_info(CoBadgedCardNetworks value)
    {
        co_badged_card_networks_info = std::move(value);
    }

    [[nodiscard]] const CoBadgedCardNetworks& get_co_badged_card_networks_info() const noexcept
    {
        return co_badged_card_networks_info;
    }

    void set_issuer_country(CountryAlpha2Value value)
    {
        issuer_country = std::move(value);
    }

    [[nodiscard]] const CountryAlpha2Value& get_issuer_country() const noexcept
    {
        return issuer_country;
    }

    void set_is_regulated(bool value)
    {
        is_regulated = std::move(value);
    }

    [[nodiscard]] const bool& get_is_regulated() const noexcept
    {
        return is_regulated;
    }

    void set_regulated_name(std::optional<RegulatedNameValue> value)
    {
        regulated_name = std::move(value);
    }

    [[nodiscard]] const std::optional<RegulatedNameValue>& get_regulated_name() const noexcept
    {
        return regulated_name;
    }

    void set_card_type(CardTypeValue value)
    {
        card_type = std::move(value);
    }

    [[nodiscard]] const CardTypeValue& get_card_type() const noexcept
    {
        return card_type;
    }

    CoBadgedCardNetworks co_badged_card_networks_info{};
    CountryAlpha2Value issuer_country{};
    bool is_regulated{};
    std::optional<RegulatedNameValue> regulated_name{};
    CardTypeValue card_type{};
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
class OpenRouter : public core::behavior::Query<OpenRouter>
{
public:
    CountryAlpha2Value acquirer_country{};
    SecretSerdeValueValue algorithm{};
    MinorUnitValue amount{};
    std::optional<std::int32_t> bucketSize{};
    std::optional<std::int32_t> bucket_size{};
    std::optional<std::string> cardIsin{};
    std::optional<std::string> card_isin{};
    CardTypeValue card_type{};
    std::optional<DebitRoutingRequestData> co_badged_card_data{};
    std::vector<CardNetworkValue> co_badged_card_networks_info{};
    std::string code{};
    DecisionEngineConfigVariant config{};
    CurrencyValue currency{};
    std::optional<DebitRoutingOutput> debit_routing_output{};
    std::optional<std::string> decided_gateway{};
    std::optional<std::int32_t> defaultBucketSize{};
    std::optional<std::vector<DecisionEngineGatewayWiseExtraScore>> defaultGatewayExtraScore{};
    std::optional<double> defaultHedgingPercent{};
    std::optional<double> defaultLatencyThreshold{};
    std::optional<double> defaultLowerResetFactor{};
    std::optional<double> defaultUpperResetFactor{};
    std::optional<std::int32_t> default_bucket_size{};
    std::optional<std::vector<DecisionEngineGatewayWiseExtraScore>> default_gateway_extra_score{};
    std::optional<double> default_hedging_percent{};
    std::optional<double> default_latency_threshold{};
    std::optional<double> default_lower_reset_factor{};
    std::optional<double> default_upper_reset_factor{};
    std::string developer_message{};
    std::optional<std::vector<std::string>> eligibleGatewayList{};
    std::optional<std::vector<std::string>> eligible_gateway_list{};
    std::optional<std::string> email{};
    std::string error_code{};
    UnifiedError error_info{};
    std::string error_message{};
    std::optional<std::string> failure_reason{};
    std::optional<PriorityLogicData> fallbackLogic{};
    std::optional<PriorityLogicData> fallback_logic{};
    std::optional<serde::Value> filter_wise_gateways{};
    std::string gateway{};
    std::optional<std::vector<DecisionEngineGatewayWiseExtraScore>> gatewayExtraScore{};
    std::string gatewayName{};
    std::optional<std::unordered_map<std::string, std::string>> gatewayReferenceIds{};
    double gatewaySigmaFactor{};
    std::optional<std::string> gateway_before_evaluation{};
    std::optional<std::vector<DecisionEngineGatewayWiseExtraScore>> gateway_extra_score{};
    std::optional<serde::Value> gateway_mga_id_map{};
    std::string gateway_name{};
    SecretSerdeValueValue gateway_priority_map{};
    std::optional<std::unordered_map<std::string, std::string>> gateway_reference_ids{};
    double gateway_sigma_factor{};
    std::optional<std::string> gateway_success_rate_based_decider_input{};
    std::optional<std::string> grant_id{};
    std::optional<GrantLevel> grant_level{};
    std::optional<std::vector<std::string>> gws{};
    std::optional<double> hedgingPercent{};
    std::optional<double> hedging_percent{};
    std::optional<bool> isEnforcement{};
    std::optional<bool> is_dynamic_mga_enabled{};
    std::optional<bool> is_enforcement{};
    bool is_regulated{};
    std::optional<bool> is_scheduled_outage{};
    CountryAlpha2Value issuer_country{};
    std::optional<double> latencyThreshold{};
    std::optional<double> latency_threshold{};
    std::optional<double> lowerResetFactor{};
    std::optional<double> lower_reset_factor{};
    ProfileIdValue merchantId{};
    DecisionEngineMerchantCategoryCodeValue merchant_category_code{};
    uuids::uuid merchant_id{};
    std::optional<std::string> merchant_name{};
    std::vector<HierarchyMerchant> merchants{};
    std::string message{};
    std::optional<std::string> metadata{};
    std::optional<std::string> name{};
    CardNetworkValue network{};
    std::string org_id{};
    std::optional<std::string> org_name{};
    std::vector<HierarchyOrg> orgs{};
    PaymentIdValue paymentId{};
    PaymentInfo paymentInfo{};
    PaymentMethodValue paymentMethod{};
    std::string paymentMethodType{};
    std::string paymentType{};
    PaymentIdValue payment_id{};
    PaymentInfo payment_info{};
    SecretSerdeValueValue payment_method{};
    std::optional<std::string> payment_method_type{};
    std::string payment_type{};
    std::optional<std::vector<std::string>> permissions{};
    std::optional<std::vector<std::string>> preferredConnectors{};
    std::optional<std::vector<std::string>> preferred_connectors{};
    std::optional<PriorityLogicData> primaryLogic{};
    std::optional<PriorityLogicData> primary_logic{};
    std::optional<std::string> priorityLogicTag{};
    std::optional<PriorityLogicOutput> priority_logic_output{};
    std::optional<std::string> priority_logic_tag{};
    std::string profile_id{};
    std::optional<std::string> profile_name{};
    std::vector<HierarchyProfile> profiles{};
    std::optional<RankingAlgorithm> rankingAlgorithm{};
    std::optional<RankingAlgorithm> ranking_algorithm{};
    std::optional<RegulatedNameValue> regulated_name{};
    bool report_stranded{};
    std::optional<std::string> reset_approach{};
    std::optional<std::string> routing_approach{};
    std::optional<std::string> routing_dimension{};
    std::optional<std::string> routing_dimension_level{};
    std::optional<double> saving_percentage{};
    SecretSerdeValueValue status{};
    std::optional<std::vector<DecisionEngineSRSubLevelInputConfig>> subLevelInputConfig{};
    std::optional<std::vector<DecisionEngineSRSubLevelInputConfig>> sub_level_input_config{};
    double threshold{};
    std::optional<double> upperResetFactor{};
    std::optional<double> upper_reset_factor{};
    std::string user_message{};
    std::vector<CoBadgedCardNetworksInfo> value{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<OpenRouter>::audit_metadata(),
            core::behavior::Query<OpenRouter>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "acquirer_country",
                    &OpenRouter::acquirer_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"algorithm", &OpenRouter::algorithm, serde::FieldOptions{}>{},
                serde::FieldMeta<"amount", &OpenRouter::amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"bucketSize", &OpenRouter::bucketSize, serde::FieldOptions{}>{},
                serde::FieldMeta<"bucket_size", &OpenRouter::bucket_size, serde::FieldOptions{}>{},
                serde::FieldMeta<"cardIsin", &OpenRouter::cardIsin, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_isin", &OpenRouter::card_isin, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_type", &OpenRouter::card_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "co_badged_card_data",
                    &OpenRouter::co_badged_card_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "co_badged_card_networks_info",
                    &OpenRouter::co_badged_card_networks_info,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"code", &OpenRouter::code, serde::FieldOptions{}>{},
                serde::FieldMeta<"config", &OpenRouter::config, serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &OpenRouter::currency, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "debit_routing_output",
                    &OpenRouter::debit_routing_output,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "decided_gateway",
                    &OpenRouter::decided_gateway,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "defaultBucketSize",
                    &OpenRouter::defaultBucketSize,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "defaultGatewayExtraScore",
                    &OpenRouter::defaultGatewayExtraScore,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "defaultHedgingPercent",
                    &OpenRouter::defaultHedgingPercent,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "defaultLatencyThreshold",
                    &OpenRouter::defaultLatencyThreshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "defaultLowerResetFactor",
                    &OpenRouter::defaultLowerResetFactor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "defaultUpperResetFactor",
                    &OpenRouter::defaultUpperResetFactor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_bucket_size",
                    &OpenRouter::default_bucket_size,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_gateway_extra_score",
                    &OpenRouter::default_gateway_extra_score,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_hedging_percent",
                    &OpenRouter::default_hedging_percent,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_latency_threshold",
                    &OpenRouter::default_latency_threshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_lower_reset_factor",
                    &OpenRouter::default_lower_reset_factor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "default_upper_reset_factor",
                    &OpenRouter::default_upper_reset_factor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "developer_message",
                    &OpenRouter::developer_message,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "eligibleGatewayList",
                    &OpenRouter::eligibleGatewayList,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "eligible_gateway_list",
                    &OpenRouter::eligible_gateway_list,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &OpenRouter::email, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_code", &OpenRouter::error_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"error_info", &OpenRouter::error_info, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"error_message", &OpenRouter::error_message, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "failure_reason",
                    &OpenRouter::failure_reason,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"fallbackLogic", &OpenRouter::fallbackLogic, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "fallback_logic",
                    &OpenRouter::fallback_logic,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "filter_wise_gateways",
                    &OpenRouter::filter_wise_gateways,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"gateway", &OpenRouter::gateway, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gatewayExtraScore",
                    &OpenRouter::gatewayExtraScore,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"gatewayName", &OpenRouter::gatewayName, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gatewayReferenceIds",
                    &OpenRouter::gatewayReferenceIds,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gatewaySigmaFactor",
                    &OpenRouter::gatewaySigmaFactor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gateway_before_evaluation",
                    &OpenRouter::gateway_before_evaluation,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gateway_extra_score",
                    &OpenRouter::gateway_extra_score,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gateway_mga_id_map",
                    &OpenRouter::gateway_mga_id_map,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"gateway_name", &OpenRouter::gateway_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gateway_priority_map",
                    &OpenRouter::gateway_priority_map,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gateway_reference_ids",
                    &OpenRouter::gateway_reference_ids,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gateway_sigma_factor",
                    &OpenRouter::gateway_sigma_factor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gateway_success_rate_based_decider_input",
                    &OpenRouter::gateway_success_rate_based_decider_input,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"grant_id", &OpenRouter::grant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"grant_level", &OpenRouter::grant_level, serde::FieldOptions{}>{},
                serde::FieldMeta<"gws", &OpenRouter::gws, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "hedgingPercent",
                    &OpenRouter::hedgingPercent,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "hedging_percent",
                    &OpenRouter::hedging_percent,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"isEnforcement", &OpenRouter::isEnforcement, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_dynamic_mga_enabled",
                    &OpenRouter::is_dynamic_mga_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_enforcement",
                    &OpenRouter::is_enforcement,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"is_regulated", &OpenRouter::is_regulated, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_scheduled_outage",
                    &OpenRouter::is_scheduled_outage,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "issuer_country",
                    &OpenRouter::issuer_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "latencyThreshold",
                    &OpenRouter::latencyThreshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "latency_threshold",
                    &OpenRouter::latency_threshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "lowerResetFactor",
                    &OpenRouter::lowerResetFactor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "lower_reset_factor",
                    &OpenRouter::lower_reset_factor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"merchantId", &OpenRouter::merchantId, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_category_code",
                    &OpenRouter::merchant_category_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &OpenRouter::merchant_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"merchant_name", &OpenRouter::merchant_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchants", &OpenRouter::merchants, serde::FieldOptions{}>{},
                serde::FieldMeta<"message", &OpenRouter::message, serde::FieldOptions{}>{},
                serde::FieldMeta<"metadata", &OpenRouter::metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &OpenRouter::name, serde::FieldOptions{}>{},
                serde::FieldMeta<"network", &OpenRouter::network, serde::FieldOptions{}>{},
                serde::FieldMeta<"org_id", &OpenRouter::org_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"org_name", &OpenRouter::org_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"orgs", &OpenRouter::orgs, serde::FieldOptions{}>{},
                serde::FieldMeta<"paymentId", &OpenRouter::paymentId, serde::FieldOptions{}>{},
                serde::FieldMeta<"paymentInfo", &OpenRouter::paymentInfo, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"paymentMethod", &OpenRouter::paymentMethod, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "paymentMethodType",
                    &OpenRouter::paymentMethodType,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"paymentType", &OpenRouter::paymentType, serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_id", &OpenRouter::payment_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_info", &OpenRouter::payment_info, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method",
                    &OpenRouter::payment_method,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &OpenRouter::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_type", &OpenRouter::payment_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"permissions", &OpenRouter::permissions, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "preferredConnectors",
                    &OpenRouter::preferredConnectors,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "preferred_connectors",
                    &OpenRouter::preferred_connectors,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"primaryLogic", &OpenRouter::primaryLogic, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"primary_logic", &OpenRouter::primary_logic, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "priorityLogicTag",
                    &OpenRouter::priorityLogicTag,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "priority_logic_output",
                    &OpenRouter::priority_logic_output,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "priority_logic_tag",
                    &OpenRouter::priority_logic_tag,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &OpenRouter::profile_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"profile_name", &OpenRouter::profile_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"profiles", &OpenRouter::profiles, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "rankingAlgorithm",
                    &OpenRouter::rankingAlgorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "ranking_algorithm",
                    &OpenRouter::ranking_algorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "regulated_name",
                    &OpenRouter::regulated_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "report_stranded",
                    &OpenRouter::report_stranded,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "reset_approach",
                    &OpenRouter::reset_approach,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_approach",
                    &OpenRouter::routing_approach,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_dimension",
                    &OpenRouter::routing_dimension,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_dimension_level",
                    &OpenRouter::routing_dimension_level,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "saving_percentage",
                    &OpenRouter::saving_percentage,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &OpenRouter::status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "subLevelInputConfig",
                    &OpenRouter::subLevelInputConfig,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sub_level_input_config",
                    &OpenRouter::sub_level_input_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"threshold", &OpenRouter::threshold, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "upperResetFactor",
                    &OpenRouter::upperResetFactor,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "upper_reset_factor",
                    &OpenRouter::upper_reset_factor,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"user_message", &OpenRouter::user_message, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &OpenRouter::value, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "open_router_decide_gateway_request";
    }
};

} // namespace app::model::open_router
