module;

#include <openssl/crypto.h>
#include <openssl/evp.h>
#include <openssl/hmac.h>

export module core_crypto:hmac;

import std;
import :bytes;

export namespace core::crypto {

/** @brief HMAC-SHA256 raw 32-byte tag. Empty on failure. */
[[nodiscard]] inline std::vector<std::byte> hmac_sha256(
    std::span<const std::byte> key,
    std::span<const std::byte> data
)
{
    unsigned char digest[EVP_MAX_MD_SIZE];
    unsigned int length = 0;
    const auto* result = HMAC(
        EVP_sha256(),
        reinterpret_cast<const unsigned char*>(key.data()),
        static_cast<int>(key.size()),
        reinterpret_cast<const unsigned char*>(data.data()),
        data.size(),
        digest,
        &length
    );
    if (result == nullptr) {
        return {};
    }
    std::vector<std::byte> out(length);
    for (unsigned int i = 0; i < length; ++i) {
        out[i] = static_cast<std::byte>(digest[i]);
    }
    return out;
}

/** @brief HMAC-SHA256 over string views. */
[[nodiscard]] inline std::vector<std::byte> hmac_sha256(
    std::string_view key,
    std::string_view data
)
{
    return hmac_sha256(
        std::span<const std::byte>{
            reinterpret_cast<const std::byte*>(key.data()),
            key.size(),
        },
        std::span<const std::byte>{
            reinterpret_cast<const std::byte*>(data.data()),
            data.size(),
        }
    );
}

/** @brief HMAC-SHA256 rendered as lowercase hex. */
[[nodiscard]] inline std::string hmac_sha256_hex(
    std::span<const std::byte> key,
    std::span<const std::byte> data
)
{
    return hex_encode(hmac_sha256(key, data));
}

/** @brief HMAC-SHA256 over string views, rendered as lowercase hex. */
[[nodiscard]] inline std::string hmac_sha256_hex(std::string_view key, std::string_view data)
{
    return hex_encode(hmac_sha256(key, data));
}

/** @brief Constant-time comparison for authentication tags. */
[[nodiscard]] inline bool constant_time_equal(
    std::span<const std::byte> left,
    std::span<const std::byte> right
) noexcept
{
    if (left.size() != right.size()) {
        return false;
    }
    if (left.empty()) {
        return true;
    }
    return CRYPTO_memcmp(left.data(), right.data(), left.size()) == 0;
}

} // namespace core::crypto
