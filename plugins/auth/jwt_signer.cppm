export module plugin_auth:jwt_signer;

import std;
import core_crypto;
import interfaces;
import :status;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::auth {

/**
 * @brief HMAC-SHA256 JWT signer/verifier using the shared core_crypto
 * primitive. The signing key is generated at construction, never copied out,
 * and no crypto primitive is hand-written.
 */
class JwtSigner : public interfaces::auth::ITokenSigner
{
public:
    JwtSigner()
    {
        [[maybe_unused]] const bool ready = core::crypto::fill_random(std::span<unsigned char>{
            m_key.data(),
            m_key.size(),
        });
    }

    /** @brief Signs a payload string, returning "<header>.<payload>.<sig>". */
    [[nodiscard]] std::string sign(std::string_view payload) const
    {
        const std::string header = b64url(R"({"alg":"HS256","typ":"JWT"})");
        const std::string body = b64url(payload);
        const std::string signing_input = header + "." + body;
        const std::string_view key{
            reinterpret_cast<const char*>(m_key.data()),
            m_key.size(),
        };
        const auto signature = core::crypto::hmac_sha256(key, signing_input);
        return signing_input + "." +
               b64url(
                   std::string_view{
                       reinterpret_cast<const char*>(signature.data()),
                       signature.size()
                   }
               );
    }

    /** @brief Verifies signature and returns the payload, or nullopt. */
    [[nodiscard]] std::optional<std::string> verify(std::string_view token) const
    {
        const auto first = token.find('.');
        const auto second =
            first == std::string_view::npos ? std::string_view::npos : token.find('.', first + 1);
        if (first == std::string_view::npos || second == std::string_view::npos) {
            return std::nullopt;
        }
        const auto signing_input = token.substr(0, second);
        const auto encoded_signature = token.substr(second + 1);
        const auto decoded = b64url_decode(encoded_signature);
        if (!decoded || decoded->size() != 32) {
            return std::nullopt;
        }
        const std::string_view key{
            reinterpret_cast<const char*>(m_key.data()),
            m_key.size(),
        };
        const auto expected = core::crypto::hmac_sha256(key, signing_input);
        const std::span<const std::byte> provided{
            reinterpret_cast<const std::byte*>(decoded->data()),
            decoded->size(),
        };
        if (!core::crypto::constant_time_equal(expected, provided)) {
            return std::nullopt;
        }
        return b64url_decode(token.substr(first + 1, second - first - 1));
    }

private:
    [[nodiscard]] std::string b64url(std::string_view input) const
    {
        static constexpr char TABLE[] =
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        std::string out;
        out.reserve((input.size() * 4 / 3) + 4);
        std::size_t i = 0;
        while (i + 2 < input.size()) {
            const unsigned value = (static_cast<unsigned char>(input[i]) << 16) |
                                   (static_cast<unsigned char>(input[i + 1]) << 8) |
                                   static_cast<unsigned char>(input[i + 2]);
            out += TABLE[(value >> 18) & 63];
            out += TABLE[(value >> 12) & 63];
            out += TABLE[(value >> 6) & 63];
            out += TABLE[value & 63];
            i += 3;
        }
        if (i < input.size()) {
            unsigned value = static_cast<unsigned char>(input[i]) << 16;
            if (i + 1 < input.size()) {
                value |= static_cast<unsigned char>(input[i + 1]) << 8;
            }
            out += TABLE[(value >> 18) & 63];
            out += TABLE[(value >> 12) & 63];
            if (i + 1 < input.size()) {
                out += TABLE[(value >> 6) & 63];
            }
        }
        return out;
    }

    [[nodiscard]] std::optional<std::string> b64url_decode(std::string_view input) const
    {
        if (input.size() % 4 == 1) {
            return std::nullopt;
        }
        std::string out;
        out.reserve(input.size() * 3 / 4);
        unsigned buffer = 0;
        int bits = 0;
        for (const char c: input) {
            int value = -1;
            if (c >= 'A' && c <= 'Z') {
                value = c - 'A';
            } else if (c >= 'a' && c <= 'z') {
                value = c - 'a' + 26;
            } else if (c >= '0' && c <= '9') {
                value = c - '0' + 52;
            } else if (c == '-') {
                value = 62;
            } else if (c == '_') {
                value = 63;
            }
            if (value < 0) {
                return std::nullopt;
            }
            buffer = (buffer << 6) | static_cast<unsigned>(value);
            bits += 6;
            if (bits >= 8) {
                bits -= 8;
                out.push_back(static_cast<char>((buffer >> bits) & 0xFF));
            }
        }
        return out;
    }

    std::array<unsigned char, 32> m_key{};
};

} // namespace plugin::auth

#ifdef CONGELADO_TEST
namespace plugin::auth::tests {
using namespace boost::ut;

suite<"plugin_auth_jwt_signer"> plugin_auth_jwt_signer_suite = []
{
    "signs and verifies a payload"_test = []
    {
        const JwtSigner signer;
        const auto token = signer.sign(R"({"sub":"42"})");
        expect(token.find('.') != std::string::npos);
        const auto payload = signer.verify(token);
        expect(payload.has_value());
        expect(*payload == R"({"sub":"42"})");
        expect(!signer.verify("garbage").has_value());
    };

    "rejects a tampered signature"_test = []
    {
        const JwtSigner signer;
        auto token = signer.sign("payload");
        token.back() = token.back() == 'A' ? 'B' : 'A';
        expect(!signer.verify(token).has_value());
    };
};

} // namespace plugin::auth::tests
#endif
