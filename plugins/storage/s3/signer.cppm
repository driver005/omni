module;

#include <openssl/evp.h>
#include <openssl/hmac.h>

export module plugin_storage_s3:signer;

import std;
import :config;

export namespace plugin::storage::s3 {

/** @brief AWS SigV4 signer for the small S3 operations storage needs. */
class S3Signer
{
public:
    class SignedRequest
    {
    public:
        std::string method{};
        std::string url{};
        std::vector<std::string> headers{};
    };

    explicit S3Signer(S3Config config) :
        m_config{std::move(config)}
    {
    }

    [[nodiscard]] SignedRequest sign(
        std::string_view method,
        std::string_view key,
        std::span<const std::byte> payload
    ) const
    {
        const std::string timestamp = amz_date();
        const std::string date = timestamp.substr(0, 8);
        const std::string payload_hash = sha256_hex(payload);
        const std::string canonical_uri = m_config.object_path(key);
        const std::string host =
            m_config.path_style ? m_config.host() : m_config.bucket + "." + m_config.host();

        const std::string canonical_headers =
            "host:" + host + "\n" +
            "x-amz-content-sha256:" + payload_hash + "\n" +
            "x-amz-date:" + timestamp + "\n";
        const std::string signed_headers = "host;x-amz-content-sha256;x-amz-date";

        const std::string canonical_request =
            std::string{method} + "\n" + canonical_uri + "\n" + "\n" +
            canonical_headers + "\n" + signed_headers + "\n" + payload_hash;

        const std::string scope =
            date + "/" + m_config.region + "/s3/aws4_request";
        const std::string string_to_sign =
            "AWS4-HMAC-SHA256\n" + timestamp + "\n" + scope + "\n" +
            sha256_hex(std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(canonical_request.data()),
                canonical_request.size(),
            });

        const std::string signing_key = signing_key_for(date);
        const std::string signature = hex(hmac_sha256(
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(signing_key.data()),
                signing_key.size(),
            },
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(string_to_sign.data()),
                string_to_sign.size(),
            }
        ));

        SignedRequest request;
        request.method = std::string{method};
        request.url = m_config.object_url(key);
        request.headers = {
            "Host: " + host,
            "x-amz-content-sha256: " + payload_hash,
            "x-amz-date: " + timestamp,
            "Authorization: AWS4-HMAC-SHA256 Credential=" + m_config.access_key + "/" +
                scope + ", SignedHeaders=" + signed_headers + ", Signature=" + signature,
        };
        return request;
    }

private:
    [[nodiscard]] static std::string amz_date()
    {
        const auto now = std::chrono::system_clock::now();
        const auto time = std::chrono::system_clock::to_time_t(now);
        std::tm tm{};
        gmtime_r(&time, &tm);
        return std::format(
            "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
            tm.tm_year + 1900,
            tm.tm_mon + 1,
            tm.tm_mday,
            tm.tm_hour,
            tm.tm_min,
            tm.tm_sec
        );
    }

    [[nodiscard]] std::string signing_key_for(std::string_view date) const
    {
        auto key = hmac_sha256(
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>("AWS4"),
                4,
            },
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(m_config.secret_key.data()),
                m_config.secret_key.size(),
            }
        );
        const std::array<std::string_view, 4> parts{
            date,
            m_config.region,
            "s3",
            "aws4_request",
        };
        for (const std::string_view part: parts) {
            key = hmac_sha256(
                std::span<const std::byte>{
                    reinterpret_cast<const std::byte*>(key.data()),
                    key.size(),
                },
                std::span<const std::byte>{
                    reinterpret_cast<const std::byte*>(part.data()),
                    part.size(),
                }
            );
        }
        return std::string{
            reinterpret_cast<const char*>(key.data()),
            key.size(),
        };
    }

    [[nodiscard]] static std::vector<std::byte> hmac_sha256(
        std::span<const std::byte> key,
        std::span<const std::byte> data
    )
    {
        unsigned char digest[EVP_MAX_MD_SIZE];
        unsigned int length = 0;
        (void)HMAC(
            EVP_sha256(),
            reinterpret_cast<const unsigned char*>(key.data()),
            static_cast<int>(key.size()),
            reinterpret_cast<const unsigned char*>(data.data()),
            data.size(),
            digest,
            &length
        );
        std::vector<std::byte> out(length);
        for (unsigned int i = 0; i < length; ++i) {
            out[i] = static_cast<std::byte>(digest[i]);
        }
        return out;
    }

    [[nodiscard]] static std::string sha256_hex(std::span<const std::byte> data)
    {
        unsigned char digest[EVP_MAX_MD_SIZE];
        unsigned int length = 0;
        (void)EVP_Digest(
            data.data(),
            data.size(),
            digest,
            &length,
            EVP_sha256(),
            nullptr
        );
        return hex(std::span<const std::byte>(
            reinterpret_cast<const std::byte*>(digest),
            length
        ));
    }

    [[nodiscard]] static std::string hex(std::span<const std::byte> data)
    {
        std::string out;
        out.reserve(data.size() * 2);
        for (const std::byte value: data) {
            out += std::format("{:02x}", static_cast<unsigned>(value));
        }
        return out;
    }

    S3Config m_config;
};

} // namespace plugin::storage::s3
