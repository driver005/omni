export module plugin_notify_activitypub:http_signature;

import std;
import core_crypto;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::notify::activitypub {

/**
 * @brief HTTP Message Signatures (RFC 9421) primitive — HMAC-SHA256 via the
 * shared core_crypto helper. The signing secret is generated once at
 * construction and never leaves the class.
 */
class HttpSignature
{
public:
    HttpSignature()
    {
        std::array<unsigned char, 32> bytes{};
        if (core::crypto::fill_random(std::span<unsigned char>{bytes})) {
            m_secret.assign(bytes.begin(), bytes.end());
        }
    }

    explicit HttpSignature(std::vector<unsigned char> secret) :
        m_secret{std::move(secret)}
    {
    }

    [[nodiscard]] std::vector<unsigned char> sign(std::string_view message) const
    {
        const auto tag = core::crypto::hmac_sha256(
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(m_secret.data()),
                m_secret.size(),
            },
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(message.data()),
                message.size(),
            }
        );
        std::vector<unsigned char> signature(tag.size());
        for (std::size_t i = 0; i < tag.size(); ++i) {
            signature[i] = static_cast<unsigned char>(tag[i]);
        }
        return signature;
    }

    [[nodiscard]] bool
    verify(std::string_view message, std::span<const unsigned char> signature) const
    {
        const auto expected = sign(message);
        if (expected.size() != signature.size()) {
            return false;
        }
        return core::crypto::constant_time_equal(
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(expected.data()),
                expected.size(),
            },
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(signature.data()),
                signature.size(),
            }
        );
    }

    [[nodiscard]] bool valid() const noexcept
    {
        return !m_secret.empty();
    }

private:
    std::vector<unsigned char> m_secret{};
};

} // namespace plugin::notify::activitypub

#ifdef CONGELADO_TEST
namespace plugin::notify::activitypub::tests {
using namespace boost::ut;

suite<"plugin_notify_activitypub_http_signature"> plugin_notify_activitypub_http_signature_suite = []
{
    "signs and verifies a message"_test = []
    {
        HttpSignature signature;
        expect(signature.valid());
        const auto sig = signature.sign("(request-target): post /inbox");
        expect(sig.size() > 0);
        expect(signature.verify("(request-target): post /inbox", sig));
        expect(!signature.verify("(request-target): post /other", sig));
    };
};

} // namespace plugin::notify::activitypub::tests
#endif
