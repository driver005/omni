export module plugin_auth:api_key_policy;

import std;
import interfaces;
import :api_key;
import :ghost;
import :permission;

export namespace plugin::auth {

/**
 * @brief In-memory API-key authorization policy.
 *
 * Keys are presented as `id:secret`. The id selects the stored key and the stored Argon2 hash
 * verifies the secret, so no plaintext secret is ever retained.
 */
class ApiKeyPolicy : public interfaces::auth::IApiKeyPolicy
{
public:
    ApiKeyPolicy() = default;

    void add_key(ApiKey key)
    {
        m_keys.push_back(std::move(key));
    }

    [[nodiscard]] interfaces::auth::AuthDecision authorize_key(
        std::string_view key,
        std::string_view resource,
        std::string_view action
    ) const override
    {
        const std::size_t separator = key.find(':');
        if (separator == std::string_view::npos) {
            return denied(401);
        }

        const std::string_view id = key.substr(0, separator);
        const std::string_view secret = key.substr(separator + 1);

        for (const ApiKey& candidate: m_keys) {
            if (candidate.id() != id) {
                continue;
            }
            if (!candidate.matches(secret)) {
                return denied(401);
            }
            const Permission needed = ghost::detail::needed_permission(resource, action);
            return candidate.permits(needed) ? permitted() : denied(403);
        }
        return denied(401);
    }

private:
    [[nodiscard]] static interfaces::auth::AuthDecision permitted()
    {
        return interfaces::auth::AuthDecision{.allowed = true, .status = 200, .error_json = {}};
    }

    [[nodiscard]] static interfaces::auth::AuthDecision denied(int status)
    {
        return interfaces::auth::AuthDecision{
            .allowed = false,
            .status = status,
            .error_json = {}
        };
    }

    std::vector<ApiKey> m_keys{};
};

} // namespace plugin::auth
