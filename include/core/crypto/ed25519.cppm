module;

#include <sodium.h>

export module core_crypto:ed25519;

import std;

export namespace core::crypto {

/** @brief Ed25519 detached signatures via libsodium. */
class Ed25519
{
public:
    using SecretKey = std::array<unsigned char, crypto_sign_SECRETKEYBYTES>;
    using PublicKey = std::array<unsigned char, crypto_sign_PUBLICKEYBYTES>;
    using Signature = std::array<unsigned char, crypto_sign_BYTES>;

    static void init()
    {
        static const bool ready = [] { return sodium_init() >= 0; }();
        (void)ready;
    }

    /** @brief Signs `message` with a secret key; nullopt on failure. */
    [[nodiscard]] static std::optional<Signature>
    sign(std::span<const unsigned char> secret_key, std::string_view message)
    {
        init();
        Signature signature{};
        unsigned long long length = 0;
        if (crypto_sign_detached(
                signature.data(),
                &length,
                reinterpret_cast<const unsigned char*>(message.data()),
                message.size(),
                secret_key.data()
            ) != 0 ||
            length != signature.size()) {
            return std::nullopt;
        }
        return signature;
    }

    /** @brief Verifies a detached signature. */
    [[nodiscard]] static bool verify(
        std::span<const unsigned char> public_key,
        std::string_view message,
        std::span<const unsigned char> signature
    )
    {
        init();
        if (signature.size() != crypto_sign_BYTES) {
            return false;
        }
        return crypto_sign_verify_detached(
                   signature.data(),
                   reinterpret_cast<const unsigned char*>(message.data()),
                   message.size(),
                   public_key.data()
               ) == 0;
    }
};

} // namespace core::crypto
