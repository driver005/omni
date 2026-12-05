export module interfaces:auth;

import std;

export namespace interfaces::auth {

/** @brief An opaque session/access token with an expiry. */
class Token
{
public:
    using Clock = std::chrono::system_clock;

    Token() = default;

    Token(std::string value, Clock::time_point expires) :
        m_value{std::move(value)},
        m_expires{expires}
    {
    }

    [[nodiscard]] const std::string& value() const noexcept
    {
        return m_value;
    }

    [[nodiscard]] Clock::time_point expires() const noexcept
    {
        return m_expires;
    }

    [[nodiscard]] bool expired(Clock::time_point now = Clock::now()) const noexcept
    {
        return now >= m_expires;
    }

private:
    std::string m_value{};
    Clock::time_point m_expires{Clock::time_point::min()};
};

/** @brief Password hashing contract; encoded output is backend-specific. */
class IPasswordHasher
{
public:
    virtual ~IPasswordHasher() = default;

    [[nodiscard]] virtual std::optional<std::string>
    create(std::string_view password) const = 0;
    [[nodiscard]] virtual bool
    matches(std::string_view encoded, std::string_view password) const = 0;
};

/** @brief JWT/token signing contract. */
class ITokenSigner
{
public:
    virtual ~ITokenSigner() = default;

    [[nodiscard]] virtual std::string sign(std::string_view payload) const = 0;
    [[nodiscard]] virtual std::optional<std::string> verify(std::string_view token) const = 0;
};

/** @brief Session storage contract. */
class ISessionStore
{
public:
    virtual ~ISessionStore() = default;

    [[nodiscard]] virtual Token create(std::string user_id, std::chrono::minutes ttl) = 0;
    [[nodiscard]] virtual std::optional<std::string> find(std::string_view token) const = 0;
    virtual bool remove(std::string_view token) = 0;
    [[nodiscard]] virtual std::size_t size() const noexcept = 0;
};

} // namespace interfaces::auth
