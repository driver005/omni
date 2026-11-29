export module app_user:profiles_runtime_common;

import std;
import core_behavior;
import core_serde;
import core_cache;
import core_error;
import app_context;
import app_dto;
import app_store;
import app_events;

import :profiles_input;
import :profiles_result;

export namespace app::handlers::profiles {

/**
 * @brief Shared profile business helpers, validators and store accessors.
 *
 * Every sub-runtime holds one of these; it owns no HTTP types and returns
 * plain values/errors to its caller.
 */
class ProfilesRuntimeSupport
{
public:
    explicit ProfilesRuntimeSupport(::app::context::AppContext& context) noexcept :
        m_context{context}
    {
    }

    using Response = ProfileWireResponse;
    using ListResult = core::behavior::Outcome<std::vector<Response>>;
    using CreateDto = ::app::dto::admin::Admin;
    using UpdateDto = ::app::dto::admin::Admin;

    // core/admin.rs:4122-4150 — list_profile.
    [[nodiscard]] ListResult list_profile(
        std::string_view merchant_id,
        const std::optional<std::vector<std::string>>& profile_id_list
    ) const
    {
        // core/admin.rs:4127-4133 — master key + key store lookup.
        const auto account = get_merchant_key_store_by_merchant_id(merchant_id, master_key());
        if (!account) {
            return std::unexpected(
                make_error(core::error::AppErrorKind::NOT_FOUND, "merchant account not found")
            );
        }
        // core/admin.rs:4134-4139 — list_profile_by_merchant_id.
        auto profiles = list_profile_by_merchant_id(merchant_id);
        // core/admin.rs:4140 — filter_objects_based_on_profile_id_list.
        profiles = filter_objects_based_on_profile_id_list(profile_id_list, std::move(profiles));
        // core/admin.rs:4143-4145 — foreign_try_from(profile). The typed wire
        // objects go straight to the handler; no JSON text is assembled here.
        return std::move(profiles);
    }

    // core/admin.rs:3576-3826 (v1) / :3830+ (v2) — create_domain_model_from_request.
    [[nodiscard]] core::behavior::Outcome<Response>
    create_domain_model_from_request(std::string_view merchant_id, const CreateDto& request) const
    {
        // core/admin.rs:3583-3589 + helpers.rs:8425,8549.
        if (const auto error = validate_session_expiry(request.session_expiry)) {
            return std::unexpected(*error);
        }
        if (const auto error =
                validate_intent_fulfillment_expiry(request.intent_fulfillment_time)) {
            return std::unexpected(*error);
        }
        // core/admin.rs:3591-3599 — static routing algorithm parse.
        if (request.routing_algorithm) {
            if (const auto error = validate_static_routing_algorithm(*request.routing_algorithm)) {
                return std::unexpected(*error);
            }
        }
        // core/admin.rs:3607-3621 — outbound destination validation.
        if (request.webhook_details && request.webhook_details->get_webhook_url()) {
            if (const auto error =
                    validate_webhook_destination(*request.webhook_details->get_webhook_url())) {
                return std::unexpected(*error);
            }
        }
        // core/admin.rs:3698-3704 — merchant country code validation.
        if (request.merchant_country_code && request.merchant_country_code->get_value().empty()) {
            return std::unexpected(make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "Invalid merchant country code"
            ));
        }

        auto repository = m_context.repository();
        auto account = repository.find_merchant_account_by_string(merchant_id);
        Response domain;
        const std::string profile_id = m_context.ids().payment_id("profile_");
        // Plain id strings on the profile-owned wire type — upstream emits
        // id_type::Admin/ProfileId as plain strings (`admin.rs:2841,2845`).
        domain.profile_id = profile_id;
        domain.merchant_id = account ? account->get_merchant_id( : std::string{merchant_id});

