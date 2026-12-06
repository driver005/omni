module;

#include <openssl/evp.h>

export module core_crypto:hash;

import std;

export namespace core::crypto {

/** @brief SHA-256 raw digest; nullopt if OpenSSL's EVP machinery fails. */
[[nodiscard]] inline std::optional<std::array<std::byte, 32>>
sha256(std::span<const std::byte> data) noexcept
{
    auto* ctx = EVP_MD_CTX_new();
    if (ctx == nullptr) {
        return std::nullopt;
    }
    std::array<unsigned char, EVP_MAX_MD_SIZE> digest{};
    unsigned int digest_len = 0;
    const bool ok = EVP_DigestInit_ex(ctx, EVP_sha256(), nullptr) == 1 &&
                    EVP_DigestUpdate(ctx, data.data(), data.size()) == 1 &&
                    EVP_DigestFinal_ex(ctx, digest.data(), &digest_len) == 1;
    EVP_MD_CTX_free(ctx);
    if (!ok || digest_len != 32) {
        return std::nullopt;
    }
    std::array<std::byte, 32> out{};
    for (std::size_t i = 0; i < out.size(); ++i) {
        out[i] = static_cast<std::byte>(digest[i]);
    }
    return out;
}

/** @brief SHA-256 of a string's bytes. */
[[nodiscard]] inline std::optional<std::array<std::byte, 32>>
sha256(std::string_view data) noexcept
{
    return sha256(std::span<const std::byte>{
        reinterpret_cast<const std::byte*>(data.data()),
        data.size(),
    });
}

/**
 * @brief SHA-256 digest rendered as lowercase hex.
 *
 * An empty result means OpenSSL failed to initialize/finalize; no input hashes
 * to the empty string, so it is an unambiguous failure signal.
 */
[[nodiscard]] inline std::string sha256_hex(std::span<const std::byte> data) noexcept
{
    const auto digest = sha256(data);
    if (!digest) {
        return {};
    }
    static constexpr char DIGITS[] = "0123456789abcdef";
    std::string hex;
    hex.reserve(64);
    for (const std::byte value: *digest) {
        const auto byte = static_cast<unsigned char>(value);
        hex.push_back(DIGITS[byte >> 4]);
        hex.push_back(DIGITS[byte & 0x0F]);
    }
    return hex;
}

/** @brief SHA-256 of a string, rendered as lowercase hex. */
[[nodiscard]] inline std::string sha256_hex(std::string_view data) noexcept
{
    return sha256_hex(std::span<const std::byte>{
        reinterpret_cast<const std::byte*>(data.data()),
        data.size(),
    });
}

} // namespace core::crypto
