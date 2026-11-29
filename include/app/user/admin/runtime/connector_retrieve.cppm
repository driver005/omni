module;
#include <uuid.h>

export module app_user:admin_runtime_connector_retrieve;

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
import app_locking;
import app_events;
import app_keystore;
import app_services;

import :admin_input;
import :admin_result;
import :admin_runtime_common;

export namespace app::handlers::admin {

class ConnectorRetrieveRuntime
{
public:
    explicit ConnectorRetrieveRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<::app::dto::admin::Admin>
    retrieve(const ::core::behavior::CallContext& ctx) const
    {
        const auto found = m_context.repository().find_merchant_connector_by_string(
            ctx_string(ctx, "connector_id")
        );
        if (!found.has_value()) {
            return std::unexpected{core::error::AppErrorBuilder{}(
                core::error::AppErrorKind::NOT_FOUND,
                "Merchant connector account does not exist in our records"
            )};
        }
        // core/admin.rs:3029-3038 (v2) rejects a connector owned by another merchant.
        if (!ctx_string(ctx, "merchant_id").empty() &&
            found->get_merchant_id() != ctx_string(ctx, "merchant_id")) {
            return std::unexpected{core::error::AppErrorBuilder{}(
                core::error::AppErrorKind::INVALID_REQUEST,
                std::format(
                    "Invalid merchant_id {} provided for merchant_connector_account",
                    ctx_string(ctx, "merchant_id")
                )
            )};
        }
        const std::string decrypted{::app::crypto::AesWrap{}.decrypt(
            found->get_connector_account_details(),
            m_support
                .connector_encryption_key(found->get_merchant_id(), ctx_string(ctx, "connector_id"))
        )};
        ::app::dto::admin::Admin response;
        response.connector_type = m_support.connector_type_value(found->get_connector_type());
        response.connector_name.set_value(
            m_support.connector_value(found->get_connector_name()).get_value()
        );
        response.connector_label = found->get_connector_label();
        response.id =
            uuids::uuid::from_string(
                m_support.connector_account_id(found->get_merchant_connector_id()).get_value()
            )
                .value_or(uuids::uuid{});
        response.profile_id = m_support.profile_id(found->get_profile_id());
        response.connector_account_details = m_support.secret_value(decrypted);
        response.disabled = found->get_disabled();
        if (!found->get_metadata().empty()) {
            response.metadata = m_support.secret_value(found->get_metadata());
        }
        if (!found->get_status().empty()) {
            response.status = m_support.connector_status_value(found->get_status());
        }

        m_context.logger().record_flow("connector_retrieve");
        m_context.logger().counter("admin.connector_retrieve").increment();
        return std::move(response);
    }

private:
    ::app::context::AppContext& m_context;
    AdminRuntimeSupport m_support;
};

} // namespace app::handlers::admin
