export module app_payment:cards_info_runtime_common;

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
import app_metrics;
import app_store;

export namespace app::handlers::cards_info {

using AppError = ::core::error::AppError;
using AppErrorKind = ::core::error::AppErrorKind;
using CardInfoRecord = ::app::store::cards_info::CardInfoRecord;
using CardsInfo = ::app::model::cards_info::CardsInfo;
using CardsInfo = ::app::model::cards_info::CardsInfo;
using CardsInfo = ::app::model::cards_info::CardsInfo;
using CardsInfo = ::app::model::cards_info::CardsInfo;
using CardsInfo = ::app::model::cards_info::CardsInfo;

/**
 * @brief Shared business helpers for the cards-info sub-runtimes.
 *
 * Holds the upstream ApiErrorResponse wire mapping, payment-intent client-secret
 * verification, the local cache-backed response substitute and the DTO/store
 * mappers. No HTTP types live here.
 */
class CardsInfoRuntimeSupport
{
public:
    explicit CardsInfoRuntimeSupport(::app::context::AppContext& context) noexcept :
        m_context{context}
    {
    }

    // ── Upstream ApiErrorResponse wire mapping ──────────────────────────────────
    // hyperswitch_domain_models/src/errors/api_error_response.rs:586-688, 459-461, 599-605.

    [[nodiscard]] AppError
    make_error(AppErrorKind kind, std::string message, std::string wire_name = {}) const
    {
        auto error = ::core::error::AppErrorBuilder{}.operator()(kind, std::move(message));
        if (!wire_name.empty()) {
            error.set_kind_name(std::move(wire_name));
        }
        return error;
    }

    [[nodiscard]] AppError invalid_request_data(std::string_view message) const
    {
        // InvalidRequestData -> IR_6, Unprocessable (api_error_response.rs:586-588).
        return make_error(
            AppErrorKind::VALIDATION_FAILED,
            std::string{message},
            "InvalidRequestData"
        );
    }

    [[nodiscard]] AppError invalid_card_iin_length() const
    {
        // InvalidCardIinLength -> IR_32, BadRequest (api_error_response.rs:670-671).
        return make_error(
            AppErrorKind::INVALID_REQUEST,
            "The provided card IIN length is invalid, please provide an IIN with 6 digits",
            "InvalidCardIinLength"
        );
    }

    [[nodiscard]] AppError invalid_card_iin() const
    {
        // InvalidCardIin -> IR_31, BadRequest (api_error_response.rs:670).
        return make_error(
            AppErrorKind::INVALID_REQUEST,
            "The provided card IIN does not exist",
            "InvalidCardIin"
        );
    }

    [[nodiscard]] AppError generic_duplicate_error(std::string_view message) const
    {
        // GenericDuplicateError -> IR_38, BadRequest (api_error_response.rs:687-689).
        return make_error(
            AppErrorKind::INVALID_REQUEST,
            std::string{message},
            "GenericDuplicateError"
        );
    }

    [[nodiscard]] AppError generic_not_found_error(std::string_view message) const
    {
        // GenericNotFoundError -> IR_37, NotFound (api_error_response.rs:684-686).
        return make_error(AppErrorKind::NOT_FOUND, std::string{message}, "GenericNotFoundError");
    }

    [[nodiscard]] AppError precondition_failed(std::string_view message) const
    {
        // PreconditionFailed -> IR_16, BadRequest (api_error_response.rs:626-628).
        return make_error(
            AppErrorKind::INVALID_REQUEST,
            std::string{message},
            "PreconditionFailed"
        );
    }

    [[nodiscard]] AppError invalid_data_value(std::string_view field_name) const
    {
        // InvalidDataValue -> IR_7, BadRequest (api_error_response.rs:589-593).
        return make_error(
            AppErrorKind::INVALID_REQUEST,
            "Invalid value provided: " + std::string{field_name},
            "InvalidDataValue"
        );
    }

    [[nodiscard]] AppError payment_not_found() const
    {
        // PaymentNotFound -> HE_2, NotFound (api_error_response.rs:459-461).
        return make_error(
            AppErrorKind::NOT_FOUND,
            "Payment does not exist in our records",
            "PaymentNotFound"
        );
    }

