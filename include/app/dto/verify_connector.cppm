module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:verify_connector;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::verify_connector {

// ─── helper enums / wire table retained from the original DTO ───
enum class Connector
{
    stripe,
    paypal,
    aci,
    adyen,
    adyenplatform,
    affirm,
    airwallex,
    amazonpay,
    archipel,
    authorizedotnet,
    bambora,
    bamboraapac,
    bankofamerica,
    barclaycard,
    betterpayment,
    billwerk,
    bitpay,
    bluesnap,
    blackhawknetwork,
    calida,
    boku,
    braintree,
    breadpay,
    cardinal,
    cashtocode,
    celero,
    chargebee,
    checkbook,
    checkout,
    citigate,
    coinbase,
    coingate,
    custombilling,
    cryptopay,
    ctp_mastercard,
    ctp_visa,
    cybersource,
    cybersourcedecisionmanager,
    d24,
    datatrans,
    deutschebank,
    digitalvirgo,
    dlocal,
    dwolla,
    ebanx,
    ecommpay,
    envoy,
    elavon,
    etisalat,
    elavon_pg,
    facilitapay,
    finix,
    fiserv,
    fiservemea,
    fiservcommercehub,
    fiuu,
    flexiti,
    forte,
    getnet,
    gigadat,
    givepayments,
    globalpay,
    globalpayments_heartland,
    globalpayments_realex,
    globepay,
    gocardless,
    gotyme_sanlam,
    gpayments,
    hipay,
    helcim,
    hyperpg,
    hyperswitch_vault,
    interpayments,
    inespay,
    iatapay,
    ilixium,
    imerchantsolutions,
    itaubank,
    jpmorgan,
    jpmorgan_orbital,
    juspay,
    juspaythreedsserver,
    klarna,
    loonio,
    merchante,
    mifinity,
    mollie,
    moneris,
    multisafepay,
    netcetera,
    nexinets,
    nexixpay,
    nmi,
    nomupay,
    noon,
    nordea,
    novalnet,
    nuvei,
    opennode,
    paybox,
    paydotcom,
    payhound,
    payload,
    payme,
    paynearme,
    payone,
    paysafe,
    paystack,
    paytm,
    payconex,
    payu,
    peachpayments,
    payjustnow,
    payjustnowinstore,
    phonepe,
    placetopay,
    powertranz,
    prophetpay,
    rapyd,
    razorpay,
    recurly,
    redsys,
    revolv3,
    saferpay,
    santander,
    shift4,
    silverflow,
    square,
    stax,
    stripebilling,
    taxjar,
    threedsecureio,
    tesouro,
    tokenex,
    tokenio,
    trustly,
    truelayer,
    trustpay,
    trustpayments,
    tsys,
    tsys_transit,
    vgs,
    volt,
    wellsfargo,
    wise,
    worldline,
    worldpay,
    worldpayraft,
    worldpayvantiv,
    worldpayxml,
    worldpaymodular,
    signifyd,
    nsure,
    plaid,
    riskified,
    sanlam_payshield,
    xendit,
    zen,
    zift,
    zsl,
};

struct ConnectorName : public core::behavior::Serializer<ConnectorName>
{
    std::string_view wire{};
    Connector connector_name_value{Connector::stripe};
};

inline constexpr std::array<ConnectorName, 161> kConnectorNames{{
    {{}, "stripe", Connector::stripe},
    {{}, "paypal", Connector::paypal},
    {{}, "aci", Connector::aci},
    {{}, "adyen", Connector::adyen},
    {{}, "adyenplatform", Connector::adyenplatform},
    {{}, "affirm", Connector::affirm},
    {{}, "airwallex", Connector::airwallex},
    {{}, "amazonpay", Connector::amazonpay},
    {{}, "archipel", Connector::archipel},
    {{}, "authorizedotnet", Connector::authorizedotnet},
    {{}, "bambora", Connector::bambora},
    {{}, "bamboraapac", Connector::bamboraapac},
    {{}, "bankofamerica", Connector::bankofamerica},
    {{}, "barclaycard", Connector::barclaycard},
    {{}, "betterpayment", Connector::betterpayment},
    {{}, "billwerk", Connector::billwerk},
    {{}, "bitpay", Connector::bitpay},
    {{}, "bluesnap", Connector::bluesnap},
    {{}, "blackhawknetwork", Connector::blackhawknetwork},
    {{}, "calida", Connector::calida},
    {{}, "bluecode", Connector::calida},
    {{}, "boku", Connector::boku},
    {{}, "braintree", Connector::braintree},
    {{}, "breadpay", Connector::breadpay},
    {{}, "cardinal", Connector::cardinal},
    {{}, "cashtocode", Connector::cashtocode},
    {{}, "celero", Connector::celero},
    {{}, "chargebee", Connector::chargebee},
    {{}, "checkbook", Connector::checkbook},
    {{}, "checkout", Connector::checkout},
    {{}, "citigate", Connector::citigate},
    {{}, "coinbase", Connector::coinbase},
    {{}, "coingate", Connector::coingate},
    {{}, "custombilling", Connector::custombilling},
    {{}, "cryptopay", Connector::cryptopay},
    {{}, "ctp_mastercard", Connector::ctp_mastercard},
    {{}, "ctp_visa", Connector::ctp_visa},
    {{}, "cybersource", Connector::cybersource},
    {{}, "cybersourcedecisionmanager", Connector::cybersourcedecisionmanager},
    {{}, "d24", Connector::d24},
    {{}, "datatrans", Connector::datatrans},
    {{}, "deutschebank", Connector::deutschebank},
    {{}, "digitalvirgo", Connector::digitalvirgo},
    {{}, "dlocal", Connector::dlocal},
    {{}, "dwolla", Connector::dwolla},
    {{}, "ebanx", Connector::ebanx},
    {{}, "ecommpay", Connector::ecommpay},
    {{}, "envoy", Connector::envoy},
    {{}, "elavon", Connector::elavon},
    {{}, "etisalat", Connector::etisalat},
    {{}, "elavon_pg", Connector::elavon_pg},
    {{}, "facilitapay", Connector::facilitapay},
    {{}, "finix", Connector::finix},
    {{}, "fiserv", Connector::fiserv},
    {{}, "fiservemea", Connector::fiservemea},
    {{}, "fiservcommercehub", Connector::fiservcommercehub},
    {{}, "fiuu", Connector::fiuu},
    {{}, "flexiti", Connector::flexiti},
    {{}, "forte", Connector::forte},
    {{}, "getnet", Connector::getnet},
    {{}, "gigadat", Connector::gigadat},
    {{}, "givepayments", Connector::givepayments},
    {{}, "globalpay", Connector::globalpay},
    {{}, "globalpayments_heartland", Connector::globalpayments_heartland},
    {{}, "globalpayments_realex", Connector::globalpayments_realex},
    {{}, "globepay", Connector::globepay},
    {{}, "gocardless", Connector::gocardless},
    {{}, "gotyme_sanlam", Connector::gotyme_sanlam},
    {{}, "gpayments", Connector::gpayments},
    {{}, "hipay", Connector::hipay},
    {{}, "helcim", Connector::helcim},
    {{}, "hyperpg", Connector::hyperpg},
    {{}, "hyperswitch_vault", Connector::hyperswitch_vault},
    {{}, "interpayments", Connector::interpayments},
    {{}, "inespay", Connector::inespay},
    {{}, "iatapay", Connector::iatapay},
    {{}, "ilixium", Connector::ilixium},
    {{}, "imerchantsolutions", Connector::imerchantsolutions},
    {{}, "itaubank", Connector::itaubank},
    {{}, "jpmorgan", Connector::jpmorgan},
    {{}, "jpmorgan_orbital", Connector::jpmorgan_orbital},
    {{}, "juspay", Connector::juspay},
    {{}, "juspaythreedsserver", Connector::juspaythreedsserver},
    {{}, "klarna", Connector::klarna},
    {{}, "loonio", Connector::loonio},
    {{}, "merchante", Connector::merchante},
    {{}, "mifinity", Connector::mifinity},
    {{}, "mollie", Connector::mollie},
    {{}, "moneris", Connector::moneris},
    {{}, "multisafepay", Connector::multisafepay},
    {{}, "netcetera", Connector::netcetera},
    {{}, "nexinets", Connector::nexinets},
    {{}, "nexixpay", Connector::nexixpay},
    {{}, "nmi", Connector::nmi},
    {{}, "nomupay", Connector::nomupay},
    {{}, "noon", Connector::noon},
    {{}, "nordea", Connector::nordea},
    {{}, "novalnet", Connector::novalnet},
    {{}, "nuvei", Connector::nuvei},
    {{}, "opennode", Connector::opennode},
    {{}, "paybox", Connector::paybox},
    {{}, "paydotcom", Connector::paydotcom},
    {{}, "payhound", Connector::payhound},
    {{}, "payload", Connector::payload},
    {{}, "payme", Connector::payme},
    {{}, "paynearme", Connector::paynearme},
    {{}, "payone", Connector::payone},
    {{}, "paysafe", Connector::paysafe},
    {{}, "paystack", Connector::paystack},
    {{}, "paytm", Connector::paytm},
    {{}, "payconex", Connector::payconex},
    {{}, "payu", Connector::payu},
    {{}, "peachpayments", Connector::peachpayments},
    {{}, "payjustnow", Connector::payjustnow},
    {{}, "payjustnowinstore", Connector::payjustnowinstore},
    {{}, "phonepe", Connector::phonepe},
    {{}, "placetopay", Connector::placetopay},
    {{}, "powertranz", Connector::powertranz},
    {{}, "prophetpay", Connector::prophetpay},
    {{}, "rapyd", Connector::rapyd},
    {{}, "razorpay", Connector::razorpay},
    {{}, "recurly", Connector::recurly},
    {{}, "redsys", Connector::redsys},
    {{}, "revolv3", Connector::revolv3},
    {{}, "saferpay", Connector::saferpay},
    {{}, "santander", Connector::santander},
    {{}, "shift4", Connector::shift4},
    {{}, "silverflow", Connector::silverflow},
    {{}, "square", Connector::square},
    {{}, "stax", Connector::stax},
    {{}, "stripebilling", Connector::stripebilling},
    {{}, "taxjar", Connector::taxjar},
    {{}, "threedsecureio", Connector::threedsecureio},
    {{}, "tesouro", Connector::tesouro},
    {{}, "tokenex", Connector::tokenex},
    {{}, "tokenio", Connector::tokenio},
    {{}, "trustly", Connector::trustly},
    {{}, "truelayer", Connector::truelayer},
    {{}, "trustpay", Connector::trustpay},
    {{}, "trustpayments", Connector::trustpayments},
    {{}, "tsys", Connector::tsys},
    {{}, "tsys_transit", Connector::tsys_transit},
    {{}, "vgs", Connector::vgs},
    {{}, "volt", Connector::volt},
    {{}, "wellsfargo", Connector::wellsfargo},
    {{}, "wise", Connector::wise},
    {{}, "worldline", Connector::worldline},
    {{}, "worldpay", Connector::worldpay},
    {{}, "worldpayraft", Connector::worldpayraft},
    {{}, "worldpayvantiv", Connector::worldpayvantiv},
    {{}, "worldpayxml", Connector::worldpayxml},
    {{}, "worldpaymodular", Connector::worldpaymodular},
    {{}, "signifyd", Connector::signifyd},
    {{}, "nsure", Connector::nsure},
    {{}, "plaid", Connector::plaid},
    {{}, "riskified", Connector::riskified},
    {{}, "sanlam_payshield", Connector::sanlam_payshield},
    {{}, "xendit", Connector::xendit},
    {{}, "zen", Connector::zen},
    {{}, "zift", Connector::zift},
    {{}, "zsl", Connector::zsl},
}};

/** @brief Parse an upstream snake_case connector wire name into the typed enum. */
[[nodiscard]] inline std::optional<Connector> connector_from_wire(std::string_view wire) noexcept
{
    for (const auto& entry: kConnectorNames) {
        if (entry.wire == wire) {
            return entry.connector_name_value;
        }
    }
    return std::nullopt;
}

/** @brief Render a typed Connector back to its upstream snake_case wire name. */
[[nodiscard]] inline std::string_view connector_to_wire(Connector value) noexcept
{
    // First entry wins so serde aliases (e.g. "bluecode" -> calida) map to the canonical name.
    for (const auto& entry: kConnectorNames) {
        if (entry.connector_name_value == value) {
            return entry.wire;
        }
    }
    return {};
}

class ConnectorAuthTypeValue
{
public:
    void set_auth_type(std::string value)
    {
        auth_type = std::move(value);
    }

    [[nodiscard]] const std::string& get_auth_type() const noexcept
    {
        return auth_type;
    }

    void set_api_key(std::string value)
    {
        api_key = std::move(value);
    }

    [[nodiscard]] const std::string& get_api_key() const noexcept
    {
        return api_key;
    }

    void set_key1(std::string value)
    {
        key1 = std::move(value);
    }

    [[nodiscard]] const std::string& get_key1() const noexcept
    {
        return key1;
    }

    void set_api_secret(std::string value)
    {
        api_secret = std::move(value);
    }

    [[nodiscard]] const std::string& get_api_secret() const noexcept
    {
        return api_secret;
    }

    void set_key2(std::string value)
    {
        key2 = std::move(value);
    }

    [[nodiscard]] const std::string& get_key2() const noexcept
    {
        return key2;
    }

    void set_certificate(std::string value)
    {
        certificate = std::move(value);
    }

    [[nodiscard]] const std::string& get_certificate() const noexcept
    {
        return certificate;
    }

    void set_private_key(std::string value)
    {
        private_key = std::move(value);
    }

    [[nodiscard]] const std::string& get_private_key() const noexcept
    {
        return private_key;
    }

    void set_auth_key_map(std::string value)
    {
        auth_key_map = std::move(value);
    }

    [[nodiscard]] const std::string& get_auth_key_map() const noexcept
    {
        return auth_key_map;
    }

    std::string auth_type{};
    std::string api_key{};
    std::string key1{};
    std::string api_secret{};
    std::string key2{};
    std::string certificate{};
    std::string private_key{};
    std::string auth_key_map{};
};

class ConnectorValue
{
public:
    void set_value(std::string v)
    {
        connector_value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return connector_value;
    }

    std::string connector_value{};
};

// ─── unified model ───

class VerifyConnector : public core::behavior::Query<VerifyConnector>
{
public:
    std::string api_key{};
    std::string api_secret{};
    std::string auth_key_map{};
    std::string auth_type{};
    std::string certificate{};
    ConnectorAuthTypeValue connector_account_details{};
    std::string connector_name{};
    Connector connector_name_value{Connector::stripe};
    std::string connector_value{};
    std::string key1{};
    std::string key2{};
    std::string private_key{};
    std::string wire{};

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
            core::behavior::Audit<VerifyConnector>::audit_metadata(),
            core::behavior::Query<VerifyConnector>::query_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "api_key",
                    &VerifyConnector::api_key,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 0}>()>{},
                serde::FieldMeta<
                    "api_secret",
                    &VerifyConnector::api_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 1}>()>{},
                serde::FieldMeta<
                    "auth_key_map",
                    &VerifyConnector::auth_key_map,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 2}>()>{},
                serde::FieldMeta<
                    "auth_type",
                    &VerifyConnector::auth_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 3}>()>{},
                serde::FieldMeta<
                    "certificate",
                    &VerifyConnector::certificate,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 4}>()>{},
                serde::FieldMeta<
                    "connector_account_details",
                    &VerifyConnector::connector_account_details,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 5}>()>{},
                serde::FieldMeta<
                    "connector_name",
                    &VerifyConnector::connector_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 6}>()>{},
                serde::FieldMeta<
                    "connector_name_value",
                    &VerifyConnector::connector_name_value,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{
                            serde::WireView::get,
                            7,
                            serde::FieldWireName{"value"}
                        }>()>{},
                serde::FieldMeta<
                    "connector_value",
                    &VerifyConnector::connector_value,
                    serde::FieldOptions::init()
                        .wire<serde::WireUse{
                            serde::WireView::get,
                            8,
                            serde::FieldWireName{"value"}
                        }>()>{},
                serde::FieldMeta<
                    "key1",
                    &VerifyConnector::key1,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 9}>()>{},
                serde::FieldMeta<
                    "key2",
                    &VerifyConnector::key2,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 10}>()>{},
                serde::FieldMeta<
                    "private_key",
                    &VerifyConnector::private_key,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 11}>()>{},
                serde::FieldMeta<
                    "wire",
                    &VerifyConnector::wire,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 12}>()>{},
                serde::FieldMeta<
                    "data",
                    &VerifyConnector::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 13}>()>{},
                serde::FieldMeta<
                    "count",
                    &VerifyConnector::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 14}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &VerifyConnector::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 15}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &VerifyConnector::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 16}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &VerifyConnector::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 17}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &VerifyConnector::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 18}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &VerifyConnector::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 19}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &VerifyConnector::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 20}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &VerifyConnector::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 21}>()>{},
                serde::FieldMeta<
                    "connector",
                    &VerifyConnector::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 22}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &VerifyConnector::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 23}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &VerifyConnector::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 24}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &VerifyConnector::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 25}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &VerifyConnector::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 26}>()>{},
                serde::FieldMeta<
                    "amount",
                    &VerifyConnector::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 27}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &VerifyConnector::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 28}>()>{},
                serde::FieldMeta<
                    "currency",
                    &VerifyConnector::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 29}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &VerifyConnector::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 30}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &VerifyConnector::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 31}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &VerifyConnector::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 32}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &VerifyConnector::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &VerifyConnector::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "email",
                    &VerifyConnector::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "name",
                    &VerifyConnector::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "phone",
                    &VerifyConnector::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &VerifyConnector::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "address",
                    &VerifyConnector::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "billing",
                    &VerifyConnector::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &VerifyConnector::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &VerifyConnector::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &VerifyConnector::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &VerifyConnector::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &VerifyConnector::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &VerifyConnector::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &VerifyConnector::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &VerifyConnector::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &VerifyConnector::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "verify_connector_auth_type_value";
    }
};

} // namespace app::dto::verify_connector
