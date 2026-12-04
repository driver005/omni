export module core_behavior:rest_error;

import std;
import interfaces;
import core_serde;

export namespace core::behavior {

/** @brief PostgREST-compatible error payload: `{code, details, hint, message}`. */
struct RestErrorBody
{
    std::string code{};
    std::string details{};
    std::string hint{};
    std::string message{};
};

[[nodiscard]] inline std::string rest_error_json(const RestErrorBody& error)
{
    serde::Value::Object object;
    object.insert(std::string{"code"}, serde::Value{error.code});
    object.insert(std::string{"details"}, serde::Value{error.details});
    object.insert(std::string{"hint"}, serde::Value{error.hint});
    object.insert(std::string{"message"}, serde::Value{error.message});
    return serde::Ser::encode_json(serde::Value{std::move(object)});
}

inline void send_rest_error(
    interfaces::io::IResponse& response,
    interfaces::io::types::Status status,
    RestErrorBody error,
    std::function<void()> send
)
{
    const std::string text = rest_error_json(error);
    std::vector<std::byte> body;
    body.reserve(text.size());
    for (const char c: text) {
        body.push_back(static_cast<std::byte>(c));
    }
    response.set_status(status);
    response.set_header(
        interfaces::io::types::Token::CONTENT_TYPE,
        std::string_view{"application/json; charset=utf-8"}
    );
    response.set_body(std::move(body));
    send();
}

} // namespace core::behavior
