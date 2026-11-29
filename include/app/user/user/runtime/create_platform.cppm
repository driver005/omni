export module app_user:user_runtime_create_platform;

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

class CreatePlatformRuntime
{
public:
    explicit CreatePlatformRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<std::pair<serde::Value, std::string>> create_platform(
        const ::app::model::user::User& request,
        const ::core::behavior::CallContext& ctx
    ) const
    {
        std::string set_cookie{};


        const auto org_name = request.organization_name;
        for (const auto& existing: m_context.repository().list_organizations()) {
            if (existing.organization_name == org_name) {
                return std::unexpected{m_support.wire_error(
                    "api:UR_21",
                    "An Organization with the id already exists",
                    core::error::AppErrorKind::INTERNAL_ERROR
                )};
            }
        }

        const auto org_id_str = m_context.ids().payment_id("org_");
        const auto merchant_id_str = m_context.ids().payment_id("merchant_");
        ::app::store::organizations::OrganizationRecord org{};
        org.organization_id = org_id_str;
        org.organization_name = org_name;
        org.organization_type = "platform";
        org.set_platform_merchant_id(merchant_id_str);
        const auto saved_org = m_context.repository().save_organization(std::move(org));

        ::app::store::merchant_accounts::MerchantAccountRecord merchant{};
        merchant.merchant_id = merchant_id_str;
        merchant.merchant_name = org_name;
        merchant.organization_id = saved_org.organization_id;
        merchant.merchant_account_type = "platform";
        m_context.repository().save_merchant_account(std::move(merchant));

        const auto key =
            std::string{"user.create_platform:"} + std::to_string(ctx_string(ctx, "body").size());
        m_context.cache().put(
            key,
            core::cache::to_cache_value(std::string{ctx_string(ctx, "body")})
        );
        const auto cached = m_context.cache().get(key);
        (void)cached;

        m_context.logger().record_flow("create_platform");
        m_context.logger().counter("user.create_platform").increment();

        using Response = ::app::model::user::User;
        Response response{};
        ::app::model::user::OrganizationIdValue org_id{};
        org_id.value = saved_org.organization_id;
        ::app::model::user::OrganizationTypeValue org_type{};
        org_type.value = "platform";
        ::app::model::user::ApiKeys merchant_id{};
        merchant_id.value = merchant_id_str;
        ::app::model::user::MerchantAccountTypeValue merchant_account_type{};
        merchant_account_type.value = "platform";
        response.org_id = org_id;
        response.org_name = request.organization_name;
        response.org_type = org_type;
        response.merchant_id = merchant_id;
        response.merchant_account_type = merchant_account_type;
        auto document = ResponseDocument::from(response);
        return std::pair{document, set_cookie};
    }

private:
    ::app::context::AppContext& m_context;
    UserRuntimeSupport m_support;
};

} // namespace app::handlers::user
