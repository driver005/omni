export module app_webhook:verification_result;

import std;
import interfaces;
import core_behavior;
import core_serde;
import core_error;
import app_dto;

export namespace app::handlers::verification {

// Wire field lists captured from the retired Result serializers, in declaration
// order. Serializer<T>::serialize(fields) emits the same upstream bytes.
[[nodiscard]] inline constexpr auto apple_pay_merchant_registration_wire_fields()
{
    return std::array<std::string_view, 1>{"status_message"};
}

[[nodiscard]] inline constexpr auto retrieve_apple_pay_verified_domains_wire_fields()
{
    return std::array<std::string_view, 1>{"verified_domains"};
}

} // namespace app::handlers::verification

namespace {

void publish_verification_value(
    interfaces::io::ResponseSink& sink,
    const std::expected<std::string, core::error::AppError>& encoded
)
{
    if (!encoded) {
        encoded.error().send(sink);
        return;
    }
    sink.set_status(interfaces::io::types::Status::OK);
    std::vector<std::byte> body_bytes{};
    body_bytes.reserve(encoded->size());
    for (const char ch: *encoded) {
        body_bytes.push_back(static_cast<std::byte>(ch));
    }
    sink.set_body(std::move(body_bytes));
    sink.send();
}

} // namespace

// Both verification routes now share one unified DTO, so a per-DTO Outcome
// specialization can no longer select the endpoint's wire fields. The field list
// is passed explicitly by each handler instead.
export inline void handle_verification_outcome(
    interfaces::io::ResponseSink& sink,
    const core::behavior::Outcome<::app::dto::verifications::Verifications>& outcome,
    std::span<const std::string_view> fields
)
{
    if (!outcome) {
        outcome.error().send(sink);
        return;
    }
    publish_verification_value(sink, outcome.value().serialize(fields));
}