    [[nodiscard]] AppError client_secret_invalid() const
    {
        // ClientSecretInvalid -> IR_9, BadRequest (api_error_response.rs:604-606).
        return make_error(
            AppErrorKind::INVALID_REQUEST,
            "The client_secret provided does not match the client_secret associated with the "
            "Payment",
            "ClientSecretInvalid"
        );
    }

    [[nodiscard]] AppError client_secret_expired() const
    {
        // ClientSecretExpired -> IR_8, BadRequest (api_error_response.rs:599-603).
        return make_error(
            AppErrorKind::INVALID_REQUEST,
            "The provided client_secret has expired",
            "ClientSecretExpired"
        );
    }

    [[nodiscard]] AppError internal_server_error(std::string_view message) const
    {
        return make_error(
            AppErrorKind::INTERNAL_ERROR,
            std::string{message},
            "InternalServerError"
        );
    }

    [[nodiscard]] std::string now_stamp() const
    {
        return std::to_string(now_seconds());
    }

    [[nodiscard]] std::int64_t now_seconds() const
    {
        return std::chrono::duration_cast<std::chrono::seconds>(
                   std::chrono::system_clock::now().time_since_epoch()
        )
            .count();
    }

    // ── core/cards_info.rs:24-29 verify_iin_length ──────────────────────────────

    [[nodiscard]] std::optional<AppError> verify_iin_length(std::string_view card_iin) const
    {
        const bool in_range = card_iin.size() == 6 || card_iin.size() == 8;
        if (in_range) {
            return std::nullopt;
        }
        return invalid_card_iin_length();
    }

    // ── core/payments/helpers.rs:5172-5177 get_payment_id_from_client_secret ────

    [[nodiscard]] std::optional<AppError>
    get_payment_id_from_client_secret(std::string_view secret, std::string& payment_id) const
    {
        const auto pos = secret.rfind("_secret_");
        if (pos == std::string_view::npos) {
            return client_secret_invalid();
        }
        payment_id = std::string{secret.substr(0, pos)};
        if (payment_id.empty()) {
            return invalid_data_value("payment_id");
        }
        return std::nullopt;
    }

    // ── local store accessors for the payment intent's client secret/expiry ──────
    // The in-process PaymentIntentRecord has no dedicated client_secret /
    // session_expiry columns, so the upstream fields are read from its metadata
    // JSON (local in-process substitute for the upstream DB columns).

    [[nodiscard]] std::optional<serde::Value> metadata_field(
        const ::app::store::payments::PaymentIntentRecord& intent,
        std::string_view key
    ) const
    {
        const auto meta = serde::Ser::decode_generic("application/json", intent.get_metadata());
        if (!meta) {
            return std::nullopt;
        }
        const auto* object = std::get_if<serde::Value::Object>(&meta->get());
        if (object == nullptr) {
            return std::nullopt;
        }
        const auto field = object->get(std::string{key});
        if (!field) {
            return std::nullopt;
        }
        return std::optional<serde::Value>{field.value()};
    }

    [[nodiscard]] std::optional<std::string>
    intent_client_secret(const ::app::store::payments::PaymentIntentRecord& intent) const
    {
        const auto field = metadata_field(intent, "client_secret");
        if (!field) {
            return std::nullopt;
        }
        if (const auto* text = std::get_if<std::string>(&field->get())) {
            return std::optional<std::string>{*text};
        }
        return std::nullopt;
    }

    [[nodiscard]] std::optional<std::int64_t> json_integer(const serde::Value& value) const
    {
        if (const auto* number = std::get_if<std::int64_t>(&value.get())) {
            return *number;
        }
        if (const auto* number = std::get_if<double>(&value.get())) {
            return static_cast<std::int64_t>(*number);
        }
        if (const auto* text = std::get_if<std::string>(&value.get())) {
            std::int64_t parsed{};
            const auto result = std::from_chars(text->data(), text->data() + text->size(), parsed);
            if (result.ec == std::errc{} && result.ptr == text->data() + text->size()) {
                return parsed;
            }
        }
        return std::nullopt;
    }

