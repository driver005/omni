export module app_payment:payment_methods_runtime_create_payment_method_api;
import core_behavior;

import std;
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

import :payment_methods_input;
import :payment_methods_result;
import :payment_methods_runtime_common;

export namespace app::handlers::payment_methods {

class CreatePaymentMethodApiRuntime
{
public:
    explicit CreatePaymentMethodApiRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    template<class Dto>
    [[nodiscard]] core::behavior::Outcome<::app::model::payment_methods::PaymentMethods>
    create_payment_method_api(const Dto& dto, const core::behavior::CallContext& ctx) const
    {
        const auto input = CreatePaymentMethodApiData{dto, ctx};
        if (input.request.customer_id &&
            !m_support.customer_exists(input.request.customer_id->get_value())) {
            return std::unexpected{m_support.error(
                core::error::AppErrorKind::NOT_FOUND,
                "Customer does not exist in our records"
            )};
        }
        std::string last4;
        std::string network;
        std::string card_json = "{}";
        if (input.request.get_card()) {
            const auto& card = *input.request.get_card();
            const auto& number = card.card_number.value;
            if (number.size() >= 4) {
                last4 = number.substr(number.size() - 4);
            }
            if (card.card_network) {
                network = card.card_network->get_value();
            }
            card_json = "{\"number\":" + serde::Ser::encode_json(number) +
                        ",\"exp_month\":" + serde::Ser::encode_json(card.card_exp_month) +
                        ",\"exp_year\":" + serde::Ser::encode_json(card.card_exp_year);
            if (card.get_card_cvc()) {
                card_json += ",\"cvc\":" + serde::Ser::encode_json(*card.get_card_cvc());
            }
            if (card.card_holder_name) {
                card_json += ",\"holder\":" + serde::Ser::encode_json(*card.card_holder_name);
            }
            card_json += "}";
        }
        if (input.request.billing) {
            m_context.cache().put(
                "payment_methods.billing:" + m_context.ids().uuid_v4(),
                core::cache::to_cache_value(
                    m_support.encrypt_data(serde::Ser::encode_json(*input.request.billing))
                )
            );
        }
        const auto fingerprint = m_support.merchant_fingerprint(input.merchant_id, last4, network);
        auto repository = m_context.repository();
        const auto duplicate = m_context.cache().get("payment_methods.fingerprint:" + fingerprint);
        if (duplicate.hit) {
            const auto existing = repository.find_payment_method_by_string(
                core::cache::value_as<std::string>(duplicate.value)
            );
            if (existing) {
                auto response = m_support.response_from_record(*existing);
                response.client_secret = m_support.issued_token(existing->get_payment_method_id());
                return ::app::model::payment_methods::PaymentMethods{std::move(response)};
            }
        }
        const std::string payment_method_id = m_context.ids().payment_id("pm_");
        const auto vault_response =
            m_support.call_connector(input.merchant_id, "tokenize", payment_method_id, card_json);
        const std::string vault_id = vault_response.reference_id.empty()
                                         ? fingerprint.substr(0, 16)
                                         : vault_response.reference_id;
        if (card_json != "{}") {
            m_context.cache().put(
                "payment_methods.card:" + payment_method_id,
                core::cache::to_cache_value(m_support.encrypt_data(card_json))
            );
        }
        ::app::store::payment_methods::PaymentMethods record{};
        record.set_payment_method_id(payment_method_id);
        record.merchant_id = input.merchant_id;
        if (input.request.customer_id) {
            record.customer_id = input.request.customer_id->get_value();
        }
        record.profile_id = input.profile_id;
        record.set_type(
            input.request.payment_method ? input.request.payment_method->get_value()
                                         : std::string{"card"}
        );
        record.network = network;
        record.set_last4(last4);
        record.set_vault_id(vault_id);
        record.status = "active";
        record.created_at = m_support.now_value();
        auto stored = repository.create_payment_method(std::move(record));
        if (!stored) {
            return std::unexpected{m_support.error(
                core::error::AppErrorKind::ALREADY_EXISTS,
                "payment method already exists"
            )};
        }
        m_context.cache().put(
            "payment_methods.fingerprint:" + fingerprint,
            core::cache::to_cache_value(payment_method_id)
        );
        const std::string client_secret = m_support.issued_token(payment_method_id);
        m_support.remember_client_secret(payment_method_id, client_secret);
        m_support.schedule_status_task(payment_method_id, input.merchant_id);
        m_support.publish_pm_event("payment_method.create", payment_method_id);
        m_context.logger().record_flow("create_payment_method_api");
        m_context.logger().counter("PAYMENT_METHOD_CREATE_PAYMENT_METHOD_API").increment();
        auto response = m_support.response_from_record(*stored);
        if (input.request.payment_method_type) {
            response.payment_method_type = *input.request.payment_method_type;
        }
        if (input.request.metadata) {
            response.metadata = *input.request.metadata;
        }
        response.client_secret = client_secret;
        return ::app::model::payment_methods::PaymentMethods{std::move(response)};
    }

private:
    ::app::context::AppContext& m_context;
    PaymentMethodsRuntimeSupport m_support;
};

} // namespace app::handlers::payment_methods
