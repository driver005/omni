module;

#include <curl/curl.h>

export module plugin_storage_s3:backend;

import std;
import core_storage;
import :config;
import :signer;

export namespace plugin::storage::s3 {

/** @brief S3-compatible storage backend using SigV4 and libcurl. */
class S3Backend final : public core::storage::StorageBackend
{
public:
    explicit S3Backend(S3Config config) :
        m_config{std::move(config)},
        m_signer{m_config}
    {
        (void)curl_global_init(CURL_GLOBAL_DEFAULT);
    }

    [[nodiscard]] std::string_view name() const noexcept override
    {
        return "s3";
    }

    [[nodiscard]] core::storage::StorageResult write(std::string_view payload) override
    {
        const std::string key = std::format("blobs/{}-{}", now_value(), m_next++);
        const auto request = m_signer.sign(
            "PUT",
            key,
            std::span<const std::byte>{
                reinterpret_cast<const std::byte*>(payload.data()),
                payload.size(),
            }
        );
        const auto response = perform(request, payload);
        if (response.status < 200 || response.status >= 300) {
            return core::storage::StorageResult{
                core::storage::StorageResult::Status::FAILED,
                {},
                {},
            };
        }
        ++m_count;
        const std::string uri = "s3://" + m_config.bucket + "/" + key;
        return core::storage::StorageResult{
            core::storage::StorageResult::Status::OK,
            std::string{payload},
            core::storage::StorageRef{uri},
        };
    }

    [[nodiscard]] core::storage::StorageResult read(std::string_view uri) const override
    {
        const auto key = key_from_uri(uri);
        if (!key) {
            return core::storage::StorageResult{
                core::storage::StorageResult::Status::NOT_FOUND,
                {},
                {},
            };
        }
        const auto request = m_signer.sign("GET", *key, {});
        const auto response = perform(request, {});
        return core::storage::StorageResult{
            response.status >= 200 && response.status < 300
                ? core::storage::StorageResult::Status::OK
                : core::storage::StorageResult::Status::NOT_FOUND,
            response.body,
            core::storage::StorageRef{std::string{uri}},
        };
    }

    bool remove(std::string_view uri) override
    {
        const auto key = key_from_uri(uri);
        if (!key) {
            return false;
        }
        const auto request = m_signer.sign("DELETE", *key, {});
        const auto response = perform(request, {});
        if (response.status >= 200 && response.status < 300) {
            if (m_count > 0) {
                --m_count;
            }
            return true;
        }
        return false;
    }

    [[nodiscard]] std::size_t size() const noexcept override
    {
        return m_count;
    }

private:
    class CurlResponse
    {
    public:
        std::string body{};
        long status{0};
    };

    static std::size_t write_callback(char* data, std::size_t size, std::size_t count, void* user)
    {
        auto* body = static_cast<std::string*>(user);
        body->append(data, size * count);
        return size * count;
    }

    [[nodiscard]] static std::int64_t now_value()
    {
        return std::chrono::duration_cast<std::chrono::milliseconds>(
                   std::chrono::system_clock::now().time_since_epoch()
        )
            .count();
    }

    [[nodiscard]] std::optional<std::string> key_from_uri(std::string_view uri) const
    {
        const std::string prefix = "s3://" + m_config.bucket + "/";
        if (!uri.starts_with(prefix)) {
            return std::nullopt;
        }
        return std::string{uri.substr(prefix.size())};
    }

    [[nodiscard]] CurlResponse perform(
        const S3Signer::SignedRequest& request,
        std::string_view payload
    ) const
    {
        CurlResponse response;
        CURL* curl = curl_easy_init();
        if (curl == nullptr) {
            return response;
        }

        struct curl_slist* headers = nullptr;
        for (const std::string& header: request.headers) {
            headers = curl_slist_append(headers, header.c_str());
        }

        curl_easy_setopt(curl, CURLOPT_URL, request.url.c_str());
        curl_easy_setopt(curl, CURLOPT_HTTPHEADER, headers);
        curl_easy_setopt(curl, CURLOPT_CUSTOMREQUEST, request.method.c_str());
        curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, &S3Backend::write_callback);
        curl_easy_setopt(curl, CURLOPT_WRITEDATA, &response.body);
        curl_easy_setopt(curl, CURLOPT_NOSIGNAL, 1L);
        curl_easy_setopt(curl, CURLOPT_CONNECTTIMEOUT, 10L);
        curl_easy_setopt(curl, CURLOPT_TIMEOUT, 60L);
        if (!payload.empty()) {
            curl_easy_setopt(curl, CURLOPT_POSTFIELDS, payload.data());
            curl_easy_setopt(curl, CURLOPT_POSTFIELDSIZE, static_cast<long>(payload.size()));
        }

        const CURLcode result = curl_easy_perform(curl);
        if (result == CURLE_OK) {
            curl_easy_getinfo(curl, CURLINFO_RESPONSE_CODE, &response.status);
        }
        curl_slist_free_all(headers);
        curl_easy_cleanup(curl);
        return response;
    }

    S3Config m_config;
    S3Signer m_signer;
    std::atomic<std::uint64_t> m_next{1};
    std::atomic<std::size_t> m_count{0};
};

} // namespace plugin::storage::s3
