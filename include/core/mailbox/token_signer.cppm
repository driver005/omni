module;

#include <openssl/bn.h>
#include <openssl/evp.h>
#include <openssl/rsa.h>
#include <openssl/sha.h>

export module core_mailbox:token_signer;

import std;

export namespace core::mailbox {

/** @brief Privacy-Pass style blind RSA-3072 issuer/verifier. */
class BlindRsaIssuer
{
public:
    class Blinded
    {
    public:
        std::string blinded{};
        std::string inverse{};
    };

    explicit BlindRsaIssuer(int bits = 3072) :
        m_rsa{RSA_new()}
    {
        BIGNUM* exponent = BN_new();
        BN_set_word(exponent, RSA_F4);
        RSA_generate_key_ex(m_rsa, bits, exponent, nullptr);
        BN_free(exponent);
        RSA_get0_key(m_rsa, &m_n, &m_e, &m_d);
    }

    BlindRsaIssuer(const BlindRsaIssuer&) = delete;
    BlindRsaIssuer& operator=(const BlindRsaIssuer&) = delete;

    ~BlindRsaIssuer()
    {
        RSA_free(m_rsa);
    }

    [[nodiscard]] static std::string random_token()
    {
        std::array<unsigned char, 32> bytes{};
        for (auto& byte: bytes) {
            byte = static_cast<unsigned char>(std::rand() % 256);
        }
        return base64(bytes);
    }

    [[nodiscard]] Blinded blind(std::string_view token) const
    {
        BN_CTX* ctx = BN_CTX_new();
        BIGNUM* message = hash_to_bn(token);
        BIGNUM* r = BN_new();
        BIGNUM* blinded = BN_new();
        BIGNUM* inverse = BN_new();
        BIGNUM* re = BN_new();
        BN_rand_range(r, m_n);
        BN_mod_exp(re, r, m_e, m_n, ctx);
        BN_mod_mul(blinded, message, re, m_n, ctx);
        BN_mod_inverse(inverse, r, m_n, ctx);
        Blinded result{
            .blinded = bn_to_base64(blinded),
            .inverse = bn_to_base64(inverse),
        };
        BN_free(message);
        BN_free(r);
        BN_free(blinded);
        BN_free(inverse);
        BN_free(re);
        BN_CTX_free(ctx);
        return result;
    }

    [[nodiscard]] std::string sign_blinded(std::string_view blinded) const
    {
        BN_CTX* ctx = BN_CTX_new();
        BIGNUM* value = base64_to_bn(blinded);
        BIGNUM* signature = BN_new();
        BN_mod_exp(signature, value, m_d, m_n, ctx);
        std::string result = bn_to_base64(signature);
        BN_free(value);
        BN_free(signature);
        BN_CTX_free(ctx);
        return result;
    }

    [[nodiscard]] std::string unblind(
        std::string_view signature,
        std::string_view inverse
    ) const
    {
        BN_CTX* ctx = BN_CTX_new();
        BIGNUM* value = base64_to_bn(signature);
        BIGNUM* inv = base64_to_bn(inverse);
        BIGNUM* plain = BN_new();
        BN_mod_mul(plain, value, inv, m_n, ctx);
        std::string result = bn_to_base64(plain);
        BN_free(value);
        BN_free(inv);
        BN_free(plain);
        BN_CTX_free(ctx);
        return result;
    }

    [[nodiscard]] bool verify(std::string_view token, std::string_view signature) const
    {
        BN_CTX* ctx = BN_CTX_new();
        BIGNUM* expected = hash_to_bn(token);
        BIGNUM* sig = base64_to_bn(signature);
        BIGNUM* actual = BN_new();
        BN_mod_exp(actual, sig, m_e, m_n, ctx);
        const bool ok = BN_cmp(expected, actual) == 0;
        BN_free(expected);
        BN_free(sig);
        BN_free(actual);
        BN_CTX_free(ctx);
        return ok;
    }

private:
    [[nodiscard]] static BIGNUM* hash_to_bn(std::string_view token)
    {
        std::array<unsigned char, SHA256_DIGEST_LENGTH> digest{};
        SHA256(
            reinterpret_cast<const unsigned char*>(token.data()),
            token.size(),
            digest.data()
        );
        return BN_bin2bn(digest.data(), digest.size(), nullptr);
    }

    [[nodiscard]] static std::string bn_to_base64(const BIGNUM* value)
    {
        const int size = BN_num_bytes(value);
        std::vector<unsigned char> bytes(static_cast<std::size_t>(size));
        BN_bn2bin(value, bytes.data());
        return base64(bytes);
    }

    [[nodiscard]] static BIGNUM* base64_to_bn(std::string_view text)
    {
        const auto bytes = base64_decode(text);
        return BN_bin2bn(bytes.data(), static_cast<int>(bytes.size()), nullptr);
    }

    [[nodiscard]] static std::string base64(std::span<const unsigned char> data)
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

    [[nodiscard]] static std::vector<unsigned char> base64_decode(std::string_view text)
    {
        std::vector<unsigned char> out((text.size() / 4) * 3 + 3);
        const int length = EVP_DecodeBlock(
            out.data(),
            reinterpret_cast<const unsigned char*>(text.data()),
            static_cast<int>(text.size())
        );
        if (length < 0) {
            return {};
        }
        std::size_t padding = 0;
        while (padding < 2 && !text.empty() && text[text.size() - 1 - padding] == '=') {
            ++padding;
        }
        out.resize(static_cast<std::size_t>(length) - padding);
        return out;
    }

    RSA* m_rsa{nullptr};
    const BIGNUM* m_n{nullptr};
    const BIGNUM* m_e{nullptr};
    const BIGNUM* m_d{nullptr};
};

} // namespace core::mailbox
