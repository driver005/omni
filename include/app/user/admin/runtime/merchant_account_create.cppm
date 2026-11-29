export module app_user:admin_runtime_merchant_account_create;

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

class MerchantAccountCreateRuntime
{
public:
    explicit MerchantAccountCreateRuntime(::app::context::AppContext& context) noexcept :
        m_context{context},
        m_support{context}
    {
    }

    [[nodiscard]] core::behavior::Outcome<::app::dto::admin::Admin>
    create(const ::app::dto::admin::Admin& request, const ::core::behavior::CallContext& ctx) const
    {
        std::string merchant_id{request.merchant_id.value};
        if (merchant_id.empty()) {
            merchant_id = "merchant_" + m_support.uuid_simple();
        }
        if (m_context.repository().find_merchant_account_by_string(merchant_id).has_value()) {
            return std::unexpected{core::error::AppErrorBuilder{}(
                core::error::AppErrorKind::ALREADY_EXISTS,
                "The merchant account with the specified details already exists in our records"
            )};
        }
        if (const auto duplicate =
                m_support.acquire_operation_lock("merchant_account_create", merchant_id)) {
            return std::unexpected{*duplicate};
        }
        std::string organization_id{ctx_string(ctx, "organization_id")};
        if (organization_id.empty() && request.organization_id.has_value()) {
            organization_id = request.organization_id->get_value();
        }

        const std::string simple_uuid{m_support.uuid_simple()};
        const std::string env_prefix{
            m_context.config_store().get_value("env", "prefix").value_or("test")
        };
        const ::app::crypto::SecretString publishable_key{
            std::format("pk_{}_{}", env_prefix, simple_uuid)
        };
        const std::string locker_id{simple_uuid};
        const std::string response_hash{
            ::app::crypto::KeyedHasher{"admin.publishable_key"}.hash(publishable_key.value())
        };
        const std::string aes_key{m_context.ids().key_id()};
        m_context.key_store()
            .put("merchant_aes", merchant_id, "AES-256", ::app::crypto::SecretString{aes_key});
        m_context.key_store().put(
            "merchant_locker",
            merchant_id,
            "AES-256-wrap",
            ::app::crypto::SecretString{::app::crypto::AesWrap{}.encrypt(locker_id, aes_key)}
        );

        ::app::store::merchant_accounts::MerchantAccountRecord record;
        record.merchant_id = merchant_id;
        record.merchant_name = request.merchant_name.value_or("");
        record.organization_id = organization_id;
        if (request.parent_merchant_id.has_value()) {
            record.parent_merchant_id = request.parent_merchant_id->get_value();
        }
        if (request.return_url.has_value()) {
            record.return_url = request.return_url->get_value();
        }
        record.publishable_key = publishable_key.value();
        record.locker_id = locker_id;
        record.payment_response_hash_key = response_hash;
        record.sub_merchants_enabled = request.sub_merchants_enabled.value_or(false);
        record.enable_payment_response_hash = request.enable_payment_response_hash.value_or(false);
        record.redirect_to_merchant_with_http_post =
            request.redirect_to_merchant_with_http_post.value_or(false);
        if (request.merchant_account_type.has_value()) {
            record.merchant_account_type = request.merchant_account_type->get_value();
        }
        const auto saved = m_context.repository().save_merchant_account(std::move(record));
        m_support.release_operation_lock("merchant_account_create", merchant_id);

        ::app::dto::admin::Admin response;
        response.merchant_id = m_support.merchant_id_value(saved.merchant_id);
        response.merchant_name = m_support.encryptable_name(saved.merchant_name);
        response.organization_id = m_support.organization_id_value(saved.organization_id);
        if (!saved.return_url.empty()) {
            response.return_url = saved.return_url;
        }
        if (!saved.publishable_key.empty()) {
            response.publishable_key = saved.publishable_key;
        }
        if (!saved.locker_id.empty()) {
            response.locker_id = saved.locker_id;
        }
        response.sub_merchants_enabled = saved.sub_merchants_enabled;
        response.enable_payment_response_hash = saved.enable_payment_response_hash;
        response.redirect_to_merchant_with_http_post = saved.redirect_to_merchant_with_http_post;
        if (!saved.payment_response_hash_key.empty()) {
            response.payment_response_hash_key = saved.payment_response_hash_key;
        }

        m_context.logger().record_flow("merchant_account_create");
        m_context.logger().counter("admin.merchant_account_create").increment();
        m_context.events().publish("merchant_account.created", serde::Ser::encode_json(response));
        return std::move(response);
    }

private:
    ::app::context::AppContext& m_context;
    AdminRuntimeSupport m_support;
};

} // namespace app::handlers::admin
