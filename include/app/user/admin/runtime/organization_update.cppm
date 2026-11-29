export module app_user:admin_runtime_organization_update;

import std;
import interfaces;
import core_router;
import core_serde;
import utils_openapi;
import app_model;
import app_dto;
import app_context;
import core_cache;
import core_behavior;
import core_error;
import app_auth;
import app_http;
import app_crypto;
import app_metrics;
import app_store;
import app_locking;
import app_events;
import app_keystore;
import app_services;

import :admin_input;
import :admin_result;
import :admin_runtime_common;

export namespace app::handlers::admin {

class OrganizationUpdateRuntime
{
public:
    explicit OrganizationUpdateRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<::app::model::organization::Organization> update(
        const ::app::model::organization::Organization& request,
        const ::core::behavior::CallContext& ctx
    ) const
    {
        auto found =
            m_context.repository().find_organization_by_string(ctx_string(ctx, "organization_id"));
        if (!found.has_value()) {
            return std::unexpected{core::error::AppErrorBuilder{}(
                core::error::AppErrorKind::NOT_FOUND,
                "organization with the given id does not exist"
            )};
        }
        auto record = std::move(*found);
        if (request.organization_name.has_value()) {
            record.organization_name = *request.organization_name;
        }
        if (request.organization_details.has_value()) {
            record.organization_details = request.organization_details->get_value();
        }
        if (request.metadata.has_value()) {
            record.metadata = request.metadata->get_value();
        }
        if (request.platform_merchant_id.has_value()) {
            record.platform_merchant_id = request.platform_merchant_id->get_value();
        }
        if (const auto duplicate = m_support.acquire_operation_lock(
                "organization_update",
                ctx_string(ctx, "organization_id")
            )) {
            return std::unexpected{*duplicate};
        }
        m_context.repository().update_organization(record);
        m_support.release_operation_lock("organization_update", ctx_string(ctx, "organization_id"));

        ::app::model::organization::Organization response;
        ::app::model::organization::OrganizationValue id;
        id.value = record.organization_id;
        response.organization_id = std::move(id);
        response.organization_name = record.organization_name;
        if (!record.organization_details.empty()) {
            ::app::model::organization::SecretSerdeValueValue details;
            details.value = record.organization_details;
            response.organization_details = std::move(details);
        }
        if (!record.metadata.empty()) {
            ::app::model::organization::SecretSerdeValueValue metadata;
            metadata.value = record.metadata;
            response.metadata = std::move(metadata);
        }

        m_context.logger().record_flow("organization_update");
        m_context.logger().counter("admin.organization_update").increment();
        m_context.events().publish("organization.updated", serde::Ser::encode_json(response));
        return std::move(response);
    }

private:
    ::app::context::AppContext& m_context;
    AdminRuntimeSupport m_support;
};

} // namespace app::handlers::admin
