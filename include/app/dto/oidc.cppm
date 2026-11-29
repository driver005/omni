module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>
export module app_dto:oidc;

import core_serde;
import core_behavior;

import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif


export namespace app::dto::oidc {

enum class Claim
{
    Aud,
    Email,
    EmailVerified,
    Exp,
    Iat,
    Iss,
    Sub,
    PreferredUsername,
};

enum class GrantType
{
    AuthorizationCode,
};

enum class KeyType
{
    Rsa,
};

enum class KeyUse
{
    Sig,
};

enum class ResponseMode
{
    Query,
};

enum class ResponseType
{
    Code,
};

enum class Scope
{
    Openid,
    Email,
    Profile,
};

enum class SigningAlgorithm
{
    Rs256,
};

enum class SubjectType
{
    Public,
};

enum class TokenAuthMethod
{
    ClientSecretBasic,
};

struct Jwk
{
    KeyType kty{};
    std::string kid{};
    KeyUse key_use{};
    SigningAlgorithm alg{};
    std::string n{};
    std::string e{};
};

class Oidc : public core::behavior::Query<Oidc>
{
public:
    std::string access_token{};
    SigningAlgorithm alg{};
    std::string authorization_endpoint{};
    bool claims_parameter_supported{};
    std::vector<Claim> claims_supported{};
    std::string client_id{};
    std::string code{};
    std::string e{};
    std::uint64_t expires_in{};
    GrantType grant_type{};
    std::vector<GrantType> grant_types_supported{};
    std::string id_token{};
    std::vector<SigningAlgorithm> id_token_signing_alg_values_supported{};
    std::string issuer{};
    std::string jwks_uri{};
    KeyUse key_use{};
    std::vector<Jwk> keys{};
    std::string kid{};
    KeyType kty{};
    std::string n{};
    std::string nonce{};
    std::string redirect_uri{};
    bool request_parameter_supported{};
    bool request_uri_parameter_supported{};
    std::vector<ResponseMode> response_modes_supported{};
    ResponseType response_type{};
    std::vector<ResponseType> response_types_supported{};
    std::vector<Scope> scope{};
    std::vector<Scope> scopes_supported{};
    std::string state{};
    std::vector<SubjectType> subject_types_supported{};
    std::string token_endpoint{};
    std::vector<TokenAuthMethod> token_endpoint_auth_methods_supported{};
    std::string token_type{};
    KeyUse use{};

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
            core::behavior::Audit<Oidc>::audit_metadata(),
            core::behavior::Query<Oidc>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"access_token", &Oidc::access_token, serde::FieldOptions{}>{},
                serde::FieldMeta<"alg", &Oidc::alg, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "authorization_endpoint",
                    &Oidc::authorization_endpoint,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "claims_parameter_supported",
                    &Oidc::claims_parameter_supported,
                    serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"claims_supported", &Oidc::claims_supported, serde::FieldOptions{}>{},
                serde::FieldMeta<"client_id", &Oidc::client_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"code", &Oidc::code, serde::FieldOptions{}>{},
                serde::FieldMeta<"e", &Oidc::e, serde::FieldOptions{}>{},
                serde::FieldMeta<"expires_in", &Oidc::expires_in, serde::FieldOptions{}>{},
                serde::FieldMeta<"grant_type", &Oidc::grant_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "grant_types_supported",
                    &Oidc::grant_types_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"id_token", &Oidc::id_token, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "id_token_signing_alg_values_supported",
                    &Oidc::id_token_signing_alg_values_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"issuer", &Oidc::issuer, serde::FieldOptions{}>{},
                serde::FieldMeta<"jwks_uri", &Oidc::jwks_uri, serde::FieldOptions{}>{},
                serde::FieldMeta<"key_use", &Oidc::key_use, serde::FieldOptions{}>{},
                serde::FieldMeta<"kid", &Oidc::kid, serde::FieldOptions{}>{},
                serde::FieldMeta<"kty", &Oidc::kty, serde::FieldOptions{}>{},
                serde::FieldMeta<"n", &Oidc::n, serde::FieldOptions{}>{},
                serde::FieldMeta<"nonce", &Oidc::nonce, serde::FieldOptions{}>{},
                serde::FieldMeta<"redirect_uri", &Oidc::redirect_uri, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "request_parameter_supported",
                    &Oidc::request_parameter_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "request_uri_parameter_supported",
                    &Oidc::request_uri_parameter_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "response_modes_supported",
                    &Oidc::response_modes_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"response_type", &Oidc::response_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "response_types_supported",
                    &Oidc::response_types_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"scope", &Oidc::scope, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"scopes_supported", &Oidc::scopes_supported, serde::FieldOptions{}>{},
                serde::FieldMeta<"state", &Oidc::state, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "subject_types_supported",
                    &Oidc::subject_types_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"token_endpoint", &Oidc::token_endpoint, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "token_endpoint_auth_methods_supported",
                    &Oidc::token_endpoint_auth_methods_supported,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"token_type", &Oidc::token_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"use", &Oidc::use, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "data",
                    &Oidc::data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 33}>()>{},
                serde::FieldMeta<
                    "count",
                    &Oidc::count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 34}>()>{},
                serde::FieldMeta<
                    "total_count",
                    &Oidc::total_count,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 35}>()>{},
                serde::FieldMeta<
                    "has_more",
                    &Oidc::has_more,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 36}>()>{},
                serde::FieldMeta<
                    "merchant_id",
                    &Oidc::merchant_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 37}>()>{},
                serde::FieldMeta<
                    "profile_id",
                    &Oidc::profile_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 38}>()>{},
                serde::FieldMeta<
                    "customer_id",
                    &Oidc::customer_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 39}>()>{},
                serde::FieldMeta<
                    "merchant_reference_id",
                    &Oidc::merchant_reference_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 40}>()>{},
                serde::FieldMeta<
                    "merchant_name",
                    &Oidc::merchant_name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 41}>()>{},
                serde::FieldMeta<
                    "connector",
                    &Oidc::connector,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 42}>()>{},
                serde::FieldMeta<
                    "merchant_connector_id",
                    &Oidc::merchant_connector_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 43}>()>{},
                serde::FieldMeta<
                    "attempt_id",
                    &Oidc::attempt_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 44}>()>{},
                serde::FieldMeta<
                    "connector_transaction_id",
                    &Oidc::connector_transaction_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 45}>()>{},
                serde::FieldMeta<
                    "connector_refund_id",
                    &Oidc::connector_refund_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 46}>()>{},
                serde::FieldMeta<
                    "amount",
                    &Oidc::amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 47}>()>{},
                serde::FieldMeta<
                    "net_amount",
                    &Oidc::net_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 48}>()>{},
                serde::FieldMeta<
                    "currency",
                    &Oidc::currency,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 49}>()>{},
                serde::FieldMeta<
                    "surcharge_refund_amount",
                    &Oidc::surcharge_refund_amount,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 50}>()>{},
                serde::FieldMeta<
                    "error_code",
                    &Oidc::error_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 51}>()>{},
                serde::FieldMeta<
                    "error_message",
                    &Oidc::error_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 52}>()>{},
                serde::FieldMeta<
                    "unified_code",
                    &Oidc::unified_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 53}>()>{},
                serde::FieldMeta<
                    "unified_message",
                    &Oidc::unified_message,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 54}>()>{},
                serde::FieldMeta<
                    "email",
                    &Oidc::email,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 55}>()>{},
                serde::FieldMeta<
                    "name",
                    &Oidc::name,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 56}>()>{},
                serde::FieldMeta<
                    "phone",
                    &Oidc::phone,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 57}>()>{},
                serde::FieldMeta<
                    "phone_country_code",
                    &Oidc::phone_country_code,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 58}>()>{},
                serde::FieldMeta<
                    "address",
                    &Oidc::address,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 59}>()>{},
                serde::FieldMeta<
                    "billing",
                    &Oidc::billing,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 60}>()>{},
                serde::FieldMeta<
                    "shipping",
                    &Oidc::shipping,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 61}>()>{},
                serde::FieldMeta<
                    "payment_method_type",
                    &Oidc::payment_method_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 62}>()>{},
                serde::FieldMeta<
                    "payment_method",
                    &Oidc::payment_method,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 63}>()>{},
                serde::FieldMeta<
                    "payment_method_data",
                    &Oidc::payment_method_data,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 64}>()>{},
                serde::FieldMeta<
                    "card_network",
                    &Oidc::card_network,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 65}>()>{},
                serde::FieldMeta<
                    "card_type",
                    &Oidc::card_type,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 66}>()>{},
                serde::FieldMeta<
                    "client_secret",
                    &Oidc::client_secret,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 67}>()>{},
                serde::FieldMeta<
                    "return_url",
                    &Oidc::return_url,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 68}>()>{},
                serde::FieldMeta<
                    "authentication_id",
                    &Oidc::authentication_id,
                    serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 69}>()>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "oidc_discovery_response";
    }
};

