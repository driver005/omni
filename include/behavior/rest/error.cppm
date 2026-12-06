export module behavior:error;

import std;
import interfaces;
import core_serde;
import :rest_types;

export namespace behavior {

/** @brief Writes PostgREST-shaped error bodies. */
class RestError
{
public:
    RestError(std::string code, std::string message) :
        m_body{
            .code = std::move(code),
            .details = {},
            .hint = {},
            .message = std::move(message),
        }
    {
    }

    void write(
        interfaces::io::IResponse& response,
        interfaces::io::types::Status status,
        std::function<void()> send
    ) const
    {
        const std::string text = json();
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

private:
    [[nodiscard]] std::string json() const
    {
        serde::Value::Object object;
        object.insert(std::string{"error"}, serde::Value{m_body.message});
        object.insert(std::string{"code"}, serde::Value{m_body.code});
        object.insert(std::string{"details"}, serde::Value{m_body.details});
        object.insert(std::string{"hint"}, serde::Value{m_body.hint});
        object.insert(std::string{"message"}, serde::Value{m_body.message});
        return serde::Ser::encode_json(serde::Value{std::move(object)});
    }

    RestErrorBody m_body{};
};

} // namespace behavior
