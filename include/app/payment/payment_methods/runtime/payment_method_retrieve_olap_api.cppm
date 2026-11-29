export module app_payment:payment_methods_runtime_payment_method_retrieve_olap_api;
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

class PaymentMethodRetrieveOlapApiRuntime
{
public:
    explicit PaymentMethodRetrieveOlapApiRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    template<class Dto>
    [[nodiscard]] core::behavior::Outcome<::app::model::payment_methods::PaymentMethods>
    payment_method_retrieve_olap_api(const Dto& dto, const core::behavior::CallContext& ctx) const
    {
        const auto input = PaymentMethodRetrieveOlapApiData{dto, ctx};
        const auto& record = input.record;
        m_context.logger().record_flow("payment_method_retrieve_olap_api");
        m_context.logger().counter("PAYMENT_METHOD_PAYMENT_METHOD_RETRIEVE_OLAP_API").increment();
        ::app::model::payment_methods::PaymentMethods response{};
        ::app::model::payment_methods::GlobalPaymentMethodIdValue id{};
        id.value = record.get_payment_method_id();
        response.id = std::move(id);
        ::app::model::payment_methods::ApiKeys merchant{};
        merchant.value = record.merchant_id;
        response.merchant_id = std::move(merchant);
        if (!record.customer_id.empty()) {
            ::app::model::payment_methods::GlobalCustomerIdValue customer{};
            customer.value = record.customer_id;
            response.customer_id = std::move(customer);
        }
        ::app::model::payment_methods::ApiKeys created{};
        created.value = record.created_at;
        response.set_created(std::move(created));
        ::app::model::payment_methods::StorageTypeValue storage{};
        storage.value = "payment_methods";
        response.set_storage_type(std::move(storage));
        return ::app::model::payment_methods::PaymentMethods{std::move(response)};
    }

private:
    ::app::context::AppContext& m_context;
    PaymentMethodsRuntimeSupport m_support;
};

} // namespace app::handlers::payment_methods
