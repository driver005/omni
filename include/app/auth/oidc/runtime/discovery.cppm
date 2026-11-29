export module app_auth:oidc_runtime_discovery;

import std;
import core_behavior;
import interfaces;
import core_router;
import core_serde;
import utils_openapi;
import app_model;
import app_dto;
import app_context;
import core_cache;
import core_error;
import app_context_core;
import app_http;
import app_crypto;
import app_metrics;
import app_context_core;
import app_keystore;
import app_services;

import :oidc_input;
import :oidc_result;
import :oidc_runtime_common;

export namespace app::handlers::oidc {

class OidcDiscoveryRuntime
{
public:
    explicit OidcDiscoveryRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<::app::dto::oidc::Oidc>
    discovery(const core::behavior::CallContext& /*ctx*/) const
    {
        m_context.logger().record_flow("oidc_discovery");
        m_context.logger().counter("oidc.oidc_discovery").increment();
        m_context.logger().counter("oidc.api_event.Oidc").increment();

        // Upstream: OidcDiscoveryResponse::new(state.tenant.base_url,
        // user_utils::get_base_url(&state)). Config store supplies both values.
        const auto base = m_support.tenant_base_url();
        const auto control = m_support.control_center_url();
        ::app::dto::oidc::Oidc document{};
        document.issuer = base;
        document.authorization_endpoint = control + "/oauth2/authorize";
        document.token_endpoint = base + "/oauth2/token";
        document.jwks_uri = base + "/oauth2/jwks";
        document.response_types_supported = {::app::dto::oidc::ResponseType::Code};
        document.response_modes_supported = {::app::dto::oidc::ResponseMode::Query};
        document.subject_types_supported = {::app::dto::oidc::SubjectType::Public};
        document.id_token_signing_alg_values_supported = {
            ::app::dto::oidc::SigningAlgorithm::Rs256
        };
        document.grant_types_supported = {::app::dto::oidc::GrantType::AuthorizationCode};
        document.scopes_supported = {
            ::app::dto::oidc::Scope::Openid,
            ::app::dto::oidc::Scope::Email,
            ::app::dto::oidc::Scope::Profile,
        };
        document.token_endpoint_auth_methods_supported = {
            ::app::dto::oidc::TokenAuthMethod::ClientSecretBasic
        };
        document.claims_supported = {
            ::app::dto::oidc::Claim::Aud,
            ::app::dto::oidc::Claim::Email,
            ::app::dto::oidc::Claim::EmailVerified,
            ::app::dto::oidc::Claim::Exp,
            ::app::dto::oidc::Claim::Iat,
            ::app::dto::oidc::Claim::Iss,
            ::app::dto::oidc::Claim::Sub,
            ::app::dto::oidc::Claim::PreferredUsername,
        };
        document.claims_parameter_supported = false;
        document.request_parameter_supported = false;
        document.request_uri_parameter_supported = false;
        return document;
    }

private:
    ::app::context::AppContext& m_context;
    OidcRuntimeSupport m_support;
};

} // namespace app::handlers::oidc