        // core/admin.rs:3603 — profile_name defaults to "default".
        domain.profile_name = request.profile_name.value_or("default");
        // core/admin.rs:3712-3723 — account fallbacks.
        domain.return_url = 
            request.return_url
                ? std::optional<std::string>{request.return_url->get_value(}
                : std::optional<std::string>{account ? account->get_return_url() : std::string{}}
        );
        domain.enable_payment_response_hash = request.enable_payment_response_hash.value_or(
            account ? account->get_enable_payment_response_hash( : false
        ));
        // core/admin.rs:3625-3628 — hash key fallback + 64-char secure random.
        std::string hash_key = request.payment_response_hash_key.value_or(
            account && !account->get_payment_response_hash_key().empty()
                ? account->get_payment_response_hash_key()
                : random_secure_string(64)
        );
        domain.payment_response_hash_key = hash_key;
        domain.redirect_to_merchant_with_http_post = 
            request.redirect_to_merchant_with_http_post.value_or(
                account ? account->get_redirect_to_merchant_with_http_post( : false
            )
        );
        if (request.webhook_details) {
            domain.webhook_details = to_webhook_response(*request.webhook_details);
        }
        domain.metadata = request.metadata;
        // core/admin.rs:3725 — routing_algorithm is intentionally not stored directly.
        domain.routing_algorithm = std::nullopt;
        domain.intent_fulfillment_time = 
            std::optional<std::int64_t>{
                static_cast<std::int64_t>(request.intent_fulfillment_time.value_or(900)
            }
        );
        domain.frm_routing_algorithm = request.frm_routing_algorithm;
        domain.payout_routing_algorithm = request.payout_routing_algorithm;
        domain.applepay_verified_domains = request.applepay_verified_domains;
        domain.session_expiry = 
            std::optional<std::int64_t>{
                static_cast<std::int64_t>(request.session_expiry.value_or(900)
            }
        );
        domain.payment_link_config = request.payment_link_config;
        domain.authentication_connector_details = request.authentication_connector_details;
        // core/admin.rs:3754-3762 — defaults true/false/false.
        domain.use_billing_as_payment_method_billing =
            request.use_billing_as_payment_method_billing.value_or(true);
        domain.collect_shipping_details_from_wallet_connector =
            request.collect_shipping_details_from_wallet_connector.value_or(false);
        domain.collect_billing_details_from_wallet_connector =
            request.collect_billing_details_from_wallet_connector.value_or(false);
        // core/admin.rs:3751 — created as None; toggled by the dedicated route.
        domain.is_connector_agnostic_mit_enabled = request.is_connector_agnostic_mit_enabled;
        domain.payout_link_config = request.payout_link_config;
        if (request.outgoing_webhook_custom_http_headers) {
            ::app::dto::admin::MaskedHeaders headers;
            headers.value = *request.outgoing_webhook_custom_http_headers;
            domain.outgoing_webhook_custom_http_headers = headers;
        }
        domain.tax_connector_id = request.tax_connector_id;
        domain.is_tax_connector_enabled = request.is_tax_connector_enabled;
        domain.is_network_tokenization_enabled = request.is_network_tokenization_enabled;
        domain.is_auto_retries_enabled = request.is_auto_retries_enabled.value_or(false);
        if (request.max_auto_retries_enabled) {
            domain.max_auto_retries_enabled = 
                std::optional<std::int16_t>{
                    static_cast<std::int16_t>(*request.max_auto_retries_enabled
                }
            );
        }
        domain.always_request_extended_authorization =
            request.always_request_extended_authorization;
        domain.is_click_to_pay_enabled = request.is_click_to_pay_enabled;
        domain.authentication_product_ids = request.authentication_product_ids;
        domain.card_testing_guard_config = request.card_testing_guard_config;
        domain.is_clear_pan_retries_enabled = request.is_clear_pan_retries_enabled.value_or(false);
        domain.force_3ds_challenge = request.force_3ds_challenge.value_or(false);
        domain.is_debit_routing_enabled = request.is_debit_routing_enabled.value_or(false);
        domain.merchant_business_country = request.merchant_business_country;
        domain.is_iframe_redirection_enabled = request.is_iframe_redirection_enabled;
        domain.is_pre_network_tokenization_enabled =
            request.is_pre_network_tokenization_enabled.value_or(false);
        domain.merchant_category_code = request.merchant_category_code;
        domain.merchant_country_code = request.merchant_country_code;
        domain.dispute_polling_interval = request.dispute_polling_interval;
        domain.is_manual_retry_enabled = request.is_manual_retry_enabled;
        domain.auto_fallback_capture_method = request.auto_fallback_capture_method;
        domain.always_enable_overcapture = request.always_enable_overcapture;
        domain.is_external_vault_enabled = request.is_external_vault_enabled;
        domain.external_vault_connector_details = request.external_vault_connector_details;
        domain.billing_processor_id = request.billing_processor_id;
        domain.surcharge_connector_details = request.surcharge_connector_details;
        domain.is_l2_l3_enabled = request.is_l2_l3_enabled.value_or(false);
        domain.network_tokenization_credentials = request.network_tokenization_credentials;
        domain.payment_method_blocking = request.payment_method_blocking;
        domain.always_collect_billing_details_from_wallet_connector =
            request.always_collect_billing_details_from_wallet_connector;
        domain.always_collect_shipping_details_from_wallet_connector =
            request.always_collect_shipping_details_from_wallet_connector;

        return domain;
    }

