export module app_payment:payment_methods_runtime_list_payment_methods_for_payments_client;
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

class ListPaymentMethodsForPaymentsClientRuntime
{
public:
    explicit ListPaymentMethodsForPaymentsClientRuntime(
        ::app::context::AppContext& context
    ) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<::app::model::payments::Payments>
    list_payment_methods_for_payments_client(const core::behavior::CallContext& ctx) const
    {
        const auto input = ListPaymentMethodsForPaymentsClientData{ctx};
        m_context.logger().record_flow("list_payment_methods_for_payments_client");
        m_context.logger()
            .counter("PAYMENT_METHOD_LIST_PAYMENT_METHODS_FOR_PAYMENTS_CLIENT")
            .increment();
        ::app::model::payment_methods::PaymentMethods response{};
        std::vector<::app::model::payment_methods::PaymentMethods> items{};
        for (const auto& record: m_context.repository().list_payment_methods()) {
            if (!input.merchant_id.empty() && record.merchant_id != input.merchant_id) {
                continue;
            }
            ::app::model::payment_methods::PaymentMethods item{};
            item.set_payment_method_token(
                record.get_vault_id().empty() ? record.get_payment_method_id()
                                              : record.get_vault_id()
            );
            ::app::model::payment_methods::GlobalCustomerIdValue customer{};
            customer.value = record.customer_id;
            item.customer_id = std::move(customer);
            ::app::model::payment_methods::PaymentMethodValue method{};
            method.value = record.get_type(.empty() ? std::string{"card"} : record.get_type());
            item.payment_method_type = std::move(method);
            ::app::model::payment_methods::ApiKeys created{};
            created.value = record.created_at;
            item.set_created(created);
            ::app::model::payment_methods::ApiKeys last_used{};
            last_used.value = record.created_at;
            item.set_last_used_at(std::move(last_used));
            items.push_back(std::move(item));
        }
        response.set_customer_payment_methods(items);
        ::app::model::payments::Payments client{};
        client.count = items.size();
        std::vector<::app::model::payments::Payments> methods{};
        methods.reserve(items.size());
        for (const auto& item: items) {
            ::app::model::payments::Payments method{};
            const auto& type = item.payment_method_type;
            method.payment_method = type.value;
            method.payment_method_type = type.value;
            method.enabled = true;
            methods.push_back(std::move(method));
        }
        client.data = std::move(methods);
        return client;
    }

private:
    ::app::context::AppContext& m_context;
    PaymentMethodsRuntimeSupport m_support;
};

} // namespace app::handlers::payment_methods
