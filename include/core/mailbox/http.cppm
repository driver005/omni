export module core_mailbox:http;

import std;
import interfaces;
import core_serde;
import core_router;
import :api;

export namespace core::mailbox {

/** @brief Binds MailboxApi to the core router HTTP surface. */
class MailboxRouter
{
public:
    static void install(core::router::RouterContext<>& context, MailboxApi& api)
    {
        core::router::Router<>{context, "v1/models/:model/messages"}
            .post([&api](interfaces::io::IRequest& request, interfaces::io::IResponse& response, std::function<void()> send)
            {
                const auto object = parse_object(request.body_as_string());
                if (!object) {
                    send_json(response, interfaces::io::types::Status::BAD_REQUEST, R"({"error":"invalid body"})", std::move(send));
                    return;
                }
                const auto model = path_segment(request.get_path(), 2);
                const bool ok = api.enqueue(
                    interfaces::mailbox::Envelope{
                        .message_id = string_field(*object, "message_id"),
                        .model = std::string{model},
                        .recipient_key_id = string_field(*object, "recipient_key_id"),
                        .ciphertext = string_field(*object, "ciphertext"),
                        .created_at = string_field(*object, "created_at"),
                    },
                    request.find_header("x-anon-token"),
                    request.find_header("x-anon-signature")
                );
                send_json(
                    response,
                    ok ? interfaces::io::types::Status::CREATED
                       : interfaces::io::types::Status::UNAUTHORIZED,
                    ok ? R"({"ok":true})" : R"({"error":"invalid or spent token"})",
                    std::move(send)
                );
            });

        core::router::Router<>{context, "v1/models/:model/pull"}
            .post([&api](interfaces::io::IRequest& request, interfaces::io::IResponse& response, std::function<void()> send)
            {
                const auto model = path_segment(request.get_path(), 2);
                const auto worker = request.find_header("x-worker-id");
                const auto messages = api.pull(model, worker, 10, 30);
                std::string body = "[";
                for (std::size_t i = 0; i < messages.size(); ++i) {
                    if (i != 0) {
                        body += ',';
                    }
                    body += std::format(
                        R"({{"id":{},"message_id":"{}","recipient_key_id":"{}","ciphertext":"{}","lease_token":"{}"}})",
                        messages[i].id,
                        messages[i].envelope.message_id,
                        messages[i].envelope.recipient_key_id,
                        messages[i].envelope.ciphertext,
                        messages[i].lease_token
                    );
                }
                body += ']';
                send_json(response, interfaces::io::types::Status::OK, body, std::move(send));
            });

        core::router::Router<>{context, "v1/messages/:id/ack"}
            .post([&api](interfaces::io::IRequest& request, interfaces::io::IResponse& response, std::function<void()> send)
            {
                const auto object = parse_object(request.body_as_string());
                const auto id = object ? int_field(*object, "id") : 0;
                const auto token = object ? string_field(*object, "lease_token") : std::string{};
                const bool ok = api.ack(id, token);
                send_json(response, ok ? interfaces::io::types::Status::OK : interfaces::io::types::Status::CONFLICT,
                          ok ? R"({"ok":true})" : R"({"error":"invalid lease"})", std::move(send));
            });

        core::router::Router<>{context, "v1/messages/:id/nack"}
            .post([&api](interfaces::io::IRequest& request, interfaces::io::IResponse& response, std::function<void()> send)
            {
                const auto object = parse_object(request.body_as_string());
                const auto id = object ? int_field(*object, "id") : 0;
                const auto token = object ? string_field(*object, "lease_token") : std::string{};
                const auto error = object ? string_field(*object, "error") : std::string{"worker failed"};
                const bool ok = api.nack(id, token, error);
                send_json(response, ok ? interfaces::io::types::Status::OK : interfaces::io::types::Status::CONFLICT,
                          ok ? R"({"ok":true})" : R"({"error":"invalid lease"})", std::move(send));
            });

        core::router::Router<>{context, "v1/models/:model/responses"}
            .post([&api](interfaces::io::IRequest& request, interfaces::io::IResponse& response, std::function<void()> send)
            {
                const auto object = parse_object(request.body_as_string());
                if (!object) {
                    send_json(response, interfaces::io::types::Status::BAD_REQUEST, R"({"error":"invalid body"})", std::move(send));
                    return;
                }
                api.response(interfaces::mailbox::ResponseEnvelope{
                    .response_id = string_field(*object, "response_id"),
                    .model = std::string{path_segment(request.get_path(), 2)},
                    .client_key_id = string_field(*object, "client_key_id"),
                    .ciphertext = string_field(*object, "ciphertext"),
                    .created_at = string_field(*object, "created_at"),
                });
                send_json(response, interfaces::io::types::Status::CREATED, R"({"ok":true})", std::move(send));
            });

        core::router::Router<>{context, "v1/responses/:id/ack"}
            .post([&api](interfaces::io::IRequest& request, interfaces::io::IResponse& response, std::function<void()> send)
            {
                const bool ok = api.ack_response(path_segment(request.get_path(), 2));
                send_json(response, ok ? interfaces::io::types::Status::OK : interfaces::io::types::Status::NOT_FOUND,
                          ok ? R"({"ok":true})" : R"({"error":"not found"})", std::move(send));
            });

        core::router::Router<>{context, "v1/clients/:id/webhooks"}
            .post([&api](interfaces::io::IRequest& request, interfaces::io::IResponse& response, std::function<void()> send)
            {
                const auto object = parse_object(request.body_as_string());
                if (!object) {
                    send_json(response, interfaces::io::types::Status::BAD_REQUEST, R"({"error":"invalid body"})", std::move(send));
                    return;
                }
                api.register_webhook(
                    std::string{path_segment(request.get_path(), 2)},
                    string_field(*object, "url"),
                    string_field(*object, "secret")
                );
                send_json(response, interfaces::io::types::Status::CREATED, R"({"ok":true})", std::move(send));
            });

        core::router::Router<>{context, "v1/models/:model/keys"}
            .get([&api](interfaces::io::IRequest& request, interfaces::io::IResponse& response, std::function<void()> send)
            {
                const auto model = path_segment(request.get_path(), 2);
                const auto key = api.worker_key(model, request.find_header("x-key-id"));
                if (!key) {
                    send_json(response, interfaces::io::types::Status::NOT_FOUND, R"({"error":"not found"})", std::move(send));
                    return;
                }
                const std::string body = std::format(
                    R"({{"key_id":"{}","public_key":"{}","signature":"{}"}})",
                    key->key_id,
                    key->public_key,
                    key->signature
                );
                send_json(response, interfaces::io::types::Status::OK, body, std::move(send));
            });
    }

private:
    static std::string_view path_segment(std::string_view path, std::size_t index)
    {
        std::size_t current = 0;
        for (const auto part: std::views::split(path, '/')) {
            if (part.empty()) {
                continue;
            }
            if (current++ == index) {
                return {part.begin(), part.end()};
            }
        }
        return {};
    }

