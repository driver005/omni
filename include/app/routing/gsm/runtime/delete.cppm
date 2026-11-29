export module app_routing:gsm_runtime_delete;

import std;
import core_serde;
import core_error;
import app_context;
import app_dto;
import app_store;
import app_events;
import app_metrics;
import core_behavior;

import :gsm_result;
import :gsm_runtime_common;

export namespace app::handlers::gsm {

class GsmDeleteRuntime
{
public:
    explicit GsmDeleteRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    // ── Core: delete ───────────────────────────────────────────────────────
    // delete_gsm_rule + to_not_found_response (core/gsm.rs:138-163).
    [[nodiscard]] core::behavior::Outcome<::app::dto::gsm::Gsm>
    remove(const ::app::dto::gsm::Gsm& in, const ::core::behavior::CallContext&) const
    {
        if (const auto error = m_support.validate_key_fields(
                in.connector.value_or(""),
                in.flow,
                in.sub_flow,
                in.code,
                in.message,
                false
            )) {
            return std::unexpected{*error};
        }

        const auto key =
            m_support
                .rule_key(in.connector.value_or(""), in.flow, in.sub_flow, in.code, in.message);
        auto repo = m_context.repository();
        const auto stored = repo.find_gsm_rule(key);
        if (!stored) {
            return std::unexpected{m_support.not_found()};
        }
        if (!repo.remove_gsm_rule(stored->get_id())) {
            // is_deleted == false -> InternalServerError "Something went wrong"
            // (core/gsm.rs:164-178; api_error_response.rs:58-59).
            return std::unexpected{core::error::AppErrorBuilder{}.operator()(
                core::error::AppErrorKind::INTERNAL,
                "Something went wrong"
            )};
        }

        ::app::dto::gsm::Gsm response;
        response.gsm_rule_delete = true;
        response.connector = in.connector.value_or("");
        response.flow = in.flow;
        response.sub_flow = in.sub_flow;
        response.code = in.code;

        m_context.events().publish("gsm.rule.deleted", m_support.audit_payload("deleted", key));
        m_context.logger().record_flow("GsmRuleDelete");
        m_context.logger().counter("GSM_RULE_DELETED").increment();
        return std::move(response);
    }

private:
    ::app::context::AppContext& m_context;
    GsmRuntimeSupport m_support;
};

} // namespace app::handlers::gsm
