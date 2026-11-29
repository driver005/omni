export module app_routing:routing_runtime_routing_retrieve_config;

import std;
import core_error;
import core_serde;
import app_context;
import app_model;
import core_behavior;

import :routing_result;
import :routing_runtime_common;

export namespace app::handlers::routing {

class RoutingRetrieveConfigRuntime
{
public:
    explicit RoutingRetrieveConfigRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<serde::Value>
    routing_retrieve_config(const ::core::behavior::CallContext& ctx) const
    {
        const auto existing = m_support.find_config_by_algorithm(ctx_algorithm(ctx));
        if (!existing) {
            return std::unexpected{
                m_support.error(core::error::AppErrorKind::NOT_FOUND, "routing algorithm not found")
            };
        }
        if (const auto validation_error = m_support.profile_validation_error(
                ctx_auth_profile(ctx),
                existing->get_profile_id()
            )) {
            return std::unexpected{
                m_support.error(core::error::AppErrorKind::PRECONDITION_FAILED, *validation_error)
            };
        }

        // Routing (api_models/src/routing.rs:323).
        ::app::model::routing::Routing response;
        response.id =
            m_support.wrap<::app::model::routing::RoutingIdValue>(existing->get_config_id());
        response.profile_id =
            m_support.wrap<::app::model::routing::ProfileIdValue>(existing->get_profile_id());
        response.name = existing->get_name();
        response.description = existing->get_description();
        response.algorithm = ::app::model::routing::RoutingAlgorithmWrapper::Static;
        response.created_at = m_support.now_unix();
        response.modified_at = m_support.now_unix();
        response.set_algorithm_for(m_support.wrap<::app::model::routing::TransactionTypeValue>(
            m_support.transaction_type_of(existing->get_config_json())
        ));
        m_support.track("routing_retrieve_config");
        return ResponseDocument::from(response);
    }

private:
    ::app::context::AppContext& m_context;
    RoutingRuntimeSupport m_support;
};

} // namespace app::handlers::routing
