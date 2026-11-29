module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:enums;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::enums {

enum class BillingConnectors
{
    Chargebee,
    Recurly,
    Stripebilling,
    Custombilling,
    DummyBillingConnector,
};

enum class FieldType
{
    UserCardNumber,
    UserGiftCardNumber,
    UserCardExpiryMonth,
    UserCardExpiryYear,
    UserCardCvc,
    UserGiftCardPin,
    UserCardNetwork,
    UserFullName,
    UserEmailAddress,
    UserPhoneNumber,
    UserPhoneNumberCountryCode,
    UserCountry,
    UserCurrency,
    UserCryptoCurrencyNetwork,
    UserBillingName,
    UserAddressLine1,
    UserAddressLine2,
    UserAddressCity,
    UserAddressPincode,
    UserAddressState,
    UserAddressCountry,
    UserShippingName,
    UserShippingAddressLine1,
    UserShippingAddressLine2,
    UserShippingAddressCity,
    UserShippingAddressPincode,
    UserShippingAddressState,
    UserShippingAddressCountry,
    UserDocumentType,
    UserSocialSecurityNumber,
    UserBlikCode,
    UserBank,
    UserBankOptions,
    UserBankAccountNumber,
    UserSourceBankAccountId,
    UserDestinationBankAccountId,
    Text,
    DropDown,
    UserDateOfBirth,
    UserVpaId,
    LanguagePreference,
    UserPixKey,
    UserCpf,
    UserCnpj,
    UserIban,
    UserBsbNumber,
    UserBankSortCode,
    UserBankRoutingNumber,
    UserBankType,
    UserBankAccountHolderName,
    UserMsisdn,
    UserClientIdentifier,
    OrderDetailsProductName,
    UserBranchCode,
    UserBankIdentifier,
    UserPixAccountNumber,
};

enum class FrmAction
{
    CancelTxn,
    AutoRefund,
    ManualReview,
};

enum class FrmConnectors
{
    Signifyd,
    Riskified,
    Cybersourcedecisionmanager,
    SanlamPayshield,
    Nsure,
};

enum class FrmPreferredFlowTypes
{
    Pre,
    Post,
};

enum class ManualUpdateIntentStatus
{
    Succeeded,
    Failed,
    PartiallyCaptured,
    RequiresCapture,
    PartiallyAuthorizedAndRequiresCapture,
    PartiallyCapturedAndCapturable,
};

enum class PayoutConnectors
{
    Adyen,
    Adyenplatform,
    Checkout,
    Cybersource,
    Deutschebank,
    Ebanx,
    Gigadat,
    GotymeSanlam,
    Loonio,
    Mifinity,
    Nomupay,
    Nuvei,
    Payone,
    Paypal,
    Stripe,
    Truelayer,
    Trustly,
    Wise,
    Worldpay,
    Worldpayxml,
    Envoy,
    Itaubank,
    Santander,
};

enum class PmAuthConnectors
{
    Plaid,
};

enum class ReconPermissionScope
{
    Read,
    Write,
};

enum class RetryAction
{
    ManualRetry,
    Requeue,
};

enum class RoutingAlgorithm
{
    RoundRobin,
    MaxConversion,
    MinCost,
    Custom,
};

enum class SetOrUnset
{
    Set,
    Unset,
};

enum class SurchargeConnectors
{
    Interpayments,
};

enum class TaxConnectors
{
    Taxjar,
};

enum class TokenStatus
{
    Active,
    Inactive,
    Suspended,
    Expired,
    Deleted,
};

enum class UpdateActiveAttempt
{
    Set,
    Unset,
    NoAction,
};

enum class VaultConnectors
{
    Vgs,
    HyperswitchVault,
    Tokenex,
};

class Enums : public core::behavior::Query<Enums>
{
public:
    std::string code{};
    std::string message{};

    std::vector<serde::Value> data{};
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
    std::optional<std::string> error_code{};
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
    std::optional<std::string> card_network{};
    std::optional<std::string> card_type{};
    std::optional<std::string> client_secret{};
    std::optional<std::string> return_url{};
    uuids::uuid authentication_id{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Enums>::audit_metadata(),
            core::behavior::Query<Enums>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"code", &Enums::code, serde::FieldOptions{}>{},
                serde::FieldMeta<"message", &Enums::message, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Enums::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 2}>()>{},
                serde::FieldMeta<
                    "count",
                    &Enums::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 3}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Enums::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 4}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Enums::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 5}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Enums::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 6}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Enums::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 7}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Enums::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 8}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Enums::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Enums::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Enums::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Enums::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Enums::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Enums::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Enums::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Enums::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Enums::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Enums::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Enums::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Enums::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Enums::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Enums::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Enums::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "email",
                    &Enums::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "name",
                    &Enums::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Enums::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Enums::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "address",
                    &Enums::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Enums::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Enums::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Enums::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Enums::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Enums::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Enums::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Enums::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Enums::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Enums::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Enums::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "unresolved_response_reason";
    }
};

} // namespace app::dto::enums