    static std::optional<serde::Value::Object> parse_object(std::string_view body)
    {
        auto value = core_serde::JsonCodec{}.decode<serde::Value>(body);
        if (!value) {
            return std::nullopt;
        }
        const auto* object = std::get_if<serde::Value::Object>(&value->get());
        return object == nullptr ? std::nullopt : std::optional{*object};
    }

    static std::string string_field(const serde::Value::Object& object, std::string_view name)
    {
        for (const auto& [key, value]: object) {
            if (key == name) {
                if (const auto* text = std::get_if<std::string>(&value.get())) {
                    return *text;
                }
            }
        }
        return {};
    }

    static std::int64_t int_field(const serde::Value::Object& object, std::string_view name)
    {
        for (const auto& [key, value]: object) {
            if (key == name) {
                if (const auto* number = std::get_if<std::int64_t>(&value.get())) {
                    return *number;
                }
            }
        }
        return 0;
    }

    static void send_json(
        interfaces::io::IResponse& response,
        interfaces::io::types::Status status,
        std::string body,
        std::function<void()> send
    )
    {
        response.set_status(status);
        response.set_header("Content-Type", "application/json");
        response.set_body(std::vector<std::byte>{
            reinterpret_cast<const std::byte*>(body.data()),
            reinterpret_cast<const std::byte*>(body.data() + body.size()),
        });
        send();
    }
};

} // namespace core::mailbox