/** @brief Typed JWKS document returned by the discovery endpoint. */
class JwksResponse : public core::behavior::Serializer<JwksResponse>
{
public:
    std::vector<Jwk> keys{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{serde::FieldMeta<
            "keys",
            &JwksResponse::keys,
            serde::FieldOptions::init().wire<serde::WireUse{serde::WireView::get, 0}>()>{}};
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "jwks_response";
    }
};


} // namespace app::dto::oidc

template<>
struct serde::Serializable<::app::dto::oidc::Jwk>
{
    [[nodiscard]] static constexpr auto fields()
    {
        return std::tuple{
            serde::DataFieldDesc<"kty", &::app::dto::oidc::Jwk::kty, serde::FieldOptions{}>{},
            serde::DataFieldDesc<"kid", &::app::dto::oidc::Jwk::kid, serde::FieldOptions{}>{},
            serde::
                DataFieldDesc<"key_use", &::app::dto::oidc::Jwk::key_use, serde::FieldOptions{}>{},
            serde::DataFieldDesc<"alg", &::app::dto::oidc::Jwk::alg, serde::FieldOptions{}>{},
            serde::DataFieldDesc<"n", &::app::dto::oidc::Jwk::n, serde::FieldOptions{}>{},
            serde::DataFieldDesc<"e", &::app::dto::oidc::Jwk::e, serde::FieldOptions{}>{}
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "jwk";
    }
};

export namespace app::dto::oidc {


} // namespace app::dto::oidc
