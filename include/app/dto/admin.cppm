module;
#define UUID_SYSTEM_GENERATOR
#include <simdjson.h>
#include <toml++/toml.hpp>
#include <uuid.h>
export module app_dto:admin;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::dto::admin {

enum class AcceptedCountries
{
    EnableOnly,
    DisableOnly,
    AllAccepted,
};

enum class AcceptedCurrencies
{
    EnableOnly,
    DisableOnly,
    AllAccepted,
};

enum class AdditionalMerchantData
{
    OpenBankingRecipientData,
};

class AddressDetailsValue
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

class AlwaysEnableOvercaptureBoolValue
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

class AlwaysRequestExtendedAuthorizationValue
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

class AuthenticationConnectorAccountMapValue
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

class CardSegmentTypeValue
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

enum class CardTestingGuardStatus
{
    Enabled,
    Disabled,
};

class CardTypeValue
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


enum class ConnectorAuthType
{
    TemporaryAuth,
    HeaderKey,
    BodyKey,
    SignatureKey,
    MultiAuthKey,
    CurrencyAuthKey,
    CertificateAuth,
    NoKey,
};

class ConnectorStatusValue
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

class ConnectorTypeValue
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

class ConnectorValue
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

class CountryAlpha2Value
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

class DisputePollingIntervalInHoursValue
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

class ElementPositionValue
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

class ElementSizeValue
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

class EnabledPaymentMethodValue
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

class ExternalVaultEnabledValue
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

class FrmActionValue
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

class FrmPreferredFlowTypesValue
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

class FundingSourceValue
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

class GenericLinkUiConfigValue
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

class IntentStatusValue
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

class InvoiceStatusValue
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

class MandateStatusValue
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

class MaskedHeaders
{
public:
    void set_value(std::unordered_map<std::string, std::string> v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::string>& get_value() const noexcept
    {
        return value;
    }

    std::unordered_map<std::string, std::string> value{};
};

enum class MerchantAccountData
{
    Iban,
    Bacs,
    FasterPayments,
    Sepa,
    SepaInstant,
    Elixir,
    Bankgiro,
    Plusgiro,
};

class MerchantAccountTypeValue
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

class MerchantCategoryCodeValue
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

class MerchantConnectorAccountIdValue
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

class MerchantConnectorWebhookDetails
{
public:
    void set_merchant_secret(std::string value)
    {
        merchant_secret = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_secret() const noexcept
    {
        return merchant_secret;
    }

    void set_additional_secret(std::optional<std::string> value)
    {
        additional_secret = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_additional_secret() const noexcept
    {
        return additional_secret;
    }

    std::string merchant_secret{};
    std::optional<std::string> additional_secret{};
};

class MerchantCountryCodeValue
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

class MerchantProductTypeValue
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

enum class MerchantRecipientData
{
    ConnectorRecipientId,
    WalletId,
    AccountData,
};

enum class NetworkTokeizationProviderCredentials
{
    InternalNetworkTokenService,
};

class OfferEngineMerchantConfig
{
public:
    void set_api_key(std::string value)
    {
        api_key = std::move(value);
    }

    [[nodiscard]] const std::string& get_api_key() const noexcept
    {
        return api_key;
    }

    void set_merchant_id(std::string value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    std::string api_key{};
    std::string merchant_id{};
};

class OptionalEncryptableNameValue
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

class OrganizationIdValue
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

class PaymentMethodsEnabledValue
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

class PayoutStatusValue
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

class ProfileAcquirerConfigsResponseValue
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

class ProfileAcquirerResponseValue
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

class ReconStatusValue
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

class RefundStatusValue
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

class RequestPaymentMethodTypesValue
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

class RevenueRecoveryMetadata
{
public:
    void set_max_retry_count(std::uint16_t value)
    {
        max_retry_count = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_max_retry_count() const noexcept
    {
        return max_retry_count;
    }

    void set_billing_connector_retry_threshold(std::uint16_t value)
    {
        billing_connector_retry_threshold = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_billing_connector_retry_threshold() const noexcept
    {
        return billing_connector_retry_threshold;
    }

    void set_max_hybrid_cascading_retry_count(std::uint16_t value)
    {
        max_hybrid_cascading_retry_count = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_max_hybrid_cascading_retry_count() const noexcept
    {
        return max_hybrid_cascading_retry_count;
    }

    void set_grace_period_days(std::uint16_t value)
    {
        grace_period_days = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_grace_period_days() const noexcept
    {
        return grace_period_days;
    }

    void set_enable_partial_authorization(bool value)
    {
        enable_partial_authorization = std::move(value);
    }

    [[nodiscard]] const bool& get_enable_partial_authorization() const noexcept
    {
        return enable_partial_authorization;
    }

    void set_max_hard_decline_retries(std::uint16_t value)
    {
        max_hard_decline_retries = std::move(value);
    }

    [[nodiscard]] const std::uint16_t& get_max_hard_decline_retries() const noexcept
    {
        return max_hard_decline_retries;
    }

    void set_billing_account_reference(std::unordered_map<std::string, std::string> value)
    {
        billing_account_reference = std::move(value);
    }

    [[nodiscard]] const std::unordered_map<std::string, std::string>&
    get_billing_account_reference() const noexcept
    {
        return billing_account_reference;
    }

    std::uint16_t max_retry_count{};
    std::uint16_t billing_connector_retry_threshold{};
    std::uint16_t max_hybrid_cascading_retry_count{};
    std::uint16_t grace_period_days{};
    bool enable_partial_authorization{};
    std::uint16_t max_hard_decline_retries{};
    std::unordered_map<std::string, std::string> billing_account_reference{};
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

class TransactionDetailsUiConfiguration
{
public:
    void set_position(std::optional<std::int8_t> value)
    {
        position = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int8_t>& get_position() const noexcept
    {
        return position;
    }

    void set_is_key_bold(std::optional<bool> value)
    {
        is_key_bold = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_key_bold() const noexcept
    {
        return is_key_bold;
    }

    void set_is_value_bold(std::optional<bool> value)
    {
        is_value_bold = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_is_value_bold() const noexcept
    {
        return is_value_bold;
    }

    std::optional<std::int8_t> position{};
    std::optional<bool> is_key_bold{};
    std::optional<bool> is_value_bold{};
};

class TtlForExtendedCardInfo
{
public:
    void set_value(std::uint16_t v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::uint16_t& get_value() const noexcept
    {
        return value;
    }

    std::uint16_t value{};
};

class UIWidgetFormLayoutValue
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

class VaultSdkValue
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

class VaultTokenTypeValue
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

class AuthenticationConnectorDetails
{
public:
    void set_authentication_connectors(std::vector<AuthenticationConnectorsValue> value)
    {
        authentication_connectors = std::move(value);
    }

    [[nodiscard]] const std::vector<AuthenticationConnectorsValue>&
    get_authentication_connectors() const noexcept
    {
        return authentication_connectors;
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

    std::vector<AuthenticationConnectorsValue> authentication_connectors{};
    std::string three_ds_requestor_url{};
    std::optional<std::string> three_ds_requestor_app_url{};
};

class BusinessGenericLinkConfig
{
public:
    void set_domain_name(std::optional<std::string> value)
    {
        domain_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_domain_name() const noexcept
    {
        return domain_name;
    }

    void set_allowed_domains(std::vector<std::string> value)
    {
        allowed_domains = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_allowed_domains() const noexcept
    {
        return allowed_domains;
    }

    void set_ui_config(GenericLinkUiConfigValue value)
    {
        ui_config = std::move(value);
    }

    [[nodiscard]] const GenericLinkUiConfigValue& get_ui_config() const noexcept
    {
        return ui_config;
    }

    std::optional<std::string> domain_name{};
    std::vector<std::string> allowed_domains{};
    GenericLinkUiConfigValue ui_config{};
};

class CardBlockingConfig
{
public:
    void set_issuing_country(std::optional<std::vector<CountryAlpha2Value>> value)
    {
        issuing_country = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CountryAlpha2Value>>&
    get_issuing_country() const noexcept
    {
        return issuing_country;
    }

    void set_card_types(std::optional<std::vector<CardTypeValue>> value)
    {
        card_types = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardTypeValue>>& get_card_types() const noexcept
    {
        return card_types;
    }

    void set_card_subtypes(std::optional<std::vector<std::string>> value)
    {
        card_subtypes = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_card_subtypes() const noexcept
    {
        return card_subtypes;
    }

    void set_issuers(std::optional<std::vector<std::string>> value)
    {
        issuers = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>& get_issuers() const noexcept
    {
        return issuers;
    }

    void set_block_if_bin_info_unavailable(std::optional<bool> value)
    {
        block_if_bin_info_unavailable = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_block_if_bin_info_unavailable() const noexcept
    {
        return block_if_bin_info_unavailable;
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

    void set_funding_sources(std::optional<std::vector<FundingSourceValue>> value)
    {
        funding_sources = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<FundingSourceValue>>&
    get_funding_sources() const noexcept
    {
        return funding_sources;
    }

    void set_card_segment_types(std::optional<std::vector<CardSegmentTypeValue>> value)
    {
        card_segment_types = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardSegmentTypeValue>>&
    get_card_segment_types() const noexcept
    {
        return card_segment_types;
    }

    void set_block_virtual_cards(std::optional<bool> value)
    {
        block_virtual_cards = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_block_virtual_cards() const noexcept
    {
        return block_virtual_cards;
    }

    void set_block_non_reloadable_prepaid_cards(std::optional<bool> value)
    {
        block_non_reloadable_prepaid_cards = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_block_non_reloadable_prepaid_cards() const noexcept
    {
        return block_non_reloadable_prepaid_cards;
    }

    void set_gambling_blocked(std::optional<bool> value)
    {
        gambling_blocked = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_gambling_blocked() const noexcept
    {
        return gambling_blocked;
    }

    std::optional<std::vector<CountryAlpha2Value>> issuing_country{};
    std::optional<std::vector<CardTypeValue>> card_types{};
    std::optional<std::vector<std::string>> card_subtypes{};
    std::optional<std::vector<std::string>> issuers{};
    std::optional<bool> block_if_bin_info_unavailable{};
    std::optional<std::vector<CardNetworkValue>> card_networks{};
    std::optional<std::vector<FundingSourceValue>> funding_sources{};
    std::optional<std::vector<CardSegmentTypeValue>> card_segment_types{};
    std::optional<bool> block_virtual_cards{};
    std::optional<bool> block_non_reloadable_prepaid_cards{};
    std::optional<bool> gambling_blocked{};
};

class CardTestingGuardConfig
{
public:
    void set_card_ip_blocking_status(CardTestingGuardStatus value)
    {
        card_ip_blocking_status = std::move(value);
    }

    [[nodiscard]] const CardTestingGuardStatus& get_card_ip_blocking_status() const noexcept
    {
        return card_ip_blocking_status;
    }

    void set_card_ip_blocking_threshold(std::int32_t value)
    {
        card_ip_blocking_threshold = std::move(value);
    }

    [[nodiscard]] const std::int32_t& get_card_ip_blocking_threshold() const noexcept
    {
        return card_ip_blocking_threshold;
    }

    void set_guest_user_card_blocking_status(CardTestingGuardStatus value)
    {
        guest_user_card_blocking_status = std::move(value);
    }

    [[nodiscard]] const CardTestingGuardStatus& get_guest_user_card_blocking_status() const noexcept
    {
        return guest_user_card_blocking_status;
    }

    void set_guest_user_card_blocking_threshold(std::int32_t value)
    {
        guest_user_card_blocking_threshold = std::move(value);
    }

    [[nodiscard]] const std::int32_t& get_guest_user_card_blocking_threshold() const noexcept
    {
        return guest_user_card_blocking_threshold;
    }

    void set_customer_id_blocking_status(CardTestingGuardStatus value)
    {
        customer_id_blocking_status = std::move(value);
    }

    [[nodiscard]] const CardTestingGuardStatus& get_customer_id_blocking_status() const noexcept
    {
        return customer_id_blocking_status;
    }

    void set_customer_id_blocking_threshold(std::int32_t value)
    {
        customer_id_blocking_threshold = std::move(value);
    }

    [[nodiscard]] const std::int32_t& get_customer_id_blocking_threshold() const noexcept
    {
        return customer_id_blocking_threshold;
    }

    void set_card_testing_guard_expiry(std::int32_t value)
    {
        card_testing_guard_expiry = std::move(value);
    }

    [[nodiscard]] const std::int32_t& get_card_testing_guard_expiry() const noexcept
    {
        return card_testing_guard_expiry;
    }

    void set_guest_ip_blocking_status(std::optional<CardTestingGuardStatus> value)
    {
        guest_ip_blocking_status = std::move(value);
    }

    [[nodiscard]] const std::optional<CardTestingGuardStatus>&
    get_guest_ip_blocking_status() const noexcept
    {
        return guest_ip_blocking_status;
    }

    void set_guest_ip_blocking_threshold(std::optional<std::int32_t> value)
    {
        guest_ip_blocking_threshold = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int32_t>&
    get_guest_ip_blocking_threshold() const noexcept
    {
        return guest_ip_blocking_threshold;
    }

    CardTestingGuardStatus card_ip_blocking_status{};
    std::int32_t card_ip_blocking_threshold{};
    CardTestingGuardStatus guest_user_card_blocking_status{};
    std::int32_t guest_user_card_blocking_threshold{};
    CardTestingGuardStatus customer_id_blocking_status{};
    std::int32_t customer_id_blocking_threshold{};
    std::int32_t card_testing_guard_expiry{};
    std::optional<CardTestingGuardStatus> guest_ip_blocking_status{};
    std::optional<std::int32_t> guest_ip_blocking_threshold{};
};

class ConnectorWalletDetails
{
public:
    void set_apple_pay_combined(std::optional<SecretSerdeValueValue> value)
    {
        apple_pay_combined = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>&
    get_apple_pay_combined() const noexcept
    {
        return apple_pay_combined;
    }

    void set_apple_pay(std::optional<SecretSerdeValueValue> value)
    {
        apple_pay = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_apple_pay() const noexcept
    {
        return apple_pay;
    }

    void set_amazon_pay(std::optional<SecretSerdeValueValue> value)
    {
        amazon_pay = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_amazon_pay() const noexcept
    {
        return amazon_pay;
    }

    void set_samsung_pay(std::optional<SecretSerdeValueValue> value)
    {
        samsung_pay = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_samsung_pay() const noexcept
    {
        return samsung_pay;
    }

    void set_paze(std::optional<SecretSerdeValueValue> value)
    {
        paze = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_paze() const noexcept
    {
        return paze;
    }

    void set_google_pay(std::optional<SecretSerdeValueValue> value)
    {
        google_pay = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_google_pay() const noexcept
    {
        return google_pay;
    }

    std::optional<SecretSerdeValueValue> apple_pay_combined{};
    std::optional<SecretSerdeValueValue> apple_pay{};
    std::optional<SecretSerdeValueValue> amazon_pay{};
    std::optional<SecretSerdeValueValue> samsung_pay{};
    std::optional<SecretSerdeValueValue> paze{};
    std::optional<SecretSerdeValueValue> google_pay{};
};

class ExtendedCardInfoConfig
{
public:
    void set_public_key(std::string value)
    {
        public_key = std::move(value);
    }

    [[nodiscard]] const std::string& get_public_key() const noexcept
    {
        return public_key;
    }

    void set_ttl_in_secs(TtlForExtendedCardInfo value)
    {
        ttl_in_secs = std::move(value);
    }

    [[nodiscard]] const TtlForExtendedCardInfo& get_ttl_in_secs() const noexcept
    {
        return ttl_in_secs;
    }

    std::string public_key{};
    TtlForExtendedCardInfo ttl_in_secs{};
};

class FrmPaymentMethodType
{
public:
    void set_payment_method_type(std::optional<PaymentMethodTypeValue> value)
    {
        payment_method_type = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentMethodTypeValue>&
    get_payment_method_type() const noexcept
    {
        return payment_method_type;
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

    void set_flow(FrmPreferredFlowTypesValue value)
    {
        flow = std::move(value);
    }

    [[nodiscard]] const FrmPreferredFlowTypesValue& get_flow() const noexcept
    {
        return flow;
    }

    void set_action(FrmActionValue value)
    {
        action = std::move(value);
    }

    [[nodiscard]] const FrmActionValue& get_action() const noexcept
    {
        return action;
    }

    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<std::vector<CardNetworkValue>> card_networks{};
    FrmPreferredFlowTypesValue flow{};
    FrmActionValue action{};
};

class MerchantAccountMetadata
{
public:
    void set_compatible_connector(std::optional<ConnectorValue> value)
    {
        compatible_connector = std::move(value);
    }

    [[nodiscard]] const std::optional<ConnectorValue>& get_compatible_connector() const noexcept
    {
        return compatible_connector;
    }

    void set_data(std::optional<SecretSerdeValueValue> value)
    {
        data = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_data() const noexcept
    {
        return data;
    }

    std::optional<ConnectorValue> compatible_connector{};
    std::optional<SecretSerdeValueValue> data{};
};

class MerchantConnectorAccountFeatureMetadata
{
public:
    void set_revenue_recovery(std::optional<RevenueRecoveryMetadata> value)
    {
        revenue_recovery = std::move(value);
    }

    [[nodiscard]] const std::optional<RevenueRecoveryMetadata>&
    get_revenue_recovery() const noexcept
    {
        return revenue_recovery;
    }

    std::optional<RevenueRecoveryMetadata> revenue_recovery{};
};

class MerchantDetails
{
public:
    void set_primary_contact_person(std::optional<std::string> value)
    {
        primary_contact_person = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_primary_contact_person() const noexcept
    {
        return primary_contact_person;
    }

    void set_primary_phone(std::optional<std::string> value)
    {
        primary_phone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_primary_phone() const noexcept
    {
        return primary_phone;
    }

    void set_primary_email(std::optional<EmailValue> value)
    {
        primary_email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_primary_email() const noexcept
    {
        return primary_email;
    }

    void set_secondary_contact_person(std::optional<std::string> value)
    {
        secondary_contact_person = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_secondary_contact_person() const noexcept
    {
        return secondary_contact_person;
    }

    void set_secondary_phone(std::optional<std::string> value)
    {
        secondary_phone = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_secondary_phone() const noexcept
    {
        return secondary_phone;
    }

    void set_secondary_email(std::optional<EmailValue> value)
    {
        secondary_email = std::move(value);
    }

    [[nodiscard]] const std::optional<EmailValue>& get_secondary_email() const noexcept
    {
        return secondary_email;
    }

    void set_website(std::optional<std::string> value)
    {
        website = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_website() const noexcept
    {
        return website;
    }

    void set_about_business(std::optional<std::string> value)
    {
        about_business = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_about_business() const noexcept
    {
        return about_business;
    }

    void set_address(std::optional<AddressDetailsValue> value)
    {
        address = std::move(value);
    }

    [[nodiscard]] const std::optional<AddressDetailsValue>& get_address() const noexcept
    {
        return address;
    }

    void set_merchant_tax_registration_id(std::optional<std::string> value)
    {
        merchant_tax_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_merchant_tax_registration_id() const noexcept
    {
        return merchant_tax_registration_id;
    }

    void set_merchant_vat_registration_id(std::optional<std::string> value)
    {
        merchant_vat_registration_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>&
    get_merchant_vat_registration_id() const noexcept
    {
        return merchant_vat_registration_id;
    }

    std::optional<std::string> primary_contact_person{};
    std::optional<std::string> primary_phone{};
    std::optional<EmailValue> primary_email{};
    std::optional<std::string> secondary_contact_person{};
    std::optional<std::string> secondary_phone{};
    std::optional<EmailValue> secondary_email{};
    std::optional<std::string> website{};
    std::optional<std::string> about_business{};
    std::optional<AddressDetailsValue> address{};
    std::optional<std::string> merchant_tax_registration_id{};
    std::optional<std::string> merchant_vat_registration_id{};
};

class PaymentLinkBackgroundImageConfig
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

    void set_position(std::optional<ElementPositionValue> value)
    {
        position = std::move(value);
    }

    [[nodiscard]] const std::optional<ElementPositionValue>& get_position() const noexcept
    {
        return position;
    }

    void set_size(std::optional<ElementSizeValue> value)
    {
        size = std::move(value);
    }

    [[nodiscard]] const std::optional<ElementSizeValue>& get_size() const noexcept
    {
        return size;
    }

    UrlValue url{};
    std::optional<ElementPositionValue> position{};
    std::optional<ElementSizeValue> size{};
};

class PaymentLinkTransactionDetails
{
public:
    void set_key(std::string value)
    {
        key = std::move(value);
    }

    [[nodiscard]] const std::string& get_key() const noexcept
    {
        return key;
    }

    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    void set_ui_configuration(std::optional<TransactionDetailsUiConfiguration> value)
    {
        ui_configuration = std::move(value);
    }

    [[nodiscard]] const std::optional<TransactionDetailsUiConfiguration>&
    get_ui_configuration() const noexcept
    {
        return ui_configuration;
    }

    std::string key{};
    std::string value{};
    std::optional<TransactionDetailsUiConfiguration> ui_configuration{};
};

class PaymentMethodsEnabled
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

    void set_payment_method_types(std::optional<std::vector<RequestPaymentMethodTypesValue>> value)
    {
        payment_method_types = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<RequestPaymentMethodTypesValue>>&
    get_payment_method_types() const noexcept
    {
        return payment_method_types;
    }

    PaymentMethodValue payment_method{};
    std::optional<std::vector<RequestPaymentMethodTypesValue>> payment_method_types{};
};

class PrimaryBusinessDetails
{
public:
    void set_country(CountryAlpha2Value value)
    {
        country = std::move(value);
    }

    [[nodiscard]] const CountryAlpha2Value& get_country() const noexcept
    {
        return country;
    }

    void set_business(std::string value)
    {
        business = std::move(value);
    }

    [[nodiscard]] const std::string& get_business() const noexcept
    {
        return business;
    }

    CountryAlpha2Value country{};
    std::string business{};
};

class SurchargeConnectorDetails
{
public:
    void set_surcharge_connector_id(std::optional<MerchantConnectorAccountIdValue> value)
    {
        surcharge_connector_id = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantConnectorAccountIdValue>&
    get_surcharge_connector_id() const noexcept
    {
        return surcharge_connector_id;
    }

    std::optional<MerchantConnectorAccountIdValue> surcharge_connector_id{};
};

class VaultTokenField
{
public:
    void set_token_type(VaultTokenTypeValue value)
    {
        token_type = std::move(value);
    }

    [[nodiscard]] const VaultTokenTypeValue& get_token_type() const noexcept
    {
        return token_type;
    }

    VaultTokenTypeValue token_type{};
};

class WebhookDetailsRequest
{
public:
    void set_webhook_version(std::optional<std::string> value)
    {
        webhook_version = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_webhook_version() const noexcept
    {
        return webhook_version;
    }

    void set_webhook_username(std::optional<std::string> value)
    {
        webhook_username = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_webhook_username() const noexcept
    {
        return webhook_username;
    }

    void set_webhook_password(std::optional<std::string> value)
    {
        webhook_password = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_webhook_password() const noexcept
    {
        return webhook_password;
    }

    void set_webhook_url(std::optional<std::string> value)
    {
        webhook_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_webhook_url() const noexcept
    {
        return webhook_url;
    }

    void set_payment_created_enabled(std::optional<bool> value)
    {
        payment_created_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_payment_created_enabled() const noexcept
    {
        return payment_created_enabled;
    }

    void set_payment_succeeded_enabled(std::optional<bool> value)
    {
        payment_succeeded_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_payment_succeeded_enabled() const noexcept
    {
        return payment_succeeded_enabled;
    }

    void set_payment_failed_enabled(std::optional<bool> value)
    {
        payment_failed_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_payment_failed_enabled() const noexcept
    {
        return payment_failed_enabled;
    }

    void set_payment_statuses_enabled(std::optional<std::vector<IntentStatusValue>> value)
    {
        payment_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<IntentStatusValue>>&
    get_payment_statuses_enabled() const noexcept
    {
        return payment_statuses_enabled;
    }

    void set_refund_statuses_enabled(std::optional<std::vector<RefundStatusValue>> value)
    {
        refund_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<RefundStatusValue>>&
    get_refund_statuses_enabled() const noexcept
    {
        return refund_statuses_enabled;
    }

    void set_payout_statuses_enabled(std::optional<std::vector<PayoutStatusValue>> value)
    {
        payout_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PayoutStatusValue>>&
    get_payout_statuses_enabled() const noexcept
    {
        return payout_statuses_enabled;
    }

    void set_dispute_statuses_enabled(std::optional<std::vector<DisputeStatusValue>> value)
    {
        dispute_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DisputeStatusValue>>&
    get_dispute_statuses_enabled() const noexcept
    {
        return dispute_statuses_enabled;
    }

    void set_mandate_statuses_enabled(std::optional<std::vector<MandateStatusValue>> value)
    {
        mandate_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<MandateStatusValue>>&
    get_mandate_statuses_enabled() const noexcept
    {
        return mandate_statuses_enabled;
    }

    void set_invoice_statuses_enabled(std::optional<std::vector<InvoiceStatusValue>> value)
    {
        invoice_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<InvoiceStatusValue>>&
    get_invoice_statuses_enabled() const noexcept
    {
        return invoice_statuses_enabled;
    }

    std::optional<std::string> webhook_version{};
    std::optional<std::string> webhook_username{};
    std::optional<std::string> webhook_password{};
    std::optional<std::string> webhook_url{};
    std::optional<bool> payment_created_enabled{};
    std::optional<bool> payment_succeeded_enabled{};
    std::optional<bool> payment_failed_enabled{};
    std::optional<std::vector<IntentStatusValue>> payment_statuses_enabled{};
    std::optional<std::vector<RefundStatusValue>> refund_statuses_enabled{};
    std::optional<std::vector<PayoutStatusValue>> payout_statuses_enabled{};
    std::optional<std::vector<DisputeStatusValue>> dispute_statuses_enabled{};
    std::optional<std::vector<MandateStatusValue>> mandate_statuses_enabled{};
    std::optional<std::vector<InvoiceStatusValue>> invoice_statuses_enabled{};
};

class WebhookDetailsResponse
{
public:
    void set_webhook_version(std::optional<std::string> value)
    {
        webhook_version = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_webhook_version() const noexcept
    {
        return webhook_version;
    }

    void set_webhook_username(std::optional<std::string> value)
    {
        webhook_username = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_webhook_username() const noexcept
    {
        return webhook_username;
    }

    void set_webhook_password(std::optional<std::string> value)
    {
        webhook_password = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_webhook_password() const noexcept
    {
        return webhook_password;
    }

    void set_webhook_url(std::optional<std::string> value)
    {
        webhook_url = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_webhook_url() const noexcept
    {
        return webhook_url;
    }

    void set_payment_created_enabled(std::optional<bool> value)
    {
        payment_created_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_payment_created_enabled() const noexcept
    {
        return payment_created_enabled;
    }

    void set_payment_succeeded_enabled(std::optional<bool> value)
    {
        payment_succeeded_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_payment_succeeded_enabled() const noexcept
    {
        return payment_succeeded_enabled;
    }

    void set_payment_failed_enabled(std::optional<bool> value)
    {
        payment_failed_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_payment_failed_enabled() const noexcept
    {
        return payment_failed_enabled;
    }

    void set_payment_statuses_enabled(std::optional<std::vector<IntentStatusValue>> value)
    {
        payment_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<IntentStatusValue>>&
    get_payment_statuses_enabled() const noexcept
    {
        return payment_statuses_enabled;
    }

    void set_refund_statuses_enabled(std::optional<std::vector<RefundStatusValue>> value)
    {
        refund_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<RefundStatusValue>>&
    get_refund_statuses_enabled() const noexcept
    {
        return refund_statuses_enabled;
    }

    void set_payout_statuses_enabled(std::optional<std::vector<PayoutStatusValue>> value)
    {
        payout_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PayoutStatusValue>>&
    get_payout_statuses_enabled() const noexcept
    {
        return payout_statuses_enabled;
    }

    void set_dispute_statuses_enabled(std::optional<std::vector<DisputeStatusValue>> value)
    {
        dispute_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<DisputeStatusValue>>&
    get_dispute_statuses_enabled() const noexcept
    {
        return dispute_statuses_enabled;
    }

    void set_mandate_statuses_enabled(std::optional<std::vector<MandateStatusValue>> value)
    {
        mandate_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<MandateStatusValue>>&
    get_mandate_statuses_enabled() const noexcept
    {
        return mandate_statuses_enabled;
    }

    void set_invoice_statuses_enabled(std::optional<std::vector<InvoiceStatusValue>> value)
    {
        invoice_statuses_enabled = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<InvoiceStatusValue>>&
    get_invoice_statuses_enabled() const noexcept
    {
        return invoice_statuses_enabled;
    }

    std::optional<std::string> webhook_version{};
    std::optional<std::string> webhook_username{};
    std::optional<std::string> webhook_password{};
    std::optional<std::string> webhook_url{};
    std::optional<bool> payment_created_enabled{};
    std::optional<bool> payment_succeeded_enabled{};
    std::optional<bool> payment_failed_enabled{};
    std::optional<std::vector<IntentStatusValue>> payment_statuses_enabled{};
    std::optional<std::vector<RefundStatusValue>> refund_statuses_enabled{};
    std::optional<std::vector<PayoutStatusValue>> payout_statuses_enabled{};
    std::optional<std::vector<DisputeStatusValue>> dispute_statuses_enabled{};
    std::optional<std::vector<MandateStatusValue>> mandate_statuses_enabled{};
    std::optional<std::vector<InvoiceStatusValue>> invoice_statuses_enabled{};
};

class BusinessCollectLinkConfig
{
public:
    void set_config(BusinessGenericLinkConfig value)
    {
        config = std::move(value);
    }

    [[nodiscard]] const BusinessGenericLinkConfig& get_config() const noexcept
    {
        return config;
    }

    void set_enabled_payment_methods(std::vector<EnabledPaymentMethodValue> value)
    {
        enabled_payment_methods = std::move(value);
    }

    [[nodiscard]] const std::vector<EnabledPaymentMethodValue>&
    get_enabled_payment_methods() const noexcept
    {
        return enabled_payment_methods;
    }

    BusinessGenericLinkConfig config{};
    std::vector<EnabledPaymentMethodValue> enabled_payment_methods{};
};

class BusinessPayoutLinkConfig
{
public:
    void set_config(BusinessGenericLinkConfig value)
    {
        config = std::move(value);
    }

    [[nodiscard]] const BusinessGenericLinkConfig& get_config() const noexcept
    {
        return config;
    }

    void set_form_layout(std::optional<UIWidgetFormLayoutValue> value)
    {
        form_layout = std::move(value);
    }

    [[nodiscard]] const std::optional<UIWidgetFormLayoutValue>& get_form_layout() const noexcept
    {
        return form_layout;
    }

    void set_payout_test_mode(std::optional<bool> value)
    {
        payout_test_mode = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_payout_test_mode() const noexcept
    {
        return payout_test_mode;
    }

    BusinessGenericLinkConfig config{};
    std::optional<UIWidgetFormLayoutValue> form_layout{};
    std::optional<bool> payout_test_mode{};
};

class ExternalVaultConnectorDetails
{
public:
    void set_vault_connector_id(MerchantConnectorAccountIdValue value)
    {
        vault_connector_id = std::move(value);
    }

    [[nodiscard]] const MerchantConnectorAccountIdValue& get_vault_connector_id() const noexcept
    {
        return vault_connector_id;
    }

    void set_vault_sdk(std::optional<VaultSdkValue> value)
    {
        vault_sdk = std::move(value);
    }

    [[nodiscard]] const std::optional<VaultSdkValue>& get_vault_sdk() const noexcept
    {
        return vault_sdk;
    }

    void set_vault_token_selector(std::optional<std::vector<VaultTokenField>> value)
    {
        vault_token_selector = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<VaultTokenField>>&
    get_vault_token_selector() const noexcept
    {
        return vault_token_selector;
    }

    MerchantConnectorAccountIdValue vault_connector_id{};
    std::optional<VaultSdkValue> vault_sdk{};
    std::optional<std::vector<VaultTokenField>> vault_token_selector{};
};

class FrmPaymentMethod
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

    void set_payment_method_types(std::optional<std::vector<FrmPaymentMethodType>> value)
    {
        payment_method_types = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<FrmPaymentMethodType>>&
    get_payment_method_types() const noexcept
    {
        return payment_method_types;
    }

    void set_flow(std::optional<FrmPreferredFlowTypesValue> value)
    {
        flow = std::move(value);
    }

    [[nodiscard]] const std::optional<FrmPreferredFlowTypesValue>& get_flow() const noexcept
    {
        return flow;
    }

    std::optional<PaymentMethodValue> payment_method{};
    std::optional<std::vector<FrmPaymentMethodType>> payment_method_types{};
    std::optional<FrmPreferredFlowTypesValue> flow{};
};

class PaymentLinkConfigRequest
{
public:
    void set_theme(std::optional<std::string> value)
    {
        theme = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_theme() const noexcept
    {
        return theme;
    }

    void set_logo(std::optional<std::string> value)
    {
        logo = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_logo() const noexcept
    {
        return logo;
    }

    void set_seller_name(std::optional<std::string> value)
    {
        seller_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_seller_name() const noexcept
    {
        return seller_name;
    }

    void set_sdk_layout(std::optional<std::string> value)
    {
        sdk_layout = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_sdk_layout() const noexcept
    {
        return sdk_layout;
    }

    void set_display_sdk_only(std::optional<bool> value)
    {
        display_sdk_only = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_display_sdk_only() const noexcept
    {
        return display_sdk_only;
    }

    void set_enabled_saved_payment_method(std::optional<bool> value)
    {
        enabled_saved_payment_method = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_enabled_saved_payment_method() const noexcept
    {
        return enabled_saved_payment_method;
    }

    void set_hide_card_nickname_field(std::optional<bool> value)
    {
        hide_card_nickname_field = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_hide_card_nickname_field() const noexcept
    {
        return hide_card_nickname_field;
    }

    void set_show_card_form_by_default(std::optional<bool> value)
    {
        show_card_form_by_default = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_show_card_form_by_default() const noexcept
    {
        return show_card_form_by_default;
    }

    void set_transaction_details(std::optional<std::vector<PaymentLinkTransactionDetails>> value)
    {
        transaction_details = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<PaymentLinkTransactionDetails>>&
    get_transaction_details() const noexcept
    {
        return transaction_details;
    }

    void set_background_image(std::optional<PaymentLinkBackgroundImageConfig> value)
    {
        background_image = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkBackgroundImageConfig>&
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

    void set_payment_button_text(std::optional<std::string> value)
    {
        payment_button_text = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_payment_button_text() const noexcept
    {
        return payment_button_text;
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

    void set_skip_status_screen(std::optional<bool> value)
    {
        skip_status_screen = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_skip_status_screen() const noexcept
    {
        return skip_status_screen;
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

    void set_payment_link_ui_rules(
        std::optional<std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>
            value
    )
    {
        payment_link_ui_rules = std::move(value);
    }

    [[nodiscard]] const std::optional<
        std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>&
    get_payment_link_ui_rules() const noexcept
    {
        return payment_link_ui_rules;
    }

    void set_enable_button_only_on_form_ready(std::optional<bool> value)
    {
        enable_button_only_on_form_ready = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_enable_button_only_on_form_ready() const noexcept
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

    void set_redirect_delay_seconds(std::optional<std::uint32_t> value)
    {
        redirect_delay_seconds = std::move(value);
    }

    [[nodiscard]] const std::optional<std::uint32_t>& get_redirect_delay_seconds() const noexcept
    {
        return redirect_delay_seconds;
    }

    std::optional<std::string> theme{};
    std::optional<std::string> logo{};
    std::optional<std::string> seller_name{};
    std::optional<std::string> sdk_layout{};
    std::optional<bool> display_sdk_only{};
    std::optional<bool> enabled_saved_payment_method{};
    std::optional<bool> hide_card_nickname_field{};
    std::optional<bool> show_card_form_by_default{};
    std::optional<std::vector<PaymentLinkTransactionDetails>> transaction_details{};
    std::optional<PaymentLinkBackgroundImageConfig> background_image{};
    std::optional<PaymentLinkDetailsLayoutValue> details_layout{};
    std::optional<std::string> payment_button_text{};
    std::optional<std::string> custom_message_for_card_terms{};
    std::optional<PaymentMethodsConfigValue> custom_message_for_payment_method_types{};
    std::optional<std::string> payment_button_colour{};
    std::optional<bool> skip_status_screen{};
    std::optional<std::string> payment_button_text_colour{};
    std::optional<std::string> background_colour{};
    std::optional<std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>
        sdk_ui_rules{};
    std::optional<std::unordered_map<std::string, std::unordered_map<std::string, std::string>>>
        payment_link_ui_rules{};
    std::optional<bool> enable_button_only_on_form_ready{};
    std::optional<std::string> payment_form_header_text{};
    std::optional<PaymentLinkSdkLabelTypeValue> payment_form_label_type{};
    std::optional<PaymentLinkShowSdkTermsValue> show_card_terms{};
    std::optional<bool> is_setup_mandate_flow{};
    std::optional<std::string> color_icon_card_cvc_error{};
    std::optional<bool> show_merchant_name{};
    std::optional<std::string> payment_methods_separator_text{};
    std::optional<std::uint32_t> redirect_delay_seconds{};
};

class WalletBlockingConfig
{
public:
    void set_card_types(std::optional<std::vector<CardTypeValue>> value)
    {
        card_types = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<CardTypeValue>>& get_card_types() const noexcept
    {
        return card_types;
    }

    void set_apple_pay(std::optional<CardBlockingConfig> value)
    {
        apple_pay = std::move(value);
    }

    [[nodiscard]] const std::optional<CardBlockingConfig>& get_apple_pay() const noexcept
    {
        return apple_pay;
    }

    void set_google_pay(std::optional<CardBlockingConfig> value)
    {
        google_pay = std::move(value);
    }

    [[nodiscard]] const std::optional<CardBlockingConfig>& get_google_pay() const noexcept
    {
        return google_pay;
    }

    std::optional<std::vector<CardTypeValue>> card_types{};
    std::optional<CardBlockingConfig> apple_pay{};
    std::optional<CardBlockingConfig> google_pay{};
};

class BusinessPaymentLinkConfig
{
public:
    void set_domain_name(std::optional<std::string> value)
    {
        domain_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_domain_name() const noexcept
    {
        return domain_name;
    }

    void set_default_config(std::optional<PaymentLinkConfigRequest> value)
    {
        default_config = std::move(value);
    }

    [[nodiscard]] const std::optional<PaymentLinkConfigRequest>& get_default_config() const noexcept
    {
        return default_config;
    }

    void set_business_specific_configs(
        std::optional<std::unordered_map<std::string, PaymentLinkConfigRequest>> value
    )
    {
        business_specific_configs = std::move(value);
    }

    [[nodiscard]] const std::optional<std::unordered_map<std::string, PaymentLinkConfigRequest>>&
    get_business_specific_configs() const noexcept
    {
        return business_specific_configs;
    }

    void set_allowed_domains(std::optional<std::vector<std::string>> value)
    {
        allowed_domains = std::move(value);
    }

    [[nodiscard]] const std::optional<std::vector<std::string>>&
    get_allowed_domains() const noexcept
    {
        return allowed_domains;
    }

    void set_branding_visibility(std::optional<bool> value)
    {
        branding_visibility = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_branding_visibility() const noexcept
    {
        return branding_visibility;
    }

    std::optional<std::string> domain_name{};
    std::optional<PaymentLinkConfigRequest> default_config{};
    std::optional<std::unordered_map<std::string, PaymentLinkConfigRequest>>
        business_specific_configs{};
    std::optional<std::vector<std::string>> allowed_domains{};
    std::optional<bool> branding_visibility{};
};

class FrmConfigs
{
public:
    void set_gateway(std::optional<ConnectorValue> value)
    {
        gateway = std::move(value);
    }

    [[nodiscard]] const std::optional<ConnectorValue>& get_gateway() const noexcept
    {
        return gateway;
    }

    void set_payment_methods(std::vector<FrmPaymentMethod> value)
    {
        payment_methods = std::move(value);
    }

    [[nodiscard]] const std::vector<FrmPaymentMethod>& get_payment_methods() const noexcept
    {
        return payment_methods;
    }

    std::optional<ConnectorValue> gateway{};
    std::vector<FrmPaymentMethod> payment_methods{};
};

class PaymentMethodBlockingConfig
{
public:
    void set_card(std::optional<CardBlockingConfig> value)
    {
        card = std::move(value);
    }

    [[nodiscard]] const std::optional<CardBlockingConfig>& get_card() const noexcept
    {
        return card;
    }

    void set_wallet(std::optional<WalletBlockingConfig> value)
    {
        wallet = std::move(value);
    }

    [[nodiscard]] const std::optional<WalletBlockingConfig>& get_wallet() const noexcept
    {
        return wallet;
    }

    std::optional<CardBlockingConfig> card{};
    std::optional<WalletBlockingConfig> wallet{};
};

// ─── unified model ───
class Admin : public core::behavior::Query<Admin>
{
public:
    SecretSerdeValueValue value{};
    bool enabled{};
    std::string token_service_api_key{};
    std::string public_key{};
    std::string private_key{};
    std::string key_id{};
    std::string creds_identifier{};
    std::optional<std::string> encoded_data{};
    std::string merchant_secret{};
    std::optional<std::string> additional_secret{};
    std::uint32_t from{};
    std::string api_key{};
    uuids::uuid merchant_id{};
    std::uint16_t max_retry_count{};
    std::uint16_t billing_connector_retry_threshold{};
    std::uint16_t max_hybrid_cascading_retry_count{};
    std::uint16_t grace_period_days{};
    bool enable_partial_authorization{};
    std::uint16_t max_hard_decline_retries{};
    std::unordered_map<std::string, std::string> billing_account_reference{};
    bool kv_enabled{};
    std::size_t total_updated{};
    std::optional<SecretSerdeValueValue> position{};
    std::optional<bool> is_key_bold{};
    std::optional<bool> is_value_bold{};
    std::size_t total_transferred{};
    std::vector<AuthenticationConnectorsValue> authentication_connectors{};
    std::string three_ds_requestor_url{};
    std::optional<std::string> three_ds_requestor_app_url{};
    std::optional<std::string> domain_name{};
    std::vector<std::string> allowed_domains{};
    GenericLinkUiConfigValue ui_config{};
    std::optional<std::vector<CountryAlpha2Value>> issuing_country{};
    std::optional<std::vector<CardTypeValue>> card_types{};
    std::optional<std::vector<std::string>> card_subtypes{};
    std::optional<std::vector<std::string>> issuers{};
    std::optional<bool> block_if_bin_info_unavailable{};
    std::optional<std::vector<CardNetworkValue>> card_networks{};
    std::optional<std::vector<FundingSourceValue>> funding_sources{};
    std::optional<std::vector<CardSegmentTypeValue>> card_segment_types{};
    std::optional<bool> block_virtual_cards{};
    std::optional<bool> block_non_reloadable_prepaid_cards{};
    std::optional<bool> gambling_blocked{};
    CardTestingGuardStatus card_ip_blocking_status{};
    std::int32_t card_ip_blocking_threshold{};
    CardTestingGuardStatus guest_user_card_blocking_status{};
    std::int32_t guest_user_card_blocking_threshold{};
    CardTestingGuardStatus customer_id_blocking_status{};
    std::int32_t customer_id_blocking_threshold{};
    std::int32_t card_testing_guard_expiry{};
    std::optional<CardTestingGuardStatus> guest_ip_blocking_status{};
    std::optional<std::int32_t> guest_ip_blocking_threshold{};
    std::optional<SecretSerdeValueValue> apple_pay_combined{};
    std::optional<SecretSerdeValueValue> apple_pay{};
    std::optional<SecretSerdeValueValue> amazon_pay{};
    std::optional<SecretSerdeValueValue> samsung_pay{};
    std::optional<SecretSerdeValueValue> paze{};
    std::optional<SecretSerdeValueValue> google_pay{};
    TtlForExtendedCardInfo ttl_in_secs{};
    std::optional<PaymentMethodTypeValue> payment_method_type{};
    std::optional<FrmPreferredFlowTypesValue> flow{};
    FrmActionValue action{};
    SecretSerdeValueValue connector_name{};
    std::vector<PaymentMethodsEnabledValue> payment_methods_enabled{};
    uuids::uuid organization_id{};
    std::optional<ConnectorValue> compatible_connector{};
    std::optional<SecretSerdeValueValue> data{};
    std::optional<RevenueRecoveryMetadata> revenue_recovery{};
    MerchantConnectorAccountIdValue merchant_connector_id{};
    std::optional<SecretSerdeValueValue> connector_account_details{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::optional<std::string> connector_label{};
    ConnectorTypeValue connector_type{};
    std::optional<std::string> primary_contact_person{};
    std::optional<std::string> primary_phone{};
    std::optional<EmailValue> primary_email{};
    std::optional<std::string> secondary_contact_person{};
    std::optional<std::string> secondary_phone{};
    std::optional<EmailValue> secondary_email{};
    std::optional<std::string> website{};
    std::optional<std::string> about_business{};
    std::optional<AddressDetailsValue> address{};
    std::optional<std::string> merchant_tax_registration_id{};
    std::optional<std::string> merchant_vat_registration_id{};
    UrlValue url{};
    std::optional<ElementSizeValue> size{};
    std::string key{};
    std::optional<TransactionDetailsUiConfiguration> ui_configuration{};
    std::optional<PaymentMethodValue> payment_method{};
    std::vector<RequestPaymentMethodTypesValue> payment_method_types{};
    CountryAlpha2Value country{};
    std::string business{};
    std::optional<MerchantConnectorAccountIdValue> surcharge_connector_id{};
    VaultTokenTypeValue token_type{};
    std::optional<std::string> webhook_version{};
    std::optional<std::string> webhook_username{};
    std::optional<std::string> webhook_password{};
    std::optional<std::string> webhook_url{};
    std::optional<bool> payment_created_enabled{};
    std::optional<bool> payment_succeeded_enabled{};
    std::optional<bool> payment_failed_enabled{};
    std::optional<std::vector<IntentStatusValue>> payment_statuses_enabled{};
    std::optional<std::vector<RefundStatusValue>> refund_statuses_enabled{};
    std::optional<std::vector<PayoutStatusValue>> payout_statuses_enabled{};
    std::optional<std::vector<DisputeStatusValue>> dispute_statuses_enabled{};
    std::optional<std::vector<MandateStatusValue>> mandate_statuses_enabled{};
    std::optional<std::vector<InvoiceStatusValue>> invoice_statuses_enabled{};
    BusinessGenericLinkConfig config{};
    std::vector<EnabledPaymentMethodValue> enabled_payment_methods{};
    std::optional<UIWidgetFormLayoutValue> form_layout{};
    std::optional<bool> payout_test_mode{};
    MerchantConnectorAccountIdValue vault_connector_id{};
    std::optional<VaultSdkValue> vault_sdk{};
    std::optional<std::vector<VaultTokenField>> vault_token_selector{};
    SecretSerdeValueValue merchant_name{};
    std::optional<SecretSerdeValueValue> merchant_details{};
    std::optional<MerchantProductTypeValue> product_type{};
    std::optional<std::string> theme{};
    std::optional<std::string> logo{};
    std::optional<std::string> seller_name{};
    std::optional<std::string> sdk_layout{};
    std::optional<bool> display_sdk_only{};
    std::optional<bool> enabled_saved_payment_method{};
    std::optional<bool> hide_card_nickname_field{};
    std::optional<bool> show_card_form_by_default{};
    std::optional<std::vector<PaymentLinkTransactionDetails>> transaction_details{};
    std::optional<PaymentLinkBackgroundImageConfig> background_image{};
    std::optional<PaymentLinkDetailsLayoutValue> details_layout{};
    std::optional<bool> branding_visibility{};
    std::optional<std::string> payment_button_text{};
    std::optional<std::string> custom_message_for_card_terms{};
    std::optional<PaymentMethodsConfigValue> custom_message_for_payment_method_types{};
    std::optional<std::string> payment_button_colour{};
    std::optional<bool> skip_status_screen{};
    std::optional<std::string> payment_button_text_colour{};
    std::optional<std::string> background_colour{};
    std::optional<bool> enable_button_only_on_form_ready{};
    std::optional<std::string> payment_form_header_text{};
    std::optional<PaymentLinkSdkLabelTypeValue> payment_form_label_type{};
    std::optional<PaymentLinkShowSdkTermsValue> show_card_terms{};
    std::optional<bool> is_setup_mandate_flow{};
    std::optional<std::string> color_icon_card_cvc_error{};
    std::optional<bool> show_merchant_name{};
    std::optional<std::string> payment_methods_separator_text{};
    std::optional<std::uint32_t> redirect_delay_seconds{};
    std::optional<PaymentLinkConfigRequest> default_config{};
    std::optional<ConnectorValue> gateway{};
    std::vector<FrmPaymentMethod> payment_methods{};
    std::optional<SecretSerdeValueValue> return_url{};
    std::optional<SecretSerdeValueValue> webhook_details{};
    std::optional<serde::Value> routing_algorithm{};
    std::optional<serde::Value> payout_routing_algorithm{};
    std::optional<bool> sub_merchants_enabled{};
    std::optional<MerchantIdValue> parent_merchant_id{};
    std::optional<bool> enable_payment_response_hash{};
    std::optional<std::string> payment_response_hash_key{};
    std::optional<bool> redirect_to_merchant_with_http_post{};
    std::optional<std::string> publishable_key{};
    std::optional<std::string> locker_id{};
    std::vector<PrimaryBusinessDetails> primary_business_details{};
    std::optional<serde::Value> frm_routing_algorithm{};
    std::optional<BusinessCollectLinkConfig> pm_collect_link_config{};
    std::optional<MerchantAccountTypeValue> merchant_account_type{};
    std::optional<NetworkTokeizationProviderCredentials> network_tokenization_credentials{};
    bool is_recon_enabled{};
    std::optional<ProfileIdValue> default_profile{};
    ReconStatusValue recon_status{};
    std::optional<OfferEngineMerchantConfig> offer_engine_config{};
    std::optional<CardBlockingConfig> card{};
    std::optional<WalletBlockingConfig> wallet{};
    ProfileIdValue profile_id{};
    std::optional<MerchantConnectorWebhookDetails> connector_webhook_details{};
    std::optional<bool> disabled{};
    std::optional<std::vector<FrmConfigs>> frm_configs{};
    std::optional<SecretSerdeValueValue> pm_auth_config{};
    std::optional<ConnectorStatusValue> status{};
    std::optional<AdditionalMerchantData> additional_merchant_data{};
    std::optional<ConnectorWalletDetails> connector_wallets_details{};
    std::optional<MerchantConnectorAccountFeatureMetadata> feature_metadata{};
    std::optional<bool> test_mode{};
    std::optional<CountryAlpha2Value> business_country{};
    std::optional<std::string> business_label{};
    std::optional<std::string> business_sub_label{};
    std::optional<std::vector<std::string>> applepay_verified_domains{};
    std::optional<std::string> profile_name{};
    std::optional<SecretSerdeValueValue> intent_fulfillment_time{};
    std::optional<SecretSerdeValueValue> session_expiry{};
    std::optional<BusinessPaymentLinkConfig> payment_link_config{};
    std::optional<AuthenticationConnectorDetails> authentication_connector_details{};
    std::optional<bool> use_billing_as_payment_method_billing{};
    std::optional<bool> collect_shipping_details_from_wallet_connector{};
    std::optional<bool> collect_billing_details_from_wallet_connector{};
    std::optional<bool> always_collect_shipping_details_from_wallet_connector{};
    std::optional<bool> always_collect_billing_details_from_wallet_connector{};
    std::optional<bool> is_connector_agnostic_mit_enabled{};
    std::optional<BusinessPayoutLinkConfig> payout_link_config{};
    std::optional<MerchantConnectorAccountIdValue> tax_connector_id{};
    std::optional<bool> is_tax_connector_enabled{};
    std::optional<bool> is_network_tokenization_enabled{};
    std::optional<bool> is_auto_retries_enabled{};
    std::optional<SecretSerdeValueValue> max_auto_retries_enabled{};
    std::optional<AlwaysRequestExtendedAuthorizationValue> always_request_extended_authorization{};
    std::optional<bool> is_click_to_pay_enabled{};
    std::optional<AuthenticationConnectorAccountMapValue> authentication_product_ids{};
    std::optional<CardTestingGuardConfig> card_testing_guard_config{};
    std::optional<bool> is_clear_pan_retries_enabled{};
    std::optional<bool> force_3ds_challenge{};
    std::optional<bool> is_debit_routing_enabled{};
    std::optional<CountryAlpha2Value> merchant_business_country{};
    std::optional<bool> is_iframe_redirection_enabled{};
    std::optional<bool> is_pre_network_tokenization_enabled{};
    std::optional<MerchantCategoryCodeValue> merchant_category_code{};
    std::optional<MerchantCountryCodeValue> merchant_country_code{};
    std::optional<DisputePollingIntervalInHoursValue> dispute_polling_interval{};
    std::optional<bool> is_manual_retry_enabled{};
    std::optional<bool> auto_fallback_capture_method{};
    std::optional<AlwaysEnableOvercaptureBoolValue> always_enable_overcapture{};
    std::optional<ExternalVaultEnabledValue> is_external_vault_enabled{};
    std::optional<ExternalVaultConnectorDetails> external_vault_connector_details{};
    std::optional<MerchantConnectorAccountIdValue> billing_processor_id{};
    std::optional<SurchargeConnectorDetails> surcharge_connector_details{};
    std::optional<bool> is_l2_l3_enabled{};
    std::optional<PaymentMethodBlockingConfig> payment_method_blocking{};
    std::optional<ExtendedCardInfoConfig> extended_card_info_config{};
    std::optional<MaskedHeaders> outgoing_webhook_custom_http_headers{};
    std::optional<std::vector<ProfileAcquirerResponseValue>> acquirer_configs{};
    std::optional<ProfileAcquirerConfigsResponseValue> acquirer_config_bucket{};
    std::optional<serde::Value> dynamic_routing_algorithm{};

    std::int64_t count{};
    std::int64_t total_count{};
    std::optional<bool> has_more{};
    uuids::uuid customer_id{};
    uuids::uuid merchant_reference_id{};
    std::optional<std::string> connector{};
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
    std::optional<std::string> email{};
    std::optional<std::string> name{};
    std::optional<std::string> phone{};
    std::optional<std::string> phone_country_code{};
    std::optional<std::string> billing{};
    std::optional<std::string> shipping{};
    std::optional<std::string> payment_method_data{};
    std::optional<std::string> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> client_secret{};
    uuids::uuid authentication_id{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Admin>::audit_metadata(),
            core::behavior::Query<Admin>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"value", &Admin::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"enabled", &Admin::enabled, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "token_service_api_key",
                    &Admin::token_service_api_key,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"public_key", &Admin::public_key, serde::FieldOptions{}>{},
                serde::FieldMeta<"private_key", &Admin::private_key, serde::FieldOptions{}>{},
                serde::FieldMeta<"key_id", &Admin::key_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "creds_identifier",
                    &Admin::creds_identifier,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"encoded_data", &Admin::encoded_data, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"merchant_secret", &Admin::merchant_secret, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "additional_secret",
                    &Admin::additional_secret,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"from", &Admin::from, serde::FieldOptions{}>{},
                serde::FieldMeta<"api_key", &Admin::api_key, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &Admin::merchant_id, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"max_retry_count", &Admin::max_retry_count, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_connector_retry_threshold",
                    &Admin::billing_connector_retry_threshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "max_hybrid_cascading_retry_count",
                    &Admin::max_hybrid_cascading_retry_count,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "grace_period_days",
                    &Admin::grace_period_days,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enable_partial_authorization",
                    &Admin::enable_partial_authorization,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "max_hard_decline_retries",
                    &Admin::max_hard_decline_retries,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_account_reference",
                    &Admin::billing_account_reference,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"kv_enabled", &Admin::kv_enabled, serde::FieldOptions{}>{},
                serde::FieldMeta<"total_updated", &Admin::total_updated, serde::FieldOptions{}>{},
                serde::FieldMeta<"position", &Admin::position, serde::FieldOptions{}>{},
                serde::FieldMeta<"is_key_bold", &Admin::is_key_bold, serde::FieldOptions{}>{},
                serde::FieldMeta<"is_value_bold", &Admin::is_value_bold, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_transferred",
                    &Admin::total_transferred,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_connectors",
                    &Admin::authentication_connectors,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_requestor_url",
                    &Admin::three_ds_requestor_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "three_ds_requestor_app_url",
                    &Admin::three_ds_requestor_app_url,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"domain_name", &Admin::domain_name, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"allowed_domains", &Admin::allowed_domains, serde::FieldOptions{}>{},
                serde::FieldMeta<"ui_config", &Admin::ui_config, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"issuing_country", &Admin::issuing_country, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_types", &Admin::card_types, serde::FieldOptions{}>{},
                serde::FieldMeta<"card_subtypes", &Admin::card_subtypes, serde::FieldOptions{}>{},
                serde::FieldMeta<"issuers", &Admin::issuers, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "block_if_bin_info_unavailable",
                    &Admin::block_if_bin_info_unavailable,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card_networks", &Admin::card_networks, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"funding_sources", &Admin::funding_sources, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_segment_types",
                    &Admin::card_segment_types,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "block_virtual_cards",
                    &Admin::block_virtual_cards,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "block_non_reloadable_prepaid_cards",
                    &Admin::block_non_reloadable_prepaid_cards,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "gambling_blocked",
                    &Admin::gambling_blocked,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_ip_blocking_status",
                    &Admin::card_ip_blocking_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_ip_blocking_threshold",
                    &Admin::card_ip_blocking_threshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "guest_user_card_blocking_status",
                    &Admin::guest_user_card_blocking_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "guest_user_card_blocking_threshold",
                    &Admin::guest_user_card_blocking_threshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_id_blocking_status",
                    &Admin::customer_id_blocking_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "customer_id_blocking_threshold",
                    &Admin::customer_id_blocking_threshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_testing_guard_expiry",
                    &Admin::card_testing_guard_expiry,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "guest_ip_blocking_status",
                    &Admin::guest_ip_blocking_status,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "guest_ip_blocking_threshold",
                    &Admin::guest_ip_blocking_threshold,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "apple_pay_combined",
                    &Admin::apple_pay_combined,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"apple_pay", &Admin::apple_pay, serde::FieldOptions{}>{},
                serde::FieldMeta<"amazon_pay", &Admin::amazon_pay, serde::FieldOptions{}>{},
                serde::FieldMeta<"samsung_pay", &Admin::samsung_pay, serde::FieldOptions{}>{},
                serde::FieldMeta<"paze", &Admin::paze, serde::FieldOptions{}>{},
                serde::FieldMeta<"google_pay", &Admin::google_pay, serde::FieldOptions{}>{},
                serde::FieldMeta<"ttl_in_secs", &Admin::ttl_in_secs, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Admin::payment_method_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"flow", &Admin::flow, serde::FieldOptions{}>{},
                serde::FieldMeta<"action", &Admin::action, serde::FieldOptions{}>{},
                serde::FieldMeta<"connector_name", &Admin::connector_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_methods_enabled",
                    &Admin::payment_methods_enabled,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"organization_id", &Admin::organization_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "compatible_connector",
                    &Admin::compatible_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"data", &Admin::data, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "revenue_recovery",
                    &Admin::revenue_recovery,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Admin::merchant_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_account_details",
                    &Admin::connector_account_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"metadata", &Admin::metadata, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"connector_label", &Admin::connector_label, serde::FieldOptions{}>{},
                serde::FieldMeta<"connector_type", &Admin::connector_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "primary_contact_person",
                    &Admin::primary_contact_person,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"primary_phone", &Admin::primary_phone, serde::FieldOptions{}>{},
                serde::FieldMeta<"primary_email", &Admin::primary_email, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "secondary_contact_person",
                    &Admin::secondary_contact_person,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"secondary_phone", &Admin::secondary_phone, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"secondary_email", &Admin::secondary_email, serde::FieldOptions{}>{},
                serde::FieldMeta<"website", &Admin::website, serde::FieldOptions{}>{},
                serde::FieldMeta<"about_business", &Admin::about_business, serde::FieldOptions{}>{},
                serde::FieldMeta<"address", &Admin::address, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_tax_registration_id",
                    &Admin::merchant_tax_registration_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_vat_registration_id",
                    &Admin::merchant_vat_registration_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"url", &Admin::url, serde::FieldOptions{}>{},
                serde::FieldMeta<"size", &Admin::size, serde::FieldOptions{}>{},
                serde::FieldMeta<"key", &Admin::key, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "ui_configuration",
                    &Admin::ui_configuration,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"payment_method", &Admin::payment_method, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_types",
                    &Admin::payment_method_types,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"country", &Admin::country, serde::FieldOptions{}>{},
                serde::FieldMeta<"business", &Admin::business, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge_connector_id",
                    &Admin::surcharge_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"token_type", &Admin::token_type, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"webhook_version", &Admin::webhook_version, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "webhook_username",
                    &Admin::webhook_username,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "webhook_password",
                    &Admin::webhook_password,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"webhook_url", &Admin::webhook_url, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_created_enabled",
                    &Admin::payment_created_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_succeeded_enabled",
                    &Admin::payment_succeeded_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_failed_enabled",
                    &Admin::payment_failed_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_statuses_enabled",
                    &Admin::payment_statuses_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "refund_statuses_enabled",
                    &Admin::refund_statuses_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_statuses_enabled",
                    &Admin::payout_statuses_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "dispute_statuses_enabled",
                    &Admin::dispute_statuses_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "mandate_statuses_enabled",
                    &Admin::mandate_statuses_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "invoice_statuses_enabled",
                    &Admin::invoice_statuses_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"config", &Admin::config, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enabled_payment_methods",
                    &Admin::enabled_payment_methods,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"form_layout", &Admin::form_layout, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_test_mode",
                    &Admin::payout_test_mode,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "vault_connector_id",
                    &Admin::vault_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"vault_sdk", &Admin::vault_sdk, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "vault_token_selector",
                    &Admin::vault_token_selector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_name", &Admin::merchant_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_details",
                    &Admin::merchant_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"product_type", &Admin::product_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"theme", &Admin::theme, serde::FieldOptions{}>{},
                serde::FieldMeta<"logo", &Admin::logo, serde::FieldOptions{}>{},
                serde::FieldMeta<"seller_name", &Admin::seller_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"sdk_layout", &Admin::sdk_layout, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "display_sdk_only",
                    &Admin::display_sdk_only,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enabled_saved_payment_method",
                    &Admin::enabled_saved_payment_method,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "hide_card_nickname_field",
                    &Admin::hide_card_nickname_field,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "show_card_form_by_default",
                    &Admin::show_card_form_by_default,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "transaction_details",
                    &Admin::transaction_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "background_image",
                    &Admin::background_image,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"details_layout", &Admin::details_layout, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "branding_visibility",
                    &Admin::branding_visibility,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_button_text",
                    &Admin::payment_button_text,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "custom_message_for_card_terms",
                    &Admin::custom_message_for_card_terms,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "custom_message_for_payment_method_types",
                    &Admin::custom_message_for_payment_method_types,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_button_colour",
                    &Admin::payment_button_colour,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "skip_status_screen",
                    &Admin::skip_status_screen,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_button_text_colour",
                    &Admin::payment_button_text_colour,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "background_colour",
                    &Admin::background_colour,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enable_button_only_on_form_ready",
                    &Admin::enable_button_only_on_form_ready,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_form_header_text",
                    &Admin::payment_form_header_text,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_form_label_type",
                    &Admin::payment_form_label_type,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"show_card_terms", &Admin::show_card_terms, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_setup_mandate_flow",
                    &Admin::is_setup_mandate_flow,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "color_icon_card_cvc_error",
                    &Admin::color_icon_card_cvc_error,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "show_merchant_name",
                    &Admin::show_merchant_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_methods_separator_text",
                    &Admin::payment_methods_separator_text,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "redirect_delay_seconds",
                    &Admin::redirect_delay_seconds,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"default_config", &Admin::default_config, serde::FieldOptions{}>{},
                serde::FieldMeta<"gateway", &Admin::gateway, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"payment_methods", &Admin::payment_methods, serde::FieldOptions{}>{},
                serde::FieldMeta<"return_url", &Admin::return_url, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"webhook_details", &Admin::webhook_details, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "routing_algorithm",
                    &Admin::routing_algorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_routing_algorithm",
                    &Admin::payout_routing_algorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "sub_merchants_enabled",
                    &Admin::sub_merchants_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "parent_merchant_id",
                    &Admin::parent_merchant_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "enable_payment_response_hash",
                    &Admin::enable_payment_response_hash,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_response_hash_key",
                    &Admin::payment_response_hash_key,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "redirect_to_merchant_with_http_post",
                    &Admin::redirect_to_merchant_with_http_post,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"publishable_key", &Admin::publishable_key, serde::FieldOptions{}>{},
                serde::FieldMeta<"locker_id", &Admin::locker_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "primary_business_details",
                    &Admin::primary_business_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "frm_routing_algorithm",
                    &Admin::frm_routing_algorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "pm_collect_link_config",
                    &Admin::pm_collect_link_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_account_type",
                    &Admin::merchant_account_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "network_tokenization_credentials",
                    &Admin::network_tokenization_credentials,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_recon_enabled",
                    &Admin::is_recon_enabled,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"default_profile", &Admin::default_profile, serde::FieldOptions{}>{},
                serde::FieldMeta<"recon_status", &Admin::recon_status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "offer_engine_config",
                    &Admin::offer_engine_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"card", &Admin::card, serde::FieldOptions{}>{},
                serde::FieldMeta<"wallet", &Admin::wallet, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &Admin::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_webhook_details",
                    &Admin::connector_webhook_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"disabled", &Admin::disabled, serde::FieldOptions{}>{},
                serde::FieldMeta<"frm_configs", &Admin::frm_configs, serde::FieldOptions{}>{},
                serde::FieldMeta<"pm_auth_config", &Admin::pm_auth_config, serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &Admin::status, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "additional_merchant_data",
                    &Admin::additional_merchant_data,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "connector_wallets_details",
                    &Admin::connector_wallets_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "feature_metadata",
                    &Admin::feature_metadata,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"test_mode", &Admin::test_mode, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_country",
                    &Admin::business_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"business_label", &Admin::business_label, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "business_sub_label",
                    &Admin::business_sub_label,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "applepay_verified_domains",
                    &Admin::applepay_verified_domains,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_name", &Admin::profile_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "intent_fulfillment_time",
                    &Admin::intent_fulfillment_time,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"session_expiry", &Admin::session_expiry, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_link_config",
                    &Admin::payment_link_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_connector_details",
                    &Admin::authentication_connector_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "use_billing_as_payment_method_billing",
                    &Admin::use_billing_as_payment_method_billing,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "collect_shipping_details_from_wallet_connector",
                    &Admin::collect_shipping_details_from_wallet_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "collect_billing_details_from_wallet_connector",
                    &Admin::collect_billing_details_from_wallet_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "always_collect_shipping_details_from_wallet_connector",
                    &Admin::always_collect_shipping_details_from_wallet_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "always_collect_billing_details_from_wallet_connector",
                    &Admin::always_collect_billing_details_from_wallet_connector,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_connector_agnostic_mit_enabled",
                    &Admin::is_connector_agnostic_mit_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payout_link_config",
                    &Admin::payout_link_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "tax_connector_id",
                    &Admin::tax_connector_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_tax_connector_enabled",
                    &Admin::is_tax_connector_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_network_tokenization_enabled",
                    &Admin::is_network_tokenization_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_auto_retries_enabled",
                    &Admin::is_auto_retries_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "max_auto_retries_enabled",
                    &Admin::max_auto_retries_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "always_request_extended_authorization",
                    &Admin::always_request_extended_authorization,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_click_to_pay_enabled",
                    &Admin::is_click_to_pay_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authentication_product_ids",
                    &Admin::authentication_product_ids,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "card_testing_guard_config",
                    &Admin::card_testing_guard_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_clear_pan_retries_enabled",
                    &Admin::is_clear_pan_retries_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "force_3ds_challenge",
                    &Admin::force_3ds_challenge,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_debit_routing_enabled",
                    &Admin::is_debit_routing_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_business_country",
                    &Admin::merchant_business_country,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_iframe_redirection_enabled",
                    &Admin::is_iframe_redirection_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_pre_network_tokenization_enabled",
                    &Admin::is_pre_network_tokenization_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_category_code",
                    &Admin::merchant_category_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_country_code",
                    &Admin::merchant_country_code,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "dispute_polling_interval",
                    &Admin::dispute_polling_interval,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_manual_retry_enabled",
                    &Admin::is_manual_retry_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "auto_fallback_capture_method",
                    &Admin::auto_fallback_capture_method,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "always_enable_overcapture",
                    &Admin::always_enable_overcapture,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_external_vault_enabled",
                    &Admin::is_external_vault_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "external_vault_connector_details",
                    &Admin::external_vault_connector_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "billing_processor_id",
                    &Admin::billing_processor_id,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "surcharge_connector_details",
                    &Admin::surcharge_connector_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_l2_l3_enabled",
                    &Admin::is_l2_l3_enabled,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "payment_method_blocking",
                    &Admin::payment_method_blocking,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "extended_card_info_config",
                    &Admin::extended_card_info_config,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "outgoing_webhook_custom_http_headers",
                    &Admin::outgoing_webhook_custom_http_headers,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_configs",
                    &Admin::acquirer_configs,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "acquirer_config_bucket",
                    &Admin::acquirer_config_bucket,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "dynamic_routing_algorithm",
                    &Admin::dynamic_routing_algorithm,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "count",
                    &Admin::count,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 231}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Admin::total_count,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 232}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Admin::has_more,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 233}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Admin::customer_id,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 234}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Admin::merchant_reference_id,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 235}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Admin::connector,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 236}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Admin::attempt_id,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 237}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Admin::connector_transaction_id,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 238}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Admin::connector_refund_id,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 239}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Admin::amount,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 240}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Admin::net_amount,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 241}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Admin::currency,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 242}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Admin::surcharge_refund_amount,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 243}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Admin::error_code,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 244}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Admin::error_message,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 245}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Admin::unified_code,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 246}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Admin::unified_message,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 247}>()>{},
                serde::FieldMeta<
                    "email",
                    &Admin::email,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 248}>()>{},
                serde::FieldMeta<
                    "name",
                    &Admin::name,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 249}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Admin::phone,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 250}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Admin::phone_country_code,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 251}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Admin::billing,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 252}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Admin::shipping,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 253}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Admin::payment_method_data,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 254}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Admin::card_network,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 255}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Admin::card_type,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 256}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Admin::client_secret,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{serde::WireView::get, 257}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Admin::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 258}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "address_details_value";
    }
};

} // namespace app::dto::admin

// Wire shape for the single-string wrapper DTOs must stay scalar. Without these
// FieldConverter specializations the generic ISerializable converter reflects the
// sole `value` field as a nested object, so plain strings from the Control Center
// fail with "Could not cast the underlying value to an rfl::Generic::Object".
#define OMNI_ADMIN_STRING_WRAPPER_CONVERTER(Type)                                                  \
    template<>                                                                                     \
    struct serde::FieldConverter<app::dto::admin::Type>                                            \
    {                                                                                              \
        using rfl_type = std::string;                                                              \
        static rfl_type to_rfl(const app::dto::admin::Type& v)                                     \
        {                                                                                          \
            return v.get_value();                                                                  \
        }                                                                                          \
        static app::dto::admin::Type from_rfl(const rfl_type& v)                                   \
        {                                                                                          \
            app::dto::admin::Type out;                                                             \
            out.set_value(v);                                                                      \
            return out;                                                                            \
        }                                                                                          \
        static simdjson::error_code                                                                \
        from_simdjson(simdjson::ondemand::value& j, app::dto::admin::Type& out)                    \
        {                                                                                          \
            std::string_view s;                                                                    \
            if (auto ec = j.get_string().get(s); ec) {                                             \
                return ec;                                                                         \
            }                                                                                      \
            out.set_value(std::string{s});                                                         \
            return simdjson::SUCCESS;                                                              \
        }                                                                                          \
        static std::expected<app::dto::admin::Type, std::string>                                   \
        from_toml(const toml::table& table, std::string_view name)                                 \
        {                                                                                          \
            auto v = table[name].value<std::string>();                                             \
            if (!v) {                                                                              \
                return std::unexpected{std::format("missing field '{}'", name)};                   \
            }                                                                                      \
            app::dto::admin::Type out;                                                             \
            out.set_value(*v);                                                                     \
            return out;                                                                            \
        }                                                                                          \
    };

OMNI_ADMIN_STRING_WRAPPER_CONVERTER(MerchantIdValue)
OMNI_ADMIN_STRING_WRAPPER_CONVERTER(OrganizationIdValue)
OMNI_ADMIN_STRING_WRAPPER_CONVERTER(ProfileIdValue)
OMNI_ADMIN_STRING_WRAPPER_CONVERTER(UrlValue)

#undef OMNI_ADMIN_STRING_WRAPPER_CONVERTER
