module;

#include <sodium.h>

export module core_mailbox:envelope;

import std;

export namespace core::mailbox {

/** @brief Anonymous sealed-box envelope: only the recipient key can open it. */
class SealedEnvelope
{
public:
    using Key = std::array<unsigned char, crypto_box_PUBLICKEYBYTES>;

    static void init()
    {
        static const bool ready = [] { return sodium_init() >= 0; }();
        (void)ready;
    }

    static Key public_key(std::span<const unsigned char> secret)
    {
        Key result{};
        crypto_scalarmult_base(result.data(), secret.data());
        return result;
    }

    [[nodiscard]] static std::vector<std::byte>
    seal(std::span<const unsigned char> recipient_public, std::string_view plaintext)
    {
        init();
        std::vector<unsigned char> out(crypto_box_SEALBYTES + plaintext.size());
        if (crypto_box_seal(
                out.data(),
                reinterpret_cast<const unsigned char*>(plaintext.data()),
                plaintext.size(),
                recipient_public.data()
            ) != 0) {
            return {};
        }
        std::vector<std::byte> bytes(out.size());
        for (std::size_t i = 0; i < out.size(); ++i) {
            bytes[i] = static_cast<std::byte>(out[i]);
        }
        return bytes;
    }

    [[nodiscard]] static std::optional<std::string> open(
        std::span<const unsigned char> recipient_public,
        std::span<const unsigned char> recipient_secret,
        std::span<const std::byte> sealed
    )
    {
        init();
        if (sealed.size() < crypto_box_SEALBYTES) {
            return std::nullopt;
        }
        std::vector<unsigned char> out(sealed.size() - crypto_box_SEALBYTES);
        if (crypto_box_seal_open(
                out.data(),
                reinterpret_cast<const unsigned char*>(sealed.data()),
                sealed.size(),
                recipient_public.data(),
                recipient_secret.data()
            ) != 0) {
            return std::nullopt;
        }
        return std::string{
            reinterpret_cast<const char*>(out.data()),
            out.size(),
        };
    }
};

} // namespace core::mailbox
