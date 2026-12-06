module;

#include <openssl/evp.h>

export module core_crypto:bytes;

import std;

export namespace core::crypto {

/** @brief Lowercase hex encoding of arbitrary bytes. */
[[nodiscard]] inline std::string hex_encode(std::span<const std::byte> data)
{
    static constexpr char DIGITS[] = "0123456789abcdef";
    std::string out;
    out.reserve(data.size() * 2);
    for (const std::byte value: data) {
        const auto byte = static_cast<unsigned char>(value);
        out.push_back(DIGITS[byte >> 4]);
        out.push_back(DIGITS[byte & 0x0F]);
    }
    return out;
}

/** @brief Decodes a lowercase or uppercase hex string; nullopt on malformed input. */
[[nodiscard]] inline std::optional<std::vector<std::byte>> hex_decode(std::string_view text)
{
    if (text.size() % 2 != 0) {
        return std::nullopt;
    }
    std::vector<std::byte> out;
    out.reserve(text.size() / 2);
    for (std::size_t i = 0; i < text.size(); i += 2) {
        unsigned value = 0;
        const auto result = std::from_chars(text.data() + i, text.data() + i + 2, value, 16);
        if (result.ec != std::errc{} || result.ptr != text.data() + i + 2) {
            return std::nullopt;
        }
        out.push_back(static_cast<std::byte>(value));
    }
    return out;
}

/** @brief Standard base64 encoding (no line breaks). */
[[nodiscard]] inline std::string base64_encode(std::span<const unsigned char> data)
{
    std::string out;
    out.resize(4 * ((data.size() + 2) / 3) + 1);
    const int length = EVP_EncodeBlock(
        reinterpret_cast<unsigned char*>(out.data()),
        data.data(),
        static_cast<int>(data.size())
    );
    out.resize(static_cast<std::size_t>(length));
    return out;
}

/** @brief Standard base64 encoding of a byte span. */
[[nodiscard]] inline std::string base64_encode(std::span<const std::byte> data)
{
    return base64_encode(std::span<const unsigned char>{
        reinterpret_cast<const unsigned char*>(data.data()),
        data.size(),
    });
}

/** @brief Decodes standard base64; nullopt on malformed input. */
[[nodiscard]] inline std::optional<std::vector<std::byte>> base64_decode(std::string_view text)
{
    if (text.empty()) {
        return std::vector<std::byte>{};
    }
    if (text.size() % 4 != 0) {
        return std::nullopt;
    }
    std::vector<unsigned char> out((text.size() / 4) * 3 + 3);
    const int length = EVP_DecodeBlock(
        out.data(),
        reinterpret_cast<const unsigned char*>(text.data()),
        static_cast<int>(text.size())
    );
    if (length < 0) {
        return std::nullopt;
    }
    std::size_t padding = 0;
    while (padding < 2 && !text.empty() && text[text.size() - 1 - padding] == '=') {
        ++padding;
    }
    out.resize(static_cast<std::size_t>(length) - padding);
    std::vector<std::byte> bytes(out.size());
    for (std::size_t i = 0; i < out.size(); ++i) {
        bytes[i] = static_cast<std::byte>(out[i]);
    }
    return bytes;
}

} // namespace core::crypto