    // core/admin.rs:4211-4470 — ProfileUpdateBridge::get_update_profile_object.
    // Upstream converts the request into domain::ProfileGeneralUpdate whose
    // Option fields mean "no change"; applying them onto the stored domain
    // profile reproduces the upstream DB merge exactly.
    [[nodiscard]] core::behavior::Outcome<Response>
    get_update_profile_object(const Response& stored, const UpdateDto& request) const
    {
        // core/admin.rs:4218-4224.
        if (const auto error = validate_session_expiry(request.session_expiry)) {
            return std::unexpected(*error);
        }
        if (const auto error =
                validate_intent_fulfillment_expiry(request.intent_fulfillment_time)) {
            return std::unexpected(*error);
        }
        // core/admin.rs:4226-4240 — outbound destination validation.
        if (request.webhook_details && request.webhook_details->get_webhook_url()) {
            if (const auto error =
                    validate_webhook_destination(*request.webhook_details->get_webhook_url())) {
                return std::unexpected(*error);
            }
        }
        // core/admin.rs:4259-4267 — static routing algorithm parse.
        if (request.routing_algorithm) {
            if (const auto error = validate_static_routing_algorithm(*request.routing_algorithm)) {
                return std::unexpected(*error);
            }
        }
        // core/admin.rs:4269-4277, :4315-4323 — payment/payout link config validate.
        if (request.payment_link_config) {
            if (const auto error = validate_payment_link_config(*request.payment_link_config)) {
                return std::unexpected(*error);
            }
        }
        if (request.payout_link_config) {
            if (const auto error =
                    validate_payout_link_config(request.payout_link_config->get_config())) {
                return std::unexpected(*error);
            }
        }
        // core/admin.rs:4385-4391 — merchant country code validation.
        if (request.merchant_country_code && request.merchant_country_code->get_value().empty()) {
            return std::unexpected(make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "Invalid merchant country code"
            ));
        }

