export module interfaces:permission;

import std;

export namespace interfaces::auth {

/** @brief Which API surface a request arrived on. */
enum class ApiContext
{
    ADMIN_API,
    CONTENT_API,
    MEMBERS_APP,
    INTERNAL,
    SYSTEM,
    ANONYMOUS
};

/** @brief The identity a permission decision is made for. */
class Principal
{
    public:
    ApiContext context{ApiContext::ANONYMOUS};
    std::string id{};
    std::string role{};
    std::set<std::string> permissions{};
    bool staff{false};
};

/** @brief Outcome of a permission check. */
class AuthDecision
{
    public:
    bool allowed{false};
    int status{200};
    std::string error_json{};
};

/** @brief Resource/action authorization contract. */
class IPermissionService
{
public:
    virtual ~IPermissionService() = default;

    [[nodiscard]] virtual AuthDecision authorize(
        const Principal& principal,
        std::string_view resource,
        std::string_view action,
        std::string_view id = {}
    ) const = 0;

    [[nodiscard]] virtual bool is_staff(std::string_view role) const = 0;
};

/** @brief API-key authorization contract. */
class IApiKeyPolicy
{
public:
    virtual ~IApiKeyPolicy() = default;

    [[nodiscard]] virtual AuthDecision authorize_key(
        std::string_view key,
        std::string_view resource,
        std::string_view action
    ) const = 0;
};

} // namespace interfaces::auth
