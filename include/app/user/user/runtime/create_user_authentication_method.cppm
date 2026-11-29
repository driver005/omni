export module app_user:user_runtime_create_user_authentication_method;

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
import app_auth;
import app_http;
import app_crypto;
import app_metrics;
import app_store;
import app_connector;
import app_events;
import app_workflow;
import app_keystore;
import app_locking;
import app_services;

import :user_input;
import :user_result;
import :user_runtime_common;

export namespace app::handlers::user {

class CreateUserAuthenticationMethodRuntime
{
public:
    explicit CreateUserAuthenticationMethodRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<std::pair<serde::Value, std::string>>
    create_user_authentication_method(
        const ::app::model::user::User& request,
        const ::core::behavior::CallContext& ctx
    ) const
    {
        std::string set_cookie{};


        const auto auth_id = m_context.ids().key_id();
        ::app::store::authentication_records::AuthenticationRecord record{};
        record.auth_id = auth_id;
        record.user_id = request.owner_id;
        record.merchant_id = ctx.merchant_id;
        record.set_method("password");
        record.status = "active";
        record.created_at = m_support.now_string();
        (void)m_context.repository().create_authentication_record(record);

        const auto key = std::string{"user.create_user_authentication_method:"} +
                         std::to_string(ctx_string(ctx, "body").size());
        m_context.cache().put(
            key,
            core::cache::to_cache_value(std::string{ctx_string(ctx, "body")})
        );
        const auto cached = m_context.cache().get(key);
        (void)cached;

        m_context.logger().record_flow("create_user_authentication_method");
        m_context.logger().counter("user.create_user_authentication_method").increment();

        using Response = ::app::model::user::User;
        Response response{};
        response.id = auth_id;
        response.auth_id = auth_id;
        response.owner_id = request.owner_id;
        response.owner_type = request.owner_type;
        ::app::model::user::UserAuthTypeValue auth_type{};
        auth_type.value = m_context.repository(
                .get_config("user.auth_type." + request.owner_id)
                .value_or(std::string{"password"})
        );
        response.auth_type = auth_type;
        response.email_domain = request.email_domain;
        response.allow_signup = request.allow_signup;
        auto document = ResponseDocument::from(response);
        return std::pair{document, set_cookie};
    }

private:
    ::app::context::AppContext& m_context;
    UserRuntimeSupport m_support;
};

} // namespace app::handlers::user
