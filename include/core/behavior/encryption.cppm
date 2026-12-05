module;

#include <openssl/evp.h>
#include <openssl/rand.h>

export module core_behavior:encryption;

import std;
import core_database;
import core_serde;
import :model;
import :rest_types;

export namespace core::behavior {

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
        if (hex.size() != 64) {
            return std::nullopt;
        }
        std::vector<std::byte> key;
        key.reserve(32);
        for (std::size_t i = 0; i < hex.size(); i += 2) {
            unsigned value = 0;
            const auto result = std::from_chars(hex.data() + i, hex.data() + i + 2, value, 16);
            if (result.ec != std::errc{}) {
                return std::nullopt;
            }
            key.push_back(static_cast<std::byte>(value));
        }
        return Aes256Gcm{std::move(key)};
    }

    [[nodiscard]] std::string encrypt(std::string_view plain) const
    {
        std::array<unsigned char, 12> iv{};
        if (RAND_bytes(iv.data(), static_cast<int>(iv.size())) != 1) {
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
            iv.data()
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

        std::vector<unsigned char> packed;
        packed.insert(packed.end(), iv.begin(), iv.end());
        packed.insert(packed.end(), out.begin(), out.begin() + total);
        packed.insert(packed.end(), tag.begin(), tag.end());
        return "v1:" + base64_encode(packed);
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
        const std::span<const unsigned char> bytes{*packed};
        const std::span<const unsigned char> iv = bytes.first(12);
        const std::span<const unsigned char> tag = bytes.last(16);
        const std::span<const unsigned char> cipher = bytes.subspan(12, bytes.size() - 28);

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
            iv.data()
        );
        (void)EVP_DecryptUpdate(
            ctx,
            out.data(),
            &length,
            cipher.data(),
            static_cast<int>(cipher.size())
        );
        total = length;
        (void)EVP_CIPHER_CTX_ctrl(
            ctx,
            EVP_CTRL_GCM_SET_TAG,
            16,
            const_cast<unsigned char*>(tag.data())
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
    [[nodiscard]] static std::string base64_encode(std::span<const unsigned char> data)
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

    [[nodiscard]] static std::optional<std::vector<unsigned char>>
    base64_decode(std::string_view text)
    {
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
        return out;
    }

    std::vector<std::byte> m_key;
};

/** @brief Applies a FieldCipherOptions to the string fields of one model. */
template<class T>
class FieldCipher
{
public:
    FieldCipher(const RestModel<T>& model, const FieldCipherOptions& options) :
        m_model{&model},
        m_options{&options}
    {
    }

    void encrypt(T& row) const
    {
        if (m_options->enabled()) {
            apply(row, m_options->encrypt);
        }
    }

    void decrypt(T& row) const
    {
        if (m_options->enabled()) {
            apply(row, m_options->decrypt);
        }
    }

private:
    void apply(T& row, const std::function<std::string(std::string_view)>& transform) const
    {
        for (const std::string& field: m_options->fields) {
            (void)m_model->with_field(
                field,
                [&](auto descriptor)
                {
                    using Descriptor = decltype(descriptor);
                    const auto& value = serde::field_value<Descriptor>(row);
                    using V = std::remove_cvref_t<decltype(value)>;
                    if constexpr (std::same_as<V, std::string>) {
                        if (!value.empty()) {
                            serde::set_field_value<Descriptor>(row, transform(value));
                        }
                    }
                }
            );
        }
    }

    const RestModel<T>* m_model{nullptr};
    const FieldCipherOptions* m_options{nullptr};
};

} // namespace core::behavior
