export module app_user:admin_runtime_organization_retrieve;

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

class OrganizationRetrieveRuntime
{
public:
    explicit OrganizationRetrieveRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<::app::model::organization::Organization>
    retrieve(const ::core::behavior::CallContext& ctx) const
    {
        const auto found =
            m_context.repository().find_organization_by_string(ctx_string(ctx, "organization_id"));
        if (!found.has_value()) {
            return std::unexpected{core::error::AppErrorBuilder{}(
                core::error::AppErrorKind::NOT_FOUND,
                "Organization with the given id does not exist"
            )};
        }
        ::app::model::organization::Organization response;
        ::app::model::organization::OrganizationValue id;
        id.value = found->get_organization_id();
        response.organization_id = std::move(id);
        response.organization_name = found->get_organization_name();
        if (!found->get_organization_details().empty()) {
            ::app::model::organization::SecretSerdeValueValue details;
            details.value = found->get_organization_details();
            response.organization_details = std::move(details);
        }
        if (!found->get_metadata().empty()) {
            ::app::model::organization::SecretSerdeValueValue metadata;
            metadata.value = found->get_metadata();
            response.metadata = std::move(metadata);
        }
        if (!found->get_organization_type().empty()) {
            ::app::model::organization::OrganizationTypeValue type;
            type.value = found->get_organization_type();
            response.organization_type = std::move(type);
        }
        if (!found->get_created_at().empty()) {
            ::app::model::organization::ApiKeys created;
            created.value = found->get_created_at();
            response.created_at = std::move(created);
        }

        m_context.logger().record_flow("organization_retrieve");
        m_context.logger().counter("admin.organization_retrieve").increment();
        return std::move(response);
    }

private:
    ::app::context::AppContext& m_context;
    AdminRuntimeSupport m_support;
};

} // namespace app::handlers::admin