    [[nodiscard]] std::optional<std::int64_t>
    intent_session_expiry(const ::app::store::payments::PaymentIntentRecord& intent) const
    {
        static constexpr std::int64_t DEFAULT_SESSION_EXPIRY = 15 * 60; // common_utils/consts.rs:85
        if (const auto field = metadata_field(intent, "session_expiry")) {
            if (const auto value = json_integer(*field)) {
                return value;
            }
        }
        // Fall back to created_at + DEFAULT_SESSION_EXPIRY
        // (core/payments/helpers.rs:4990-4994).
        const auto& created = intent.get_created_at();
        if (created.empty()) {
            return std::nullopt;
        }
        std::int64_t created_seconds{};
        const auto result =
            std::from_chars(created.data(), created.data() + created.size(), created_seconds);
        if (result.ec != std::errc{} || result.ptr != created.data() + created.size()) {
            return std::nullopt;
        }
        return created_seconds + DEFAULT_SESSION_EXPIRY;
    }

    // ── core/payments/helpers.rs:4979-5005 authenticate_client_secret ──────────

    [[nodiscard]] std::optional<AppError> authenticate_client_secret(
        const std::optional<std::string>& presented,
        const ::app::store::payments::PaymentIntentRecord& intent
    ) const
    {
        if (!presented) {
            return std::nullopt; // (_ , _) -> Ok
        }
        const auto expected = intent_client_secret(intent);
        if (!expected) {
            return client_secret_expired(); // (Some, None) -> ClientSecretExpired
        }
        if (*presented != *expected) {
            return client_secret_invalid(); // req_cs != pi_cs -> ClientSecretInvalid
        }
        const auto expiry = intent_session_expiry(intent);
        if (expiry && now_seconds() > *expiry) {
            return client_secret_expired();
        }
        return std::nullopt;
    }

    // ── core/payments/helpers.rs:5092-5135 verify_payment_intent_time_and_client_secret ──

    [[nodiscard]] std::optional<AppError> verify_payment_intent_time_and_client_secret(
        const std::optional<std::string>& client_secret
    ) const
    {
        if (!client_secret) {
            return std::nullopt;
        }
        std::string payment_id{};
        if (const auto error = get_payment_id_from_client_secret(*client_secret, payment_id)) {
            return error;
        }
        const auto intent = m_context.repository().find_payment_by_string(payment_id);
        if (!intent) {
            return payment_not_found();
        }
        return authenticate_client_secret(client_secret, *intent);
    }

    // ── local substitutes for the upstream full-column store ────────────────────
    // CardInfoRecord has only iin/scheme/type/bank/country; the upstream DB row
    // carries every CardsInfo column. The full serialized response is kept
    // in-process under the IIN so retrieve and migration emit the same wire shape.

    [[nodiscard]] std::string response_cache_key(std::string_view iin) const
    {
        return "cards_info.response." + std::string{iin};
    }

    void cache_response(std::string_view iin, const CardsInfo& response) const
    {
        m_context.cache().put(
            response_cache_key(iin),
            core::cache::to_cache_value(serde::Ser::encode_json(response))
        );
    }

    [[nodiscard]] std::optional<CardsInfo> cached_response(std::string_view iin) const
    {
        const auto result = m_context.cache().get(response_cache_key(iin));
        if (!result.hit) {
            return std::nullopt;
        }
        const auto decoded = serde::Ser::deserialize<CardsInfo>(
            "application/json",
            result.value_or<std::string>("")
        );
        return decoded ? std::optional<CardsInfo>{*decoded} : std::nullopt;
    }

    [[nodiscard]] CardsInfo
    response_from_store_enriched(const CardInfoRecord& record, CardsInfo fallback) const
    {
        // CardsInfo::foreign_from(card_info) (core/cards_info.rs:50-52).
        fallback.card_iin = record.get_iin();
        if (!record.get_scheme().empty()) {
            fallback.card_network.set_value(record.get_scheme());
        }
        if (!record.get_card_type().empty()) {
            fallback.card_type = record.get_card_type();
        }
        if (!record.get_bank_name().empty()) {
            fallback.card_issuer = record.get_bank_name();
        }
        if (!record.get_country().empty()) {
            fallback.country_code = record.get_country();
        }
        return fallback;
    }

    [[nodiscard]] CardInfoRecord to_store_record(const CardsInfo& in) const
    {
        CardInfoRecord record;
        record.set_iin(in.card_iin.value_or(""));
        apply_update(record, in);
        record.set_status("active");
        record.set_created_at(now_stamp());
        return record;
    }


