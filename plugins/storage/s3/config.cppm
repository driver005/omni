module;

#include <cstdlib>

export module plugin_storage_s3:config;

import std;

export namespace plugin::storage::s3 {

/** @brief S3-compatible endpoint configuration. */
class S3Config
{
public:
    S3Config() = default;

    S3Config(
        std::string endpoint,
        std::string bucket,
        std::string region,
        std::string access_key,
        std::string secret_key,
        bool path_style = true
    ) :
        endpoint{std::move(endpoint)},
        bucket{std::move(bucket)},
        region{std::move(region)},
        access_key{std::move(access_key)},
        secret_key{std::move(secret_key)},
        path_style{path_style}
    {
    }

    [[nodiscard]] static S3Config from_env()
    {
        S3Config config;
        config.endpoint = env("S3_ENDPOINT", "http://localhost:9000");
        config.bucket = env("S3_BUCKET", "omni");
        config.region = env("S3_REGION", "us-east-1");
        config.access_key = env("S3_ACCESS_KEY", "");
        config.secret_key = env("S3_SECRET_KEY", "");
        config.path_style = env("S3_PATH_STYLE", "true") != "false";
        return config;
    }

    [[nodiscard]] bool valid() const noexcept
    {
        return !endpoint.empty() && !bucket.empty() && !region.empty() &&
               !access_key.empty() && !secret_key.empty();
    }

    [[nodiscard]] std::string host() const
    {
        const auto scheme = endpoint.find("://");
        std::string value = scheme == std::string::npos
                                ? endpoint
                                : endpoint.substr(scheme + 3);
        while (!value.empty() && value.back() == '/') {
            value.pop_back();
        }
        return value;
    }

    [[nodiscard]] std::string scheme() const
    {
        const auto scheme = endpoint.find("://");
        return scheme == std::string::npos ? "http" : endpoint.substr(0, scheme);
    }

    [[nodiscard]] std::string object_path(std::string_view key) const
    {
        const std::string encoded = encode_path(key);
        return path_style ? "/" + bucket + "/" + encoded : "/" + encoded;
    }

    [[nodiscard]] std::string object_url(std::string_view key) const
    {
        if (path_style) {
            return endpoint + object_path(key);
        }
        return scheme() + "://" + bucket + "." + host() + "/" + encode_path(key);
    }

    [[nodiscard]] static std::string encode_path(std::string_view text)
    {
        std::string out;
        out.reserve(text.size());
        for (const unsigned char c: text) {
            const bool unreserved =
                (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') ||
                (c >= '0' && c <= '9') || c == '-' || c == '_' || c == '.' || c == '~' ||
                c == '/';
            if (unreserved) {
                out.push_back(static_cast<char>(c));
            } else {
                out += std::format("%{:02X}", c);
            }
        }
        return out;
    }

    std::string endpoint{};
    std::string bucket{};
    std::string region{};
    std::string access_key{};
    std::string secret_key{};
    bool path_style{true};

private:
    [[nodiscard]] static std::string env(const char* name, const char* fallback)
    {
        const char* value = std::getenv(name);
        return value == nullptr ? std::string{fallback} : std::string{value};
    }
};

} // namespace plugin::storage::s3
