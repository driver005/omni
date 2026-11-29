export module app_user:user_runtime_list_user_roles_details;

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

class ListUserRolesDetailsRuntime
{
public:
    explicit ListUserRolesDetailsRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<std::pair<serde::Value, std::string>>
    list_user_roles_details(
        const ::app::model::user::User& request,
        const ::core::behavior::CallContext& ctx
    ) const
    {
        std::string set_cookie{};


        // Port of core/user.rs:1901-2115: resolve the requested user by email and
        // emit a Vec<User> built from persisted user roles.
        using Response = std::vector<::app::model::user::User>;
        Response response{};
        const auto email = request.email.value;
        std::string target_user{};
        const auto index = m_context.cache().get("user.email_index:" + email);
        if (index.hit) {
            target_user = core::cache::value_as<std::string>(index.value, std::string{});
        }
        if (!email.empty() && target_user.empty()) {
            return std::unexpected{m_support.wire_error(
                "UR_23",
                "User Role Operation Not Supported",
                core::error::AppErrorKind::INVALID_REQUEST
            )};
        }
        const auto org_id = ctx.org_id;
        const auto merchant_id = ctx.merchant_id;
        const auto profile_id = ctx_auth(ctx).profile_id();
        for (const auto& role: m_context.repository().list_user_roles()) {
            if (!target_user.empty() && role.user_id != target_user) {
                continue;
            }
            if (!org_id.empty() && role.organization_id != org_id) {
                continue;
            }
            if (!merchant_id.empty() && role.merchant_id != merchant_id) {
                continue;
            }
            ::app::model::user::User item{};
            item.role_id = role.role_id;
            ::app::model::user::User org{};
            org.name = role.organization_id;
            org.id = role.organization_id;
            item.org = org;
            if (!role.merchant_id.empty()) {
                ::app::model::user::User merchant{};
                merchant.name = role.merchant_id;
                merchant.id = role.merchant_id;
                item.merchant = merchant;
            }
            if (!role.profile_id.empty()) {
                ::app::model::user::User profile{};
                profile.name = role.profile_id;
                profile.id = role.profile_id;
                item.profile = profile;
            }
            ::app::model::user::UserStatusValue status{};
            status.value = role.status;
            item.status = status;
            ::app::model::user::EntityTypeValue entity{};
            entity.value = role.profile_id.empty(
                ? (role.merchant_id.empty() ? "organization" : "merchant") : "profile"
            );
            item.entity_type = entity;
            item.role_name = role.role_id;
            response.push_back(std::move(item));
        }
        (void)profile_id;

        m_context.logger().record_flow("list_user_roles_details");
        m_context.logger().counter("user.list_user_roles_details").increment();

        auto document = ResponseDocument::from(response);
        return std::pair{document, set_cookie};
    }

private:
    ::app::context::AppContext& m_context;
    UserRuntimeSupport m_support;
};

} // namespace app::handlers::user
