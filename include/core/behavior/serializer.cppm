module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>

export module core_behavior:serializer;

import std;
import interfaces;
import core_serde;
import :rest_types;

export namespace core::behavior {

/** @brief JSON body decode/patch and response encoding for one PostgREST model. */
template<class T>
class RestSerializer
{
public:
    /** @brief Decodes and validates a JSON object into T. */
    [[nodiscard]] std::expected<T, std::string> from_json(std::string_view body) const
    {
        if (body.empty()) {
            return std::unexpected{std::string{"empty request body"}};
        }
        auto document = core_serde::JsonCodec{}.decode<serde::Value>(body);
        if (!document) {
            return std::unexpected{std::string{"invalid JSON body"}};
        }
        const auto* object = std::get_if<serde::Value::Object>(&document->get());
        if (object == nullptr) {
            return std::unexpected{std::string{"body must be a JSON object"}};
        }
        T value{};
        auto applied = apply_object(value, *object);
        if (!applied) {
            return std::unexpected{applied.error()};
        }
        auto valid = T::validate_value(value);
        if (!valid) {
            return std::unexpected{valid.error().message};
        }
        return value;
    }

    /** @brief Decodes and validates the request body into T. */
    [[nodiscard]] std::expected<T, std::string> from_request(interfaces::io::IRequest& request) const
    {
        return from_json(request.body_as_string());
    }

    /** @brief Applies a partial JSON object onto an existing row. */
    [[nodiscard]] std::expected<void, std::string>
    patch(T& row, std::string_view body) const
    {
        auto document = core_serde::JsonCodec{}.decode<serde::Value>(body);
        if (!document) {
            return std::unexpected{std::string{"invalid JSON body"}};
        }
        const auto* object = std::get_if<serde::Value::Object>(&document->get());
        if (object == nullptr) {
            return std::unexpected{std::string{"body must be a JSON object"}};
        }
        return apply_object(row, *object);
    }


    /** @brief JSON-encodes one row using the model's reflected fields. */
    [[nodiscard]] std::string to_json(const T& row) const
    {
        const auto value =
            serde::Serializer<T>::build_value(row, {}, serde::WireOp::read);
        return core_serde::JsonCodec{}.encode(value);
    }

    void send_one(
        interfaces::io::IResponse& response,
        const T& row,
        interfaces::io::types::Status status,
        serde::WireOp op,
        std::span<const std::string_view> fields,
        std::function<void()> send
    ) const
    {
        const auto value = serde::Serializer<T>::build_value(row, fields, op);
        send_text(response, status, serde::Ser::encode_json(value), std::move(send));
    }

    void send_many(
        interfaces::io::IResponse& response,
        const std::vector<T>& rows,
        std::span<const std::string_view> fields,
        std::function<void()> send
    ) const
    {
        serde::Value::Array array;
        array.reserve(rows.size());
        for (const auto& row: rows) {
            array.push_back(
                serde::Serializer<T>::build_value(row, fields, serde::WireOp::list)
            );
        }
        send_text(
            response,
            interfaces::io::types::Status::OK,
            serde::Ser::encode_json(serde::Value{std::move(array)}),
            std::move(send)
        );
    }

private:
    template<class V>
    [[nodiscard]] std::expected<V, std::string> decode_value(const serde::Value& value) const
    {
        using U = std::remove_cvref_t<V>;
        if constexpr (std::same_as<U, uuids::uuid>) {
            const auto* text = std::get_if<std::string>(&value.get());
            if (text == nullptr) {
                return std::unexpected{std::string{"expected a UUID string"}};
            }
            const auto id = uuids::uuid::from_string(*text);
            if (!id) {
                return std::unexpected{std::string{"invalid UUID value"}};
            }
            return *id;
        } else if constexpr (std::same_as<U, std::optional<uuids::uuid>>) {
            if (value.is_null()) {
                return std::optional<uuids::uuid>{};
            }
            const auto* text = std::get_if<std::string>(&value.get());
            if (text == nullptr) {
                return std::unexpected{std::string{"expected a UUID string"}};
            }
            const auto id = uuids::uuid::from_string(*text);
            if (!id) {
                return std::unexpected{std::string{"invalid UUID value"}};
            }
            return std::optional<uuids::uuid>{*id};
        } else {
            const std::string text = serde::Ser::encode_json(value);
            auto parsed = core_serde::JsonCodec{}.decode<V>(text);
            if (!parsed) {
                return std::unexpected{std::string{"invalid field value"}};
            }
            return std::move(*parsed);
        }
    }

    [[nodiscard]] std::expected<void, std::string>
    apply_object(T& row, const serde::Value::Object& object) const
    {
        for (const auto& [key, value]: object) {
            bool found = false;
            std::string error;
            std::apply(
                [&](auto... field)
                {
                    (
                        [&]
                        {
                            using Fd = decltype(field);
                            if (Fd::name.string_view() != key) {
                                return;
                            }
                            found = true;
                            auto parsed = decode_value<typename Fd::ValueType>(value);
                            if (!parsed) {
                                error = "invalid value for column '" + key + "'";
                                return;
                            }
                            serde::set_field_value<Fd>(row, std::move(*parsed));
                        }(),
                        ...);
                },
                serde::Serializable<T>::fields()
            );
            if (!found) {
                return std::unexpected{std::string{"unknown column '"} + key + "'"};
            }
            if (!error.empty()) {
                return std::unexpected{error};
            }
        }
        return {};
    }

    void send_text(
        interfaces::io::IResponse& response,
        interfaces::io::types::Status status,
        std::string_view text,
        std::function<void()> send
    ) const
    {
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
};

} // namespace core::behavior
