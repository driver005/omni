module;

#include <openssl/evp.h>

export module core_crypto:aes_gcm;

import std;
import :bytes;
import :random;

export namespace core::crypto {

/** @brief AES-256-GCM, base64(iv || ciphertext || tag) with a `v1:` prefix. */
class Aes256Gcm
{
public:
    explicit Aes256Gcm(std::vector<std::byte> key) :
        m_key{std::move(key)}
    {
    }

    [[nodiscard]] static std::optional<Aes256Gcm> from_hex(std::string_view hex)
    {
        const auto key = hex_decode(hex);
        if (!key || key->size() != 32) {
            return std::nullopt;
        }
        return Aes256Gcm{*key};
    }

    [[nodiscard]] std::string encrypt(std::string_view plain) const
    {
        std::array<std::byte, 12> iv{};
        if (!fill_random(std::span<std::byte>{iv})) {
            return {};
        }

        EVP_CIPHER_CTX* ctx = EVP_CIPHER_CTX_new();
        if (ctx == nullptr) {
            return {};
        }

        std::vector<unsigned char> out(plain.size() + 16);
        int length = 0;
        int total = 0;
        (void)EVP_EncryptInit_ex(ctx, EVP_aes_256_gcm(), nullptr, nullptr, nullptr);
        (void)EVP_CIPHER_CTX_ctrl(
            ctx,
            EVP_CTRL_GCM_SET_IVLEN,
            static_cast<int>(iv.size()),
            nullptr
        );
        (void)EVP_EncryptInit_ex(
            ctx,
            nullptr,
            nullptr,
            reinterpret_cast<const unsigned char*>(m_key.data()),
            reinterpret_cast<const unsigned char*>(iv.data())
        );
        (void)EVP_EncryptUpdate(
            ctx,
            out.data(),
            &length,
            reinterpret_cast<const unsigned char*>(plain.data()),
            static_cast<int>(plain.size())
        );
        total = length;
        (void)EVP_EncryptFinal_ex(ctx, out.data() + total, &length);
        total += length;
        std::array<unsigned char, 16> tag{};
        (void)EVP_CIPHER_CTX_ctrl(ctx, EVP_CTRL_GCM_GET_TAG, 16, tag.data());
        EVP_CIPHER_CTX_free(ctx);

        std::vector<std::byte> packed;
        packed.reserve(iv.size() + static_cast<std::size_t>(total) + tag.size());
        packed.insert(packed.end(), iv.begin(), iv.end());
        for (int i = 0; i < total; ++i) {
            packed.push_back(static_cast<std::byte>(out[static_cast<std::size_t>(i)]));
        }
        for (const unsigned char value: tag) {
            packed.push_back(static_cast<std::byte>(value));
        }
        return "v1:" + base64_encode(std::span<const std::byte>{packed});
    }

    [[nodiscard]] std::optional<std::string> decrypt(std::string_view stored) const
    {
        if (!stored.starts_with("v1:")) {
            return std::nullopt;
        }
        const auto packed = base64_decode(stored.substr(3));
        if (!packed || packed->size() < 28) {
            return std::nullopt;
        }
        const std::span<const std::byte> bytes{*packed};
        const std::span<const std::byte> iv = bytes.first(12);
        const std::span<const std::byte> tag = bytes.last(16);
        const std::span<const std::byte> cipher = bytes.subspan(12, bytes.size() - 28);

        EVP_CIPHER_CTX* ctx = EVP_CIPHER_CTX_new();
        if (ctx == nullptr) {
            return std::nullopt;
        }
        std::vector<unsigned char> out(cipher.size() + 16);
        int length = 0;
        int total = 0;
        (void)EVP_DecryptInit_ex(ctx, EVP_aes_256_gcm(), nullptr, nullptr, nullptr);
        (void)EVP_CIPHER_CTX_ctrl(
            ctx,
            EVP_CTRL_GCM_SET_IVLEN,
            static_cast<int>(iv.size()),
            nullptr
        );
        (void)EVP_DecryptInit_ex(
            ctx,
            nullptr,
            nullptr,
            reinterpret_cast<const unsigned char*>(m_key.data()),
            reinterpret_cast<const unsigned char*>(iv.data())
        );
        (void)EVP_DecryptUpdate(
            ctx,
            out.data(),
            &length,
            reinterpret_cast<const unsigned char*>(cipher.data()),
            static_cast<int>(cipher.size())
        );
        total = length;
        (void)EVP_CIPHER_CTX_ctrl(
            ctx,
            EVP_CTRL_GCM_SET_TAG,
            16,
            const_cast<unsigned char*>(reinterpret_cast<const unsigned char*>(tag.data()))
        );
        const int final = EVP_DecryptFinal_ex(ctx, out.data() + total, &length);
        EVP_CIPHER_CTX_free(ctx);
        if (final != 1) {
            return std::nullopt;
        }
        total += length;
        return std::string{
            reinterpret_cast<const char*>(out.data()),
            static_cast<std::size_t>(total),
        };
    }

private:
    std::vector<std::byte> m_key;
};

} // namespace core::crypto