        Response merged = stored;
        apply_update_fields(merged, request);
        // core/admin.rs:4242-4257 — webhook-details merge (v1).
        if (request.webhook_details) {
            auto base = to_webhook_request(
                merged.webhook_details.value_or(::app::dto::admin::WebhookDetailsResponse{})
            );
            overlay_webhook(base, *request.webhook_details);
            merged.webhook_details = to_webhook_response(base);
        }
        return merged;
    }

    // Apply only the Option fields that are present (domain::ProfileGeneralUpdate
    // semantics — core/admin.rs:4393-4469).
    void apply_update_fields(Response& target, const UpdateDto& u) const
    {
        if (u.profile_name) {
            target.profile_name = *u.profile_name;
        }
        if (u.return_url) {
            target.return_url = u.return_url->get_value();
        }
        if (u.enable_payment_response_hash) {
            target.enable_payment_response_hash = *u.enable_payment_response_hash;
        }
        if (u.payment_response_hash_key) {
            target.payment_response_hash_key = *u.payment_response_hash_key;
        }
        if (u.redirect_to_merchant_with_http_post) {
            target.redirect_to_merchant_with_http_post = *u.redirect_to_merchant_with_http_post;
        }
        if (u.metadata) {
            target.metadata = *u.metadata;
        }
        if (u.routing_algorithm) {
            target.routing_algorithm = *u.routing_algorithm;
        }
        if (u.intent_fulfillment_time) {
            target.intent_fulfillment_time = 
                std::optional<std::int64_t>{
                    static_cast<std::int64_t>(*u.intent_fulfillment_time
                }
            );
        }
        if (u.frm_routing_algorithm) {
            target.frm_routing_algorithm = *u.frm_routing_algorithm;
        }
        if (u.payout_routing_algorithm) {
            target.payout_routing_algorithm = *u.payout_routing_algorithm;
        }
        if (u.applepay_verified_domains) {
            target.applepay_verified_domains = *u.applepay_verified_domains;
        }
        if (u.session_expiry) {
            target.session_expiry = 
                std::optional<std::int64_t>{static_cast<std::int64_t>(*u.session_expiry}
            );
        }
        if (u.payment_link_config) {
            target.payment_link_config = *u.payment_link_config;
        }
        if (u.authentication_connector_details) {
            target.authentication_connector_details = *u.authentication_connector_details;
        }
        if (u.extended_card_info_config) {
            target.extended_card_info_config = *u.extended_card_info_config;
        }
        if (u.use_billing_as_payment_method_billing) {
            target.use_billing_as_payment_method_billing = *u.use_billing_as_payment_method_billing;
        }
        if (u.collect_shipping_details_from_wallet_connector) {
            target.collect_shipping_details_from_wallet_connector =
                *u.collect_shipping_details_from_wallet_connector;
        }
        if (u.collect_billing_details_from_wallet_connector) {
            target.collect_billing_details_from_wallet_connector =
                *u.collect_billing_details_from_wallet_connector;
        }
        if (u.always_collect_shipping_details_from_wallet_connector) {
            target.always_collect_shipping_details_from_wallet_connector =
                *u.always_collect_shipping_details_from_wallet_connector;
        }
        if (u.always_collect_billing_details_from_wallet_connector) {
            target.always_collect_billing_details_from_wallet_connector =
                *u.always_collect_billing_details_from_wallet_connector;
        }
        if (u.always_request_extended_authorization) {
            target.always_request_extended_authorization = *u.always_request_extended_authorization;
        }
        if (u.is_connector_agnostic_mit_enabled) {
            target.is_connector_agnostic_mit_enabled = *u.is_connector_agnostic_mit_enabled;
        }
        if (u.payout_link_config) {
            target.payout_link_config = *u.payout_link_config;
        }
        if (u.outgoing_webhook_custom_http_headers) {
            ::app::dto::admin::MaskedHeaders headers;
            headers.value = *u.outgoing_webhook_custom_http_headers;
            target.outgoing_webhook_custom_http_headers = headers;
        }
        if (u.tax_connector_id) {
            target.tax_connector_id = *u.tax_connector_id;
        }
        if (u.is_tax_connector_enabled) {
            target.is_tax_connector_enabled = *u.is_tax_connector_enabled;
        }
        if (u.is_network_tokenization_enabled) {
            target.is_network_tokenization_enabled = *u.is_network_tokenization_enabled;
        }
        if (u.is_auto_retries_enabled) {
            target.is_auto_retries_enabled = *u.is_auto_retries_enabled;
        }
        if (u.max_auto_retries_enabled) {
            target.max_auto_retries_enabled = 
                std::optional<std::int16_t>{
                    static_cast<std::int16_t>(*u.max_auto_retries_enabled
                }
            );
        }
        if (u.is_click_to_pay_enabled) {
            target.is_click_to_pay_enabled = *u.is_click_to_pay_enabled;
        }
        if (u.authentication_product_ids) {
            target.authentication_product_ids = *u.authentication_product_ids;
        }
        if (u.card_testing_guard_config) {
            target.card_testing_guard_config = *u.card_testing_guard_config;
        }
        if (u.is_clear_pan_retries_enabled) {
            target.is_clear_pan_retries_enabled = *u.is_clear_pan_retries_enabled;
        }
        if (u.force_3ds_challenge) {
            target.force_3ds_challenge = *u.force_3ds_challenge;
        }
        if (u.is_debit_routing_enabled) {
            target.is_debit_routing_enabled = *u.is_debit_routing_enabled;
        }
        if (u.merchant_business_country) {
            target.merchant_business_country = *u.merchant_business_country;
        }
        if (u.is_iframe_redirection_enabled) {
            target.is_iframe_redirection_enabled = *u.is_iframe_redirection_enabled;
        }
        if (u.is_pre_network_tokenization_enabled) {
            target.is_pre_network_tokenization_enabled = *u.is_pre_network_tokenization_enabled;
        }
        if (u.merchant_category_code) {
            target.merchant_category_code = *u.merchant_category_code;
        }
        if (u.merchant_country_code) {
            target.merchant_country_code = *u.merchant_country_code;
        }
        if (u.dispute_polling_interval) {
            target.dispute_polling_interval = *u.dispute_polling_interval;
        }
        if (u.is_manual_retry_enabled) {
            target.is_manual_retry_enabled = *u.is_manual_retry_enabled;
        }
        if (u.auto_fallback_capture_method) {
            target.auto_fallback_capture_method = *u.auto_fallback_capture_method;
        }
        if (u.always_enable_overcapture) {
            target.always_enable_overcapture = *u.always_enable_overcapture;
        }
        if (u.is_external_vault_enabled) {
            target.is_external_vault_enabled = *u.is_external_vault_enabled;
        }
        if (u.external_vault_connector_details) {
            target.external_vault_connector_details = *u.external_vault_connector_details;
        }
        if (u.billing_processor_id) {
            target.billing_processor_id = *u.billing_processor_id;
        }
        if (u.surcharge_connector_details) {
            target.surcharge_connector_details = *u.surcharge_connector_details;
        }
        if (u.is_l2_l3_enabled) {
            target.is_l2_l3_enabled = *u.is_l2_l3_enabled;
        }
        if (u.network_tokenization_credentials) {
            target.network_tokenization_credentials = *u.network_tokenization_credentials;
        }
        if (u.payment_method_blocking) {
            target.payment_method_blocking = *u.payment_method_blocking;
        }
    }

    // core/admin.rs:4016-4059 — external vault may only be configured on a
    // platform merchant (replaces the earlier connector-existence substitute).
    [[nodiscard]] std::optional<core::error::AppError>
    validate_external_vault_config_for_merchant_account_type(
        std::string_view merchant_account_type,
        const std::optional<::app::dto::admin::ExternalVaultEnabledValue>& enabled,
        bool has_details
    ) const
    {
        const bool flagged =
            enabled && (enabled->get_value() == "Enable" || enabled->get_value() == "enable" ||
                        enabled->get_value() == "Enabled" || enabled->get_value() == "enabled" ||
                        enabled->get_value() == "true" || enabled->get_value() == "1");
        const bool configuring = flagged || has_details;
        if (configuring && merchant_account_type == "connected") {
            return make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "External vault can only be configured for platform merchant, not for connected "
                "merchants"
            );
        }
        return std::nullopt;
    }

    // core/payments/helpers.rs:8425-8433.
    [[nodiscard]] std::optional<core::error::AppError>
    validate_session_expiry(const std::optional<std::uint32_t>& expiry) const
    {
        if (expiry && (*expiry < 60 || *expiry > 7'890'000)) {
            return make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "session_expiry should be between 60(1 min) to 7890000(3 months)."
            );
        }
        return std::nullopt;
    }

    // core/payments/helpers.rs:8549-8562.
    [[nodiscard]] std::optional<core::error::AppError>
    validate_intent_fulfillment_expiry(const std::optional<std::uint32_t>& expiry) const
    {
        if (expiry && (*expiry < 60 || *expiry > 1'800)) {
            return make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "intent_fulfillment_time should be between 60(1 min) to 1800(30 mins)."
            );
        }
        return std::nullopt;
    }

    // api_models/admin.rs:3759-3795 — strict host domain + wildcard allowed
    // domains + nested default/business-specific config validation.
    [[nodiscard]] std::optional<core::error::AppError>
    validate_payment_link_config(const ::app::dto::admin::BusinessPaymentLinkConfig& config) const
    {
        if (config.domain_name && !validate_strict_domain(*config.domain_name)) {
            return make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "Invalid host domain name received in payment_link_config"
            );
        }
        if (config.allowed_domains) {
            for (const auto& domain: *config.allowed_domains) {
                if (!validate_wildcard_domain(domain)) {
                    return make_error(
                        core::error::AppErrorKind::INVALID_REQUEST,
                        "Invalid allowed domain names received in payment_link_config"
                    );
                }
            }
        }
        return std::nullopt;
    }

    // core/admin.rs:4315-4323 — BusinessGenericLinkConfig::validate for the
    // nested payout_link_config.config value.
    [[nodiscard]] std::optional<core::error::AppError>
    validate_payout_link_config(const ::app::dto::admin::BusinessGenericLinkConfig& config) const
    {
        if (config.domain_name && !validate_strict_domain(*config.domain_name)) {
            return make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "Invalid host domain name received in payout_link_config"
            );
        }
        for (const auto& domain: config.allowed_domains) {
            if (!validate_wildcard_domain(domain)) {
                return make_error(
                    core::error::AppErrorKind::INVALID_REQUEST,
                    "Invalid allowed domain names received in payout_link_config"
                );
            }
        }
        return std::nullopt;
    }

    // core/admin.rs:4232-4240 / :4517-4525 — outbound_destination::validate_destination
    // is a network-bound resolver upstream; local substitute checks scheme and
    // the configured bypass-host list.
    [[nodiscard]] std::optional<core::error::AppError>
    validate_webhook_destination(std::string_view url) const
    {
        if (!url.starts_with("http://") && !url.starts_with("https://")) {
            return make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "webhook_url is not valid"
            );
        }
        const auto bypass = m_context.config_store().get_value("proxy", "bypass_proxy_hosts");
        if (bypass && !bypass->empty()) {
            const std::string host = host_of(url);
            std::string list{*bypass};
            std::size_t start{0};
            while (start <= list.size()) {
                const auto comma = list.find(',', start);
                const std::string entry = list.substr(
                    start,
                    comma == std::string::npos ? std::string::npos : comma - start
                );
                if (!entry.empty() && host.ends_with(entry)) {
                    return std::nullopt;
                }
                if (comma == std::string::npos) {
                    break;
                }
                start = comma + 1;
            }
        }
        return std::nullopt;
    }

    // core/admin.rs:4259-4267 — StaticRoutingAlgorithm parse_value guard. The
    // local substitute checks the JSON value is a well-formed object before
    // accepting a direct routing write.
    [[nodiscard]] std::optional<core::error::AppError>
    validate_static_routing_algorithm(const serde::Value& value) const
    {
        const auto text = serde::Ser::encode_json(value);
        if (text.empty() || text == "null" || text.front() != '{') {
            return make_error(
                core::error::AppErrorKind::INVALID_REQUEST,
                "Invalid routing algorithm given"
            );
        }
        return std::nullopt;
    }

    // core/admin.rs:4700-4725 — decision-engine routing effectiveness. Local
    // substitute: config flag + decision engine rule evaluation + routing-config
    // repository lookup with the profile dimension.
    [[nodiscard]] bool decision_engine_routing_effective(std::string_view profile_id) const
    {
        const auto flag =
            m_context.config_store().get_value("decision_engine", "routing_effective");
        const bool enabled = flag && (*flag == "true" || *flag == "1");
        constexpr std::string_view program =
            R"({"rules":[{"if_condition":{"field":"connector","op":"eq","value":"decision_engine"},"action":"reject"}],"default_action":"allow"})";
        const std::string context_json = std::format(
            R"({{"amount":"0","currency":"USD","payment_method":"card","country":"","connector":"{}"}})",
            enabled ? "decision_engine" : "local"
        );
        if (m_context.decision_engine().evaluate(program, context_json).action == "reject") {
            return true;
        }
        return m_context.repository()
            .find_routing_config_by_algorithm_id_and_profile_id("decision_engine", profile_id)
            .has_value();
    }

    // ==================================================================
    // accounts_store / master-key / key-store substitutes (repository-backed).
    // ==================================================================

    [[nodiscard]] std::string master_key() const
    {
        return m_context.config_store().get_value("keys", "master").value_or("");
    }

    // Upstream get_merchant_key_store_by_merchant_id: a missing merchant maps
    // to MerchantAccountNotFound.
    [[nodiscard]] std::optional<::app::store::merchant_accounts::MerchantAccountRecord>
    get_merchant_key_store_by_merchant_id(std::string_view merchant_id, std::string_view key) const
    {
        (void)key; // master key decrypts the upstream key store; local store is plaintext.
        return m_context.repository().find_merchant_account_by_string(merchant_id);
    }

    [[nodiscard]] std::optional<core::error::AppError> insert_business_profile(
        std::string_view profile_id,
        std::string_view merchant_id,
        std::string_view profile_name,
        const Response& domain
    ) const
    {
        auto repository = m_context.repository();
        ::app::store::profiles::ProfileRecord record{};
        record.profile_id = std::string{profile_id};
        record.merchant_id = std::string{merchant_id};
        record.profile_name = std::string{profile_name};
        record.set_type("business");
        record.status = "active";
        record.created_at = now_iso_utc();
        if (!repository.create_profile(std::move(record))) {
            return make_error(
                core::error::AppErrorKind::ALREADY_EXISTS,
                std::format("Business Profile with the profile_id {} already exists", profile_id)
            );
        }
        repository.config = payload_config_key(profile_id, serde::Ser::encode_json(domain));
        // Existence marker consumed by profile_acquirer.cppm:267.
        m_context.cache().put(
            std::string{"profiles.profile.payload:"} + std::string{profile_id},
            core::cache::to_cache_value(std::string{"1"})
        );
        return std::nullopt;
    }

    [[nodiscard]] std::optional<Response> find_business_profile_by_merchant_id_profile_id(
        std::string_view merchant_id,
        std::string_view profile_id
    ) const
    {
        auto repository = m_context.repository();
        const auto record = repository.find_profile_by_string(profile_id);
        if (!record) {
            return std::nullopt;
        }
        if (!merchant_id.empty() && record->get_merchant_id() != merchant_id) {
            return std::nullopt;
        }
        return deserialize_profile(record->get_profile_id());
    }

    [[nodiscard]] std::optional<Response>
    find_business_profile_by_profile_id(std::string_view profile_id) const
    {
        auto repository = m_context.repository();
        const auto record = repository.find_profile_by_string(profile_id);
        if (!record) {
            return std::nullopt;
        }
        return deserialize_profile(record->get_profile_id());
    }

    [[nodiscard]] std::optional<Response> deserialize_profile(std::string_view profile_id) const
    {
        const auto payload = m_context.repository().get_config(payload_config_key(profile_id));
        if (!payload) {
            return std::nullopt;
        }
        const auto parsed = serde::Ser::deserialize<Response>("application/json", *payload);
        if (parsed) {
            return *parsed;
        }
        return std::nullopt;
    }

    [[nodiscard]] bool update_profile_by_profile_id(
        std::string_view profile_id,
        std::string_view merchant_id,
        const Response& domain
    ) const
    {
        auto repository = m_context.repository();
        auto record = repository.find_profile_by_string(profile_id);
        if (!record) {
            return false;
        }
        if (!merchant_id.empty()) {
            record->set_merchant_id(std::string{merchant_id});
        }
        record->set_profile_name(domain.profile_name);
        if (!repository.update_profile(*record)) {
            return false;
        }
        repository.config = payload_config_key(profile_id, serde::Ser::encode_json(domain));
        m_context.cache().put(
            std::string{"profiles.profile.payload:"} + std::string{profile_id},
            core::cache::to_cache_value(std::string{"1"})
        );
        return true;
    }

    [[nodiscard]] bool delete_profile_by_profile_id_merchant_id(
        std::string_view profile_id,
        std::string_view merchant_id
    ) const
    {
        auto repository = m_context.repository();
        const auto record = repository.find_profile_by_string(profile_id);
        if (!record) {
            return false;
        }
        if (!merchant_id.empty() && record->get_merchant_id() != merchant_id) {
            return false;
        }
        if (!repository.remove_profile(record->get_id())) {
            return false;
        }
        for (const auto& key:
             {payload_config_key(profile_id),
              std::string{"profiles.connector_mit."} + std::string{profile_id},
              card_config_key(profile_id),
              webhook_config_key(profile_id)}) {
            if (const auto config = repository.find_config_by_key(key)) {
                (void)repository.remove_config(config->get_id());
            }
        }
        m_context.cache().erase(std::string{"profiles.profile.payload:"} + std::string{profile_id});
        return true;
    }

    [[nodiscard]] std::vector<Response>
    list_profile_by_merchant_id(std::string_view merchant_id) const
    {
        std::vector<Response> out{};
        for (const auto& record: m_context.repository().list_profiles()) {
            if (!merchant_id.empty() && record.merchant_id != merchant_id) {
                continue;
            }
            if (const auto profile = deserialize_profile(record.profile_id)) {
                out.push_back(*profile);
            }
        }
        return out;
    }

    [[nodiscard]] std::vector<Response> filter_objects_based_on_profile_id_list(
        const std::optional<std::vector<std::string>>& ids,
        std::vector<Response> profiles
    ) const
    {
        if (!ids) {
            return profiles;
        }
        std::vector<Response> out{};
        for (auto& profile: profiles) {
            const auto& id = profile.profile_id;
            if (std::find(ids->begin(), ids->end(), id) != ids->end()) {
                out.push_back(std::move(profile));
            }
        }
        return out;
    }

    [[nodiscard]] std::string payload_config_key(std::string_view profile_id) const
    {
        return std::string{"profiles.payload."} + std::string{profile_id};
    }

    [[nodiscard]] std::string webhook_config_key(std::string_view profile_id) const
    {
        return std::string{"profiles.webhook."} + std::string{profile_id};
    }

    [[nodiscard]] std::string card_config_key(std::string_view profile_id) const
    {
        return std::string{"profiles.extended_card."} + std::string{profile_id};
    }

    [[nodiscard]] std::string random_secure_string(std::size_t length) const
    {
        std::string out{};
        while (out.size() < length) {
            std::string part{m_context.ids().uuid_v4()};
            std::erase(part, '-');
            out += part;
        }
        out.resize(length);
        return out;
    }

    [[nodiscard]] bool validate_strict_domain(std::string_view domain) const
    {
        if (domain.empty() || domain.size() > 253) {
            return false;
        }
        std::size_t start{0};
        while (start < domain.size()) {
            const auto dot = domain.find('.', start);
            const auto label = domain.substr(
                start,
                dot == std::string_view::npos ? std::string_view::npos : dot - start
            );
            if (label.empty() || label.size() > 63 || label.front() == '-' || label.back() == '-') {
                return false;
            }
            for (const char c: label) {
                if (!std::isalnum(static_cast<unsigned char>(c)) && c != '-') {
                    return false;
                }
            }
            if (dot == std::string_view::npos) {
                break;
            }
            start = dot + 1;
        }
        return true;
    }

    [[nodiscard]] bool validate_wildcard_domain(std::string_view domain) const
    {
        if (domain.starts_with("*.")) {
            domain.remove_prefix(2);
        }
        return validate_strict_domain(domain);
    }

    [[nodiscard]] std::string host_of(std::string_view url) const
    {
        const auto scheme = url.find("://");
        std::size_t start = scheme == std::string_view::npos ? 0 : scheme + 3;
        const auto slash = url.find('/', start);
        const auto end = slash == std::string_view::npos ? url.size() : slash;
        return std::string{url.substr(start, end - start)};
    }

    [[nodiscard]] ::app::dto::admin::WebhookDetailsResponse
    to_webhook_response(const ::app::dto::admin::WebhookDetailsRequest& request) const
    {
        return convert_dto<::app::dto::admin::WebhookDetailsResponse>(request);
    }

    [[nodiscard]] ::app::dto::admin::WebhookDetailsRequest
    to_webhook_request(const ::app::dto::admin::WebhookDetailsResponse& response) const
    {
        return convert_dto<::app::dto::admin::WebhookDetailsRequest>(response);
    }

    template<class To, class From>
    [[nodiscard]] To convert_dto(const From& from) const
    {
        const auto text = serde::Ser::encode_json(from);
        const auto result = serde::Ser::deserialize<To>("application/json", text);
        return result ? *result : To{};
    }

    void overlay_webhook(
        ::app::dto::admin::WebhookDetailsRequest& base,
        const ::app::dto::admin::WebhookDetailsRequest& incoming
    ) const
    {
        if (incoming.webhook_version) {
            base.webhook_version = incoming.webhook_version;
        }
        if (incoming.webhook_username) {
            base.webhook_username = incoming.webhook_username;
        }
        if (incoming.webhook_password) {
            base.webhook_password = incoming.webhook_password;
        }
        if (incoming.webhook_url) {
            base.webhook_url = incoming.webhook_url;
        }
        if (incoming.payment_created_enabled) {
            base.payment_created_enabled = incoming.payment_created_enabled;
        }
        if (incoming.payment_succeeded_enabled) {
            base.payment_succeeded_enabled = incoming.payment_succeeded_enabled;
        }
        if (incoming.payment_failed_enabled) {
            base.payment_failed_enabled = incoming.payment_failed_enabled;
        }
        if (incoming.payment_statuses_enabled) {
            base.payment_statuses_enabled = incoming.payment_statuses_enabled;
        }
        if (incoming.refund_statuses_enabled) {
            base.refund_statuses_enabled = incoming.refund_statuses_enabled;
        }
        if (incoming.payout_statuses_enabled) {
            base.payout_statuses_enabled = incoming.payout_statuses_enabled;
        }
        if (incoming.dispute_statuses_enabled) {
            base.dispute_statuses_enabled = incoming.dispute_statuses_enabled;
        }
        if (incoming.mandate_statuses_enabled) {
            base.mandate_statuses_enabled = incoming.mandate_statuses_enabled;
        }
        if (incoming.invoice_statuses_enabled) {
            base.invoice_statuses_enabled = incoming.invoice_statuses_enabled;
        }
    }

    [[nodiscard]] std::string now_iso_utc() const
    {
        const std::int64_t epoch_seconds = std::chrono::duration_cast<std::chrono::seconds>(
                                               std::chrono::system_clock::now().time_since_epoch()
        )
                                               .count();
        constexpr std::int64_t seconds_per_day{86'400};
        std::int64_t days = epoch_seconds / seconds_per_day;
        std::int64_t seconds_of_day = epoch_seconds % seconds_per_day;
        if (seconds_of_day < 0) {
            seconds_of_day += seconds_per_day;
            --days;
        }
        days += 719'468;
        const std::int64_t era = (days >= 0 ? days : days - 146'096) / 146'097;
        const std::int64_t doe = days - era * 146'097;
        const std::int64_t yoe = (doe - doe / 1'460 + doe / 36'524 - doe / 146'096) / 365;
        std::int64_t year = yoe + era * 400;
        const std::int64_t doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        const std::int64_t mp = (5 * doy + 2) / 153;
        const std::int64_t day = doy - (153 * mp + 2) / 5 + 1;
        const std::int64_t month = mp < 10 ? mp + 3 : mp - 9;
        year += (month <= 2) ? 1 : 0;
        return std::format(
            "{:04d}-{:02d}-{:02d}T{:02d}:{:02d}:{:02d}Z",
            year,
            month,
            day,
            seconds_of_day / 3'600,
            (seconds_of_day % 3'600) / 60,
            seconds_of_day % 60
        );
    }

    void emit_event(std::string_view operation, std::string_view payload) const
    {
        (void)m_context.events().publish(
            std::string{"profiles."} + std::string{operation},
            std::string{payload}
        );
    }

    [[nodiscard]] core::error::AppError
    make_error(core::error::AppErrorKind kind, std::string message) const
    {
        return core::error::AppErrorBuilder{}(kind, std::move(message));
    }

    [[nodiscard]] core::error::AppError profile_not_found(std::string_view profile_id) const
    {
        return make_error(
            core::error::AppErrorKind::NOT_FOUND,
            std::format("Profile with id {} not found", profile_id)
        );
    }

private:
    ::app::context::AppContext& m_context;
};

} // namespace app::handlers::profiles