    void apply_update(CardInfoRecord& record, const CardsInfo& in) const
    {
        if (!in.card_network.value.empty()) {
            record.set_scheme(in.card_network.value);
        }
        if (in.card_type) {
            record.set_card_type(*in.card_type);
        }
        if (in.card_issuer) {
            record.set_bank_name(*in.card_issuer);
        }
        if (in.country_code) {
            record.set_country(*in.country_code);
        } else if (in.card_issuing_country) {
            record.set_country(*in.card_issuing_country);
        }
        // Upstream UpdateCardInfo.last_updated = Some(now()) (core/cards_info.rs:87,248).
        record.set_updated_at(now_stamp());
    }


    [[nodiscard]] CardsInfo build_response(const CardsInfo& in) const
    {
        using namespace ::app::model::cards_info;
        CardsInfo out;
        out.card_iin = in.card_iin;
        if (in.card_issuer) {
            out.card_issuer = in.card_issuer;
        }
        if (!in.card_network.value.empty()) {
            out.card_network.set_value(in.card_network.value);
        }
        if (in.card_type) {
            out.card_type = in.card_type;
        }
        if (in.card_subtype) {
            out.card_sub_type = in.card_subtype;
        }
        if (in.card_issuing_country) {
            out.card_issuing_country = in.card_issuing_country;
        }
        if (in.country_code) {
            out.country_code = in.country_code;
        }
        if (!in.funding_source.value.empty()) {
            out.funding_source.set_value(in.funding_source.value);
        }
        if (!in.card_iin_type.value.empty()) {
            out.card_iin_type.set_value(in.card_iin_type.value);
        }
        if (in.virtual_card) {
            out.virtual_card = in.virtual_card;
        }
        if (in.gambling_blocked) {
            out.gambling_blocked = in.gambling_blocked;
        }
        if (in.co_badged_card_networks) {
            out.co_badged_card_networks = in.co_badged_card_networks;
        }
        if (in.card_segment_type) {
            out.card_segment_type = in.card_segment_type;
        }
        if (in.numeric_country_code) {
            out.numeric_country_code = in.numeric_country_code;
        }
        if (in.prepaid) {
            out.prepaid = in.prepaid;
        }
        if (in.regulated) {
            out.regulated = in.regulated;
        }
        if (in.issuer_phone) {
            out.issuer_phone = in.issuer_phone;
        }
        if (in.issuer_url) {
            out.issuer_url = in.issuer_url;
        }
        if (in.regulated_name) {
            out.regulated_name = in.regulated_name;
        }
        if (in.reloadable_prepaid) {
            out.reloadable_prepaid = in.reloadable_prepaid;
        }
        if (in.account_updater) {
            out.account_updater = in.account_updater;
        }
        if (in.account_level_management) {
            out.account_level_management = in.account_level_management;
        }
        if (in.domestic_only) {
            out.domestic_only = in.domestic_only;
        }
        if (in.level_two_supported) {
            out.level_two_supported = in.level_two_supported;
        }
        if (in.level_three_supported) {
            out.level_three_supported = in.level_three_supported;
        }
        if (in.issuer_currency) {
            out.issuer_currency = in.issuer_currency;
        }
        if (in.combo_card) {
            out.combo_card = in.combo_card;
        }
        if (in.authentication) {
            out.authentication = in.authentication;
        }
        if (in.cost) {
            out.cost = in.cost;
        }
        if (in.issuer_supports_tokenization) {
            out.issuer_supports_tokenization = in.issuer_supports_tokenization;
        }
        if (in.billpay_enabled) {
            out.billpay_enabled = in.billpay_enabled;
        }
        if (in.ecom_enabled) {
            out.ecom_enabled = in.ecom_enabled;
        }
        if (in.flexible_credential_supported) {
            out.flexible_credential_supported = in.flexible_credential_supported;
        }
        if (in.card_subtype_code) {
            out.card_subtype_code = in.card_subtype_code;
        }
        if (in.multi_account_access_indicator) {
            out.multi_account_access_indicator = in.multi_account_access_indicator;
        }
        return out;
    }


private:
    ::app::context::AppContext& m_context;
};

} // namespace app::handlers::cards_info
