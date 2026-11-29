module;
#include <uuid.h>

export module app_auth:connector_onboarding_runtime_sync_onboarding_status;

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
import app_connector;
import app_events;
import app_workflow;
import app_keystore;

import :call_context;
import :connector_onboarding_input;
import :connector_onboarding_result;
import :connector_onboarding_runtime_common;

export namespace app::handlers::connector_onboarding {

class ConnectorOnboardingSyncOnboardingStatusRuntime
{
public:
    explicit ConnectorOnboardingSyncOnboardingStatusRuntime(
        ::app::context::AppContext& context
    ) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    // Upstream core::sync_onboarding_status (core/connector_onboarding.rs:60-120).
    [[nodiscard]] core::behavior::Outcome<serde::Value> sync_onboarding_status(
        const ::app::dto::connector_onboarding::ConnectorOnboarding& request,
        const core::behavior::CallContext& ctx
    ) const
    {
        // The profile used for the ownership check is the request body's profile_id
        // (utils/connector_onboarding.rs:71), not a query/auth fallback.
        if (const auto guard = m_support.check_if_connector_exists(
                request.connector_id,
                detail::effective_merchant_id(ctx),
                uuids::to_string(request.profile_id)
            )) {
            return std::unexpected{*guard};
        }
        const auto conf = m_support.connector_onboarding_conf();
        const auto enabled = m_support.is_enabled(request.connector.value_or(""), conf);
        auto tracking = m_support.get_tracking_id_from_configs(
            request.connector_id,
            request.connector.value_or("")
        );
        if (!tracking) {
            return std::unexpected{std::move(tracking.error())};
        }
        if (!enabled.has_value() || !*enabled ||
            !m_support.is_paypal(request.connector.value_or(""))) {
            return std::unexpected{m_support.flow_not_supported(request.connector.value_or(""))};
        }

        auto status = m_support.sync_merchant_onboarding_status(
            *tracking,
            detail::effective_merchant_id(ctx)
        );
        if (!status) {
            return std::unexpected{std::move(status.error())};
        }

        serde::Value document{};
        if (status->success) {
            // Upstream core:87-110: on Success build SignatureKey auth from the config
            // client_secret/client_id + PayPal payer_id, call update_mca, and return
            // OnboardingStatus::PayPal::ConnectorIntegrated(Admin).
            const ConnectorAuth
                auth_details{"SignatureKey", conf.client_secret, conf.client_id, status->payer_id};
            auto mca = m_support.update_mca(
                detail::effective_merchant_id(ctx),
                uuids::to_string(request.profile_id),
                request.connector_id,
                auth_details
            );
            if (!mca) {
                return std::unexpected{std::move(mca.error())};
            }
            serde::Value::Object integrated{};
            integrated["connector_integrated"] = ResponseDocument::from(*mca);
            serde::Value::Object envelope{};
            envelope["paypal"] = serde::Value{std::move(integrated)};
            document = serde::Value{std::move(envelope)};
        } else {
            // Unit variants are externally tagged as lowercase snake_case strings.
            serde::Value::Object envelope{};
            envelope["paypal"] = serde::Value{std::string{status->wire}};
            document = serde::Value{std::move(envelope)};
        }

        m_context.logger().record_flow("SyncOnboardingStatus");
        m_context.logger().counter("connector_onboarding.sync_onboarding_status").increment();
        return std::move(document);
    }

private:
    ::app::context::AppContext& m_context;
    ConnectorOnboardingRuntimeSupport m_support;
};

} // namespace app::handlers::connector_onboarding
