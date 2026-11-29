module;
#define UUID_SYSTEM_GENERATOR
#include <simdjson.h>
#include <toml++/toml.hpp>
#include <uuid.h>
export module app_model:user;

import core_serde;
import core_behavior;

import std;
import app_connector;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace app::model::user {

class AcceptInviteFromEmailRequest
{
public:
    void set_token(std::string value)
    {
        token = std::move(value);
    }

    [[nodiscard]] const std::string& get_token() const noexcept
    {
        return token;
    }

    std::string token{};
};

enum class AcceptInviteResponse
{
    Token,
    Status,
};

class ApiVersionValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class AuthIdAndThemeIdQueryParam
{
public:
    void set_auth_id(std::optional<std::string> value)
    {
        auth_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_auth_id() const noexcept
    {
        return auth_id;
    }

    void set_theme_id(std::optional<std::string> value)
    {
        theme_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_theme_id() const noexcept
    {
        return theme_id;
    }

    std::optional<std::string> auth_id{};
    std::optional<std::string> theme_id{};
};

class AuthSelectRequest
{
public:
    void set_id(std::optional<std::string> value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_id() const noexcept
    {
        return id;
    }

    std::optional<std::string> id{};
};

class AuthorizeResponse
{
public:
    void set_is_email_sent(bool value)
    {
        is_email_sent = std::move(value);
    }

    [[nodiscard]] const bool& get_is_email_sent() const noexcept
    {
        return is_email_sent;
    }

    void set_user_id(std::string value)
    {
        user_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_user_id() const noexcept
    {
        return user_id;
    }

    bool is_email_sent{};
    std::string user_id{};
};

class AuthorizeTokenRequest
{
public:
    void set_token(std::string value)
    {
        token = std::move(value);
    }

    [[nodiscard]] const std::string& get_token() const noexcept
    {
        return token;
    }

    void set_permission(std::string value)
    {
        permission = std::move(value);
    }

    [[nodiscard]] const std::string& get_permission() const noexcept
    {
        return permission;
    }

    std::string token{};
    std::string permission{};
};

class ChangePasswordRequest
{
public:
    void set_new_password(std::string value)
    {
        new_password = std::move(value);
    }

    [[nodiscard]] const std::string& get_new_password() const noexcept
    {
        return new_password;
    }

    void set_old_password(std::string value)
    {
        old_password = std::move(value);
    }

    [[nodiscard]] const std::string& get_old_password() const noexcept
    {
        return old_password;
    }

    std::string new_password{};
    std::string old_password{};
};

class EmailValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class EntityTypeValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class GetSsoAuthUrlRequest
{
public:
    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    std::string id{};
};

class GetUserAuthenticationMethodsRequest
{
public:
    void set_auth_id(std::optional<std::string> value)
    {
        auth_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_auth_id() const noexcept
    {
        return auth_id;
    }

    void set_email_domain(std::optional<std::string> value)
    {
        email_domain = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_email_domain() const noexcept
    {
        return email_domain;
    }

    std::optional<std::string> auth_id{};
    std::optional<std::string> email_domain{};
};

enum class InvitationAcceptanceStatus
{
    AlreadyAccepted,
    SuccessfullyAccepted,
};

class IssueEmbeddedTokenResponse
{
public:
    void set_token(std::string value)
    {
        token = std::move(value);
    }

    [[nodiscard]] const std::string& get_token() const noexcept
    {
        return token;
    }

    std::string token{};
};

class ListUsersInternalRequest
{
public:
    void set_user_ids(std::vector<std::string> value)
    {
        user_ids = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_user_ids() const noexcept
    {
        return user_ids;
    }

    std::vector<std::string> user_ids{};
};

class MerchantAccountRequestTypeValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MerchantAccountTypeValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MerchantIdValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class MerchantProductTypeValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class NameIdUnit
{
public:
    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    std::string name{};
    std::string id{};
};

class OfferEngineCredentialSourceValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class OpenIdConnectPrivateConfig
{
public:
    void set_base_url(std::string value)
    {
        base_url = std::move(value);
    }

    [[nodiscard]] const std::string& get_base_url() const noexcept
    {
        return base_url;
    }

    void set_client_id(std::string value)
    {
        client_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_client_id() const noexcept
    {
        return client_id;
    }

    void set_client_secret(std::string value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::string& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_private_key(std::optional<std::string> value)
    {
        private_key = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_private_key() const noexcept
    {
        return private_key;
    }

    std::string base_url{};
    std::string client_id{};
    std::string client_secret{};
    std::optional<std::string> private_key{};
};

enum class OpenIdProvider
{
    Okta,
};

class OptionalEncryptableNameValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class OrganizationIdValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class OrganizationTypeValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class OwnerValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class PlatformAccountCreateRequest
{
public:
    void set_organization_name(std::string value)
    {
        organization_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_organization_name() const noexcept
    {
        return organization_name;
    }

    std::string organization_name{};
};

class RecoveryCodes
{
public:
    void set_recovery_codes(std::vector<std::string> value)
    {
        recovery_codes = std::move(value);
    }

    [[nodiscard]] const std::vector<std::string>& get_recovery_codes() const noexcept
    {
        return recovery_codes;
    }

    std::vector<std::string> recovery_codes{};
};

class ResetPasswordRequest
{
public:
    void set_token(std::string value)
    {
        token = std::move(value);
    }

    [[nodiscard]] const std::string& get_token() const noexcept
    {
        return token;
    }

    void set_password(std::string value)
    {
        password = std::move(value);
    }

    [[nodiscard]] const std::string& get_password() const noexcept
    {
        return password;
    }

    std::string token{};
    std::string password{};
};

class RotatePasswordRequest
{
public:
    void set_password(std::string value)
    {
        password = std::move(value);
    }

    [[nodiscard]] const std::string& get_password() const noexcept
    {
        return password;
    }

    std::string password{};
};

class SecretSerdeValueValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class SkipTwoFactorAuthQueryParam
{
public:
    void set_skip_two_factor_auth(std::optional<bool> value)
    {
        skip_two_factor_auth = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_skip_two_factor_auth() const noexcept
    {
        return skip_two_factor_auth;
    }

    std::optional<bool> skip_two_factor_auth{};
};

class SsoSignInRequest
{
public:
    void set_state(std::string value)
    {
        state = std::move(value);
    }

    [[nodiscard]] const std::string& get_state() const noexcept
    {
        return state;
    }

    void set_code(std::string value)
    {
        code = std::move(value);
    }

    [[nodiscard]] const std::string& get_code() const noexcept
    {
        return code;
    }

    std::string state{};
    std::string code{};
};

class TokenPurposeValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class TotpSecret
{
public:
    void set_secret(std::string value)
    {
        secret = std::move(value);
    }

    [[nodiscard]] const std::string& get_secret() const noexcept
    {
        return secret;
    }

    void set_totp_url(std::string value)
    {
        totp_url = std::move(value);
    }

    [[nodiscard]] const std::string& get_totp_url() const noexcept
    {
        return totp_url;
    }

    std::string secret{};
    std::string totp_url{};
};

class TwoFactorAuthAttempts
{
public:
    void set_is_completed(bool value)
    {
        is_completed = std::move(value);
    }

    [[nodiscard]] const bool& get_is_completed() const noexcept
    {
        return is_completed;
    }

    void set_remaining_attempts(std::uint8_t value)
    {
        remaining_attempts = std::move(value);
    }

    [[nodiscard]] const std::uint8_t& get_remaining_attempts() const noexcept
    {
        return remaining_attempts;
    }

    bool is_completed{};
    std::uint8_t remaining_attempts{};
};

class TwoFactorAuthStatusResponse
{
public:
    void set_totp(bool value)
    {
        totp = std::move(value);
    }

    [[nodiscard]] const bool& get_totp() const noexcept
    {
        return totp;
    }

    void set_recovery_code(bool value)
    {
        recovery_code = std::move(value);
    }

    [[nodiscard]] const bool& get_recovery_code() const noexcept
    {
        return recovery_code;
    }

    bool totp{};
    bool recovery_code{};
};

class UpdateUserAccountDetailsRequest
{
public:
    void set_name(std::optional<std::string> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_name() const noexcept
    {
        return name;
    }

    std::optional<std::string> name{};
};

enum class UpdateUserAuthenticationMethodRequest
{
    AuthMethod,
    EmailDomain,
};

class UserAuthTypeValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class UserFromEmailRequest
{
public:
    void set_token(std::string value)
    {
        token = std::move(value);
    }

    [[nodiscard]] const std::string& get_token() const noexcept
    {
        return token;
    }

    std::string token{};
};

class UserKeyTransferRequest
{
public:
    void set_from(std::uint32_t value)
    {
        from = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_from() const noexcept
    {
        return from;
    }

    void set_limit(std::uint32_t value)
    {
        limit = std::move(value);
    }

    [[nodiscard]] const std::uint32_t& get_limit() const noexcept
    {
        return limit;
    }

    std::uint32_t from{};
    std::uint32_t limit{};
};

class UserStatusValue
{
public:
    void set_value(std::string v)
    {
        value = std::move(v);
    }

    [[nodiscard]] const std::string& get_value() const noexcept
    {
        return value;
    }

    std::string value{};
};

class UserTransferKeyResponse
{
public:
    void set_total_transferred(std::size_t value)
    {
        total_transferred = std::move(value);
    }

    [[nodiscard]] const std::size_t& get_total_transferred() const noexcept
    {
        return total_transferred;
    }

    std::size_t total_transferred{};
};

class ValidateOnlyQueryParam
{
public:
    void set_status_check(std::optional<bool> value)
    {
        status_check = std::move(value);
    }

    [[nodiscard]] const std::optional<bool>& get_status_check() const noexcept
    {
        return status_check;
    }

    std::optional<bool> status_check{};
};

class VerifyEmailRequest
{
public:
    void set_token(std::string value)
    {
        token = std::move(value);
    }

    [[nodiscard]] const std::string& get_token() const noexcept
    {
        return token;
    }

    std::string token{};
};

class VerifyRecoveryCodeRequest
{
public:
    void set_recovery_code(std::string value)
    {
        recovery_code = std::move(value);
    }

    [[nodiscard]] const std::string& get_recovery_code() const noexcept
    {
        return recovery_code;
    }

    std::string recovery_code{};
};

class VerifyTotpRequest
{
public:
    void set_totp(std::string value)
    {
        totp = std::move(value);
    }

    [[nodiscard]] const std::string& get_totp() const noexcept
    {
        return totp;
    }

    std::string totp{};
};

class AuthMethodDetails
{
public:
    void set_auth_type(UserAuthTypeValue value)
    {
        auth_type = std::move(value);
    }

    [[nodiscard]] const UserAuthTypeValue& get_auth_type() const noexcept
    {
        return auth_type;
    }

    void set_name(std::optional<OpenIdProvider> value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::optional<OpenIdProvider>& get_name() const noexcept
    {
        return name;
    }

    UserAuthTypeValue auth_type{};
    std::optional<OpenIdProvider> name{};
};

class BeginTotpResponse
{
public:
    void set_secret(std::optional<TotpSecret> value)
    {
        secret = std::move(value);
    }

    [[nodiscard]] const std::optional<TotpSecret>& get_secret() const noexcept
    {
        return secret;
    }

    std::optional<TotpSecret> secret{};
};

class ConnectAccountRequest
{
public:
    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    EmailValue email{};
};

class CreateInternalUserRequest
{
public:
    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_password(std::string value)
    {
        password = std::move(value);
    }

    [[nodiscard]] const std::string& get_password() const noexcept
    {
        return password;
    }

    void set_role_id(std::string value)
    {
        role_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_role_id() const noexcept
    {
        return role_id;
    }

    std::string name{};
    EmailValue email{};
    std::string password{};
    std::string role_id{};
};

class CreateTenantUserRequest
{
public:
    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_password(std::string value)
    {
        password = std::move(value);
    }

    [[nodiscard]] const std::string& get_password() const noexcept
    {
        return password;
    }

    std::string name{};
    EmailValue email{};
    std::string password{};
};

class CreateUserAuthenticationMethodResponse
{
public:
    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    void set_auth_id(std::string value)
    {
        auth_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_auth_id() const noexcept
    {
        return auth_id;
    }

    void set_owner_id(std::string value)
    {
        owner_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_owner_id() const noexcept
    {
        return owner_id;
    }

    void set_owner_type(OwnerValue value)
    {
        owner_type = std::move(value);
    }

    [[nodiscard]] const OwnerValue& get_owner_type() const noexcept
    {
        return owner_type;
    }

    void set_auth_type(UserAuthTypeValue value)
    {
        auth_type = std::move(value);
    }

    [[nodiscard]] const UserAuthTypeValue& get_auth_type() const noexcept
    {
        return auth_type;
    }

    void set_email_domain(std::optional<std::string> value)
    {
        email_domain = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_email_domain() const noexcept
    {
        return email_domain;
    }

    void set_allow_signup(bool value)
    {
        allow_signup = std::move(value);
    }

    [[nodiscard]] const bool& get_allow_signup() const noexcept
    {
        return allow_signup;
    }

    std::string auth_id{};
    std::string owner_id{};
    OwnerValue owner_type{};
    UserAuthTypeValue auth_type{};
    std::optional<std::string> email_domain{};
    bool allow_signup{};
    std::string id{};
};

class EmbeddedTokenInfoResponse
{
public:
    void set_org_id(OrganizationIdValue value)
    {
        org_id = std::move(value);
    }

    [[nodiscard]] const OrganizationIdValue& get_org_id() const noexcept
    {
        return org_id;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_merchant_account_version(ApiVersionValue value)
    {
        merchant_account_version = std::move(value);
    }

    [[nodiscard]] const ApiVersionValue& get_merchant_account_version() const noexcept
    {
        return merchant_account_version;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    OrganizationIdValue org_id{};
    MerchantIdValue merchant_id{};
    ApiVersionValue merchant_account_version{};
    ProfileIdValue profile_id{};
};

class ForgotPasswordRequest
{
public:
    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    EmailValue email{};
};

class GetUserDetailsResponse
{
public:
    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_verification_days_left(std::optional<std::int64_t> value)
    {
        verification_days_left = std::move(value);
    }

    [[nodiscard]] const std::optional<std::int64_t>& get_verification_days_left() const noexcept
    {
        return verification_days_left;
    }

    void set_role_id(std::string value)
    {
        role_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_role_id() const noexcept
    {
        return role_id;
    }

    void set_user_id(std::string value)
    {
        user_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_user_id() const noexcept
    {
        return user_id;
    }

    void set_org_id(OrganizationIdValue value)
    {
        org_id = std::move(value);
    }

    [[nodiscard]] const OrganizationIdValue& get_org_id() const noexcept
    {
        return org_id;
    }

    void set_is_two_factor_auth_setup(bool value)
    {
        is_two_factor_auth_setup = std::move(value);
    }

    [[nodiscard]] const bool& get_is_two_factor_auth_setup() const noexcept
    {
        return is_two_factor_auth_setup;
    }

    void set_recovery_codes_left(std::optional<std::size_t> value)
    {
        recovery_codes_left = std::move(value);
    }

    [[nodiscard]] const std::optional<std::size_t>& get_recovery_codes_left() const noexcept
    {
        return recovery_codes_left;
    }

    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_entity_type(EntityTypeValue value)
    {
        entity_type = std::move(value);
    }

    [[nodiscard]] const EntityTypeValue& get_entity_type() const noexcept
    {
        return entity_type;
    }

    void set_theme_id(std::optional<std::string> value)
    {
        theme_id = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_theme_id() const noexcept
    {
        return theme_id;
    }

    void set_version(ApiVersionValue value)
    {
        version = std::move(value);
    }

    [[nodiscard]] const ApiVersionValue& get_version() const noexcept
    {
        return version;
    }

    void set_offer_engine_credential_source(OfferEngineCredentialSourceValue value)
    {
        offer_engine_credential_source = std::move(value);
    }

    [[nodiscard]] const OfferEngineCredentialSourceValue&
    get_offer_engine_credential_source() const noexcept
    {
        return offer_engine_credential_source;
    }

    MerchantIdValue merchant_id{};
    std::string name{};
    EmailValue email{};
    std::optional<std::int64_t> verification_days_left{};
    std::string role_id{};
    std::string user_id{};
    OrganizationIdValue org_id{};
    bool is_two_factor_auth_setup{};
    std::optional<std::size_t> recovery_codes_left{};
    ProfileIdValue profile_id{};
    EntityTypeValue entity_type{};
    std::optional<std::string> theme_id{};
    ApiVersionValue version{};
    OfferEngineCredentialSourceValue offer_engine_credential_source{};
};

class GetUserInternalDetailsResponse
{
public:
    void set_user_id(std::string value)
    {
        user_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_user_id() const noexcept
    {
        return user_id;
    }

    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_is_active(bool value)
    {
        is_active = std::move(value);
    }

    [[nodiscard]] const bool& get_is_active() const noexcept
    {
        return is_active;
    }

    std::string user_id{};
    std::string name{};
    EmailValue email{};
    bool is_active{};
};

class GetUserRoleDetailsRequest
{
public:
    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    EmailValue email{};
};

class GetUserRoleDetailsResponseV2
{
public:
    void set_role_id(std::string value)
    {
        role_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_role_id() const noexcept
    {
        return role_id;
    }

    void set_org(NameIdUnit value)
    {
        org = std::move(value);
    }

    [[nodiscard]] const NameIdUnit& get_org() const noexcept
    {
        return org;
    }

    void set_merchant(std::optional<NameIdUnit> value)
    {
        merchant = std::move(value);
    }

    [[nodiscard]] const std::optional<NameIdUnit>& get_merchant() const noexcept
    {
        return merchant;
    }

    void set_profile(std::optional<NameIdUnit> value)
    {
        profile = std::move(value);
    }

    [[nodiscard]] const std::optional<NameIdUnit>& get_profile() const noexcept
    {
        return profile;
    }

    void set_status(UserStatusValue value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const UserStatusValue& get_status() const noexcept
    {
        return status;
    }

    void set_entity_type(EntityTypeValue value)
    {
        entity_type = std::move(value);
    }

    [[nodiscard]] const EntityTypeValue& get_entity_type() const noexcept
    {
        return entity_type;
    }

    void set_role_name(std::string value)
    {
        role_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_role_name() const noexcept
    {
        return role_name;
    }

    std::string role_id{};
    NameIdUnit org{};
    std::optional<NameIdUnit> merchant{};
    std::optional<NameIdUnit> profile{};
    UserStatusValue status{};
    EntityTypeValue entity_type{};
    std::string role_name{};
};

class InviteMultipleUserResponse
{
public:
    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_is_email_sent(bool value)
    {
        is_email_sent = std::move(value);
    }

    [[nodiscard]] const bool& get_is_email_sent() const noexcept
    {
        return is_email_sent;
    }

    void set_password(std::optional<std::string> value)
    {
        password = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_password() const noexcept
    {
        return password;
    }

    void set_error(std::optional<std::string> value)
    {
        error = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_error() const noexcept
    {
        return error;
    }

    EmailValue email{};
    bool is_email_sent{};
    std::optional<std::string> password{};
    std::optional<std::string> error{};
};

class InviteUserRequest
{
public:
    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_role_id(std::string value)
    {
        role_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_role_id() const noexcept
    {
        return role_id;
    }

    EmailValue email{};
    std::string name{};
    std::string role_id{};
};

class ListMembersQueryParam
{
public:
    void set_access_level(EntityTypeValue value)
    {
        access_level = std::move(value);
    }

    [[nodiscard]] const EntityTypeValue& get_access_level() const noexcept
    {
        return access_level;
    }

    EntityTypeValue access_level{};
};

class ListOrgsForUserResponse
{
public:
    void set_org_id(OrganizationIdValue value)
    {
        org_id = std::move(value);
    }

    [[nodiscard]] const OrganizationIdValue& get_org_id() const noexcept
    {
        return org_id;
    }

    void set_org_name(std::optional<std::string> value)
    {
        org_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_org_name() const noexcept
    {
        return org_name;
    }

    void set_org_type(OrganizationTypeValue value)
    {
        org_type = std::move(value);
    }

    [[nodiscard]] const OrganizationTypeValue& get_org_type() const noexcept
    {
        return org_type;
    }

    OrganizationIdValue org_id{};
    std::optional<std::string> org_name{};
    OrganizationTypeValue org_type{};
};

class ListProfilesForUserInOrgAndMerchantAccountResponse
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    void set_profile_name(std::string value)
    {
        profile_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_profile_name() const noexcept
    {
        return profile_name;
    }

    ProfileIdValue profile_id{};
    std::string profile_name{};
};

class OpenIdConnect
{
public:
    void set_name(OpenIdProvider value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const OpenIdProvider& get_name() const noexcept
    {
        return name;
    }

    void set_base_url(std::string value)
    {
        base_url = std::move(value);
    }

    [[nodiscard]] const std::string& get_base_url() const noexcept
    {
        return base_url;
    }

    void set_client_id(std::string value)
    {
        client_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_client_id() const noexcept
    {
        return client_id;
    }

    void set_client_secret(std::string value)
    {
        client_secret = std::move(value);
    }

    [[nodiscard]] const std::string& get_client_secret() const noexcept
    {
        return client_secret;
    }

    void set_private_key(std::optional<std::string> value)
    {
        private_key = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_private_key() const noexcept
    {
        return private_key;
    }

    OpenIdProvider name{};
    std::string base_url{};
    std::string client_id{};
    std::string client_secret{};
    std::optional<std::string> private_key{};
};

class OpenIdConnectPublicConfig
{
public:
    void set_name(OpenIdProvider value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const OpenIdProvider& get_name() const noexcept
    {
        return name;
    }

    OpenIdProvider name{};
};

class PlatformAccountCreateResponse
{
public:
    void set_org_id(OrganizationIdValue value)
    {
        org_id = std::move(value);
    }

    [[nodiscard]] const OrganizationIdValue& get_org_id() const noexcept
    {
        return org_id;
    }

    void set_org_name(std::optional<std::string> value)
    {
        org_name = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_org_name() const noexcept
    {
        return org_name;
    }

    void set_org_type(OrganizationTypeValue value)
    {
        org_type = std::move(value);
    }

    [[nodiscard]] const OrganizationTypeValue& get_org_type() const noexcept
    {
        return org_type;
    }

    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_merchant_account_type(MerchantAccountTypeValue value)
    {
        merchant_account_type = std::move(value);
    }

    [[nodiscard]] const MerchantAccountTypeValue& get_merchant_account_type() const noexcept
    {
        return merchant_account_type;
    }

    OrganizationIdValue org_id{};
    std::optional<std::string> org_name{};
    OrganizationTypeValue org_type{};
    MerchantIdValue merchant_id{};
    MerchantAccountTypeValue merchant_account_type{};
};

class ReInviteUserRequest
{
public:
    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    EmailValue email{};
};

class SendVerifyEmailRequest
{
public:
    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    EmailValue email{};
};

class SignUpRequest
{
public:
    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_password(std::string value)
    {
        password = std::move(value);
    }

    [[nodiscard]] const std::string& get_password() const noexcept
    {
        return password;
    }

    EmailValue email{};
    std::string password{};
};

class SignUpWithMerchantIdRequest
{
public:
    void set_name(std::string value)
    {
        name = std::move(value);
    }

    [[nodiscard]] const std::string& get_name() const noexcept
    {
        return name;
    }

    void set_email(EmailValue value)
    {
        email = std::move(value);
    }

    [[nodiscard]] const EmailValue& get_email() const noexcept
    {
        return email;
    }

    void set_password(std::string value)
    {
        password = std::move(value);
    }

    [[nodiscard]] const std::string& get_password() const noexcept
    {
        return password;
    }

    void set_company_name(std::string value)
    {
        company_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_company_name() const noexcept
    {
        return company_name;
    }

    void set_organization_type(std::optional<OrganizationTypeValue> value)
    {
        organization_type = std::move(value);
    }

    [[nodiscard]] const std::optional<OrganizationTypeValue>& get_organization_type() const noexcept
    {
        return organization_type;
    }

    std::string name{};
    EmailValue email{};
    std::string password{};
    std::string company_name{};
    std::optional<OrganizationTypeValue> organization_type{};
};

class SwitchMerchantRequest
{
public:
    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    MerchantIdValue merchant_id{};
};

class SwitchOrganizationRequest
{
public:
    void set_org_id(OrganizationIdValue value)
    {
        org_id = std::move(value);
    }

    [[nodiscard]] const OrganizationIdValue& get_org_id() const noexcept
    {
        return org_id;
    }

    OrganizationIdValue org_id{};
};

class SwitchProfileRequest
{
public:
    void set_profile_id(ProfileIdValue value)
    {
        profile_id = std::move(value);
    }

    [[nodiscard]] const ProfileIdValue& get_profile_id() const noexcept
    {
        return profile_id;
    }

    ProfileIdValue profile_id{};
};

class TokenResponse
{
public:
    void set_token(std::string value)
    {
        token = std::move(value);
    }

    [[nodiscard]] const std::string& get_token() const noexcept
    {
        return token;
    }

    void set_token_type(TokenPurposeValue value)
    {
        token_type = std::move(value);
    }

    [[nodiscard]] const TokenPurposeValue& get_token_type() const noexcept
    {
        return token_type;
    }

    std::string token{};
    TokenPurposeValue token_type{};
};

class TwoFactorAuthStatusResponseWithAttempts
{
public:
    void set_totp(TwoFactorAuthAttempts value)
    {
        totp = std::move(value);
    }

    [[nodiscard]] const TwoFactorAuthAttempts& get_totp() const noexcept
    {
        return totp;
    }

    void set_recovery_code(TwoFactorAuthAttempts value)
    {
        recovery_code = std::move(value);
    }

    [[nodiscard]] const TwoFactorAuthAttempts& get_recovery_code() const noexcept
    {
        return recovery_code;
    }

    TwoFactorAuthAttempts totp{};
    TwoFactorAuthAttempts recovery_code{};
};

class UserMerchantAccountResponse
{
public:
    void set_merchant_id(MerchantIdValue value)
    {
        merchant_id = std::move(value);
    }

    [[nodiscard]] const MerchantIdValue& get_merchant_id() const noexcept
    {
        return merchant_id;
    }

    void set_merchant_name(OptionalEncryptableNameValue value)
    {
        merchant_name = std::move(value);
    }

    [[nodiscard]] const OptionalEncryptableNameValue& get_merchant_name() const noexcept
    {
        return merchant_name;
    }

    void set_product_type(std::optional<MerchantProductTypeValue> value)
    {
        product_type = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantProductTypeValue>& get_product_type() const noexcept
    {
        return product_type;
    }

    void set_merchant_account_type(MerchantAccountTypeValue value)
    {
        merchant_account_type = std::move(value);
    }

    [[nodiscard]] const MerchantAccountTypeValue& get_merchant_account_type() const noexcept
    {
        return merchant_account_type;
    }

    void set_version(ApiVersionValue value)
    {
        version = std::move(value);
    }

    [[nodiscard]] const ApiVersionValue& get_version() const noexcept
    {
        return version;
    }

    MerchantIdValue merchant_id{};
    OptionalEncryptableNameValue merchant_name{};
    std::optional<MerchantProductTypeValue> product_type{};
    MerchantAccountTypeValue merchant_account_type{};
    ApiVersionValue version{};
};

class UserMerchantCreate
{
public:
    void set_company_name(std::string value)
    {
        company_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_company_name() const noexcept
    {
        return company_name;
    }

    void set_product_type(std::optional<MerchantProductTypeValue> value)
    {
        product_type = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantProductTypeValue>& get_product_type() const noexcept
    {
        return product_type;
    }

    void set_merchant_account_type(std::optional<MerchantAccountRequestTypeValue> value)
    {
        merchant_account_type = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantAccountRequestTypeValue>&
    get_merchant_account_type() const noexcept
    {
        return merchant_account_type;
    }

    std::string company_name{};
    std::optional<MerchantProductTypeValue> product_type{};
    std::optional<MerchantAccountRequestTypeValue> merchant_account_type{};
};

class UserMerchantDetailsResponse
{
public:
    void set_product_type(std::optional<MerchantProductTypeValue> value)
    {
        product_type = std::move(value);
    }

    [[nodiscard]] const std::optional<MerchantProductTypeValue>& get_product_type() const noexcept
    {
        return product_type;
    }

    void set_merchant_account_type(MerchantAccountTypeValue value)
    {
        merchant_account_type = std::move(value);
    }

    [[nodiscard]] const MerchantAccountTypeValue& get_merchant_account_type() const noexcept
    {
        return merchant_account_type;
    }

    std::optional<MerchantProductTypeValue> product_type{};
    MerchantAccountTypeValue merchant_account_type{};
};

class UserOrgMerchantCreateRequest
{
public:
    void set_organization_name(std::string value)
    {
        organization_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_organization_name() const noexcept
    {
        return organization_name;
    }

    void set_organization_details(std::optional<SecretSerdeValueValue> value)
    {
        organization_details = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>&
    get_organization_details() const noexcept
    {
        return organization_details;
    }

    void set_metadata(std::optional<SecretSerdeValueValue> value)
    {
        metadata = std::move(value);
    }

    [[nodiscard]] const std::optional<SecretSerdeValueValue>& get_metadata() const noexcept
    {
        return metadata;
    }

    void set_merchant_name(std::string value)
    {
        merchant_name = std::move(value);
    }

    [[nodiscard]] const std::string& get_merchant_name() const noexcept
    {
        return merchant_name;
    }

    std::string organization_name{};
    std::optional<SecretSerdeValueValue> organization_details{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::string merchant_name{};
};

enum class AuthConfig
{
    OpenIdConnect,
    MagicLink,
    Password,
};

class ListUsersInternalResponse
{
public:
    void set_users(std::vector<GetUserInternalDetailsResponse> value)
    {
        users = std::move(value);
    }

    [[nodiscard]] const std::vector<GetUserInternalDetailsResponse>& get_users() const noexcept
    {
        return users;
    }

    std::vector<GetUserInternalDetailsResponse> users{};
};

class TwoFactorStatus
{
public:
    void set_status(std::optional<TwoFactorAuthStatusResponseWithAttempts> value)
    {
        status = std::move(value);
    }

    [[nodiscard]] const std::optional<TwoFactorAuthStatusResponseWithAttempts>&
    get_status() const noexcept
    {
        return status;
    }

    void set_is_skippable(bool value)
    {
        is_skippable = std::move(value);
    }

    [[nodiscard]] const bool& get_is_skippable() const noexcept
    {
        return is_skippable;
    }

    std::optional<TwoFactorAuthStatusResponseWithAttempts> status{};
    bool is_skippable{};
};

class UserAuthenticationMethodResponse
{
public:
    void set_id(std::string value)
    {
        id = std::move(value);
    }

    [[nodiscard]] const std::string& get_id() const noexcept
    {
        return id;
    }

    void set_auth_id(std::string value)
    {
        auth_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_auth_id() const noexcept
    {
        return auth_id;
    }

    void set_auth_method(AuthMethodDetails value)
    {
        auth_method = std::move(value);
    }

    [[nodiscard]] const AuthMethodDetails& get_auth_method() const noexcept
    {
        return auth_method;
    }

    void set_allow_signup(bool value)
    {
        allow_signup = std::move(value);
    }

    [[nodiscard]] const bool& get_allow_signup() const noexcept
    {
        return allow_signup;
    }

    std::string auth_id{};
    AuthMethodDetails auth_method{};
    bool allow_signup{};
    std::string id{};
};

class CreateUserAuthenticationMethodRequest
{
public:
    void set_owner_id(std::string value)
    {
        owner_id = std::move(value);
    }

    [[nodiscard]] const std::string& get_owner_id() const noexcept
    {
        return owner_id;
    }

    void set_owner_type(OwnerValue value)
    {
        owner_type = std::move(value);
    }

    [[nodiscard]] const OwnerValue& get_owner_type() const noexcept
    {
        return owner_type;
    }

    void set_auth_method(AuthConfig value)
    {
        auth_method = std::move(value);
    }

    [[nodiscard]] const AuthConfig& get_auth_method() const noexcept
    {
        return auth_method;
    }

    void set_allow_signup(bool value)
    {
        allow_signup = std::move(value);
    }

    [[nodiscard]] const bool& get_allow_signup() const noexcept
    {
        return allow_signup;
    }

    void set_email_domain(std::optional<std::string> value)
    {
        email_domain = std::move(value);
    }

    [[nodiscard]] const std::optional<std::string>& get_email_domain() const noexcept
    {
        return email_domain;
    }

    std::string owner_id{};
    OwnerValue owner_type{};
    AuthConfig auth_method{};
    bool allow_signup{};
    std::optional<std::string> email_domain{};
};

// ─── unified model ───

class User : public core::behavior::Query<User>
{
public:
    std::string token{};
    std::string value{};
    std::optional<uuids::uuid> auth_id{};
    std::optional<std::string> theme_id{};
    bool is_email_sent{};
    std::string user_id{};
    std::string permission{};
    std::string new_password{};
    std::string old_password{};
    std::optional<std::string> email_domain{};
    std::vector<std::string> user_ids{};
    std::optional<SecretSerdeValueValue> name{};
    std::string base_url{};
    std::string client_id{};
    std::string client_secret{};
    std::optional<std::string> private_key{};
    std::string organization_name{};
    std::vector<std::string> recovery_codes{};
    std::optional<std::string> password{};
    std::optional<bool> skip_two_factor_auth{};
    std::string state{};
    std::string code{};
    std::optional<SecretSerdeValueValue> secret{};
    std::string totp_url{};
    bool is_completed{};
    std::uint8_t remaining_attempts{};
    SecretSerdeValueValue totp{};
    SecretSerdeValueValue recovery_code{};
    std::uint32_t from{};
    std::size_t total_transferred{};
    std::optional<bool> status_check{};
    std::vector<std::string> auth_type{};
    EmailValue email{};
    std::string role_id{};
    std::string owner_id{};
    OwnerValue owner_type{};
    bool allow_signup{};
    OrganizationIdValue org_id{};
    MerchantIdValue merchant_id{};
    ApiVersionValue merchant_account_version{};
    std::optional<uuids::uuid> profile_id{};
    std::optional<std::int64_t> verification_days_left{};
    bool is_two_factor_auth_setup{};
    std::optional<std::size_t> recovery_codes_left{};
    EntityTypeValue entity_type{};
    ApiVersionValue version{};
    OfferEngineCredentialSourceValue offer_engine_credential_source{};
    bool is_active{};
    NameIdUnit org{};
    std::optional<NameIdUnit> merchant{};
    std::optional<NameIdUnit> profile{};
    std::optional<UserStatusValue> status{};
    std::string role_name{};
    std::optional<std::string> error{};
    EntityTypeValue access_level{};
    std::optional<std::string> org_name{};
    OrganizationTypeValue org_type{};
    std::string profile_name{};
    std::optional<MerchantAccountTypeValue> merchant_account_type{};
    std::string company_name{};
    std::optional<OrganizationTypeValue> organization_type{};
    TokenPurposeValue token_type{};
    SecretSerdeValueValue merchant_name{};
    std::optional<MerchantProductTypeValue> product_type{};
    std::optional<SecretSerdeValueValue> organization_details{};
    std::optional<SecretSerdeValueValue> metadata{};
    std::vector<GetUserInternalDetailsResponse> users{};
    bool is_skippable{};
    AuthMethodDetails auth_method{};
    std::optional<std::size_t> record{};
    std::optional<std::vector<std::string>> connector{};
    std::optional<std::int64_t> min_amount{};
    std::optional<std::int64_t> max_amount{};
    std::optional<std::vector<std::string>> currency{};
    std::optional<std::string> business_country{};
    std::optional<std::string> business_label{};
    UserAuthTypeValue type{};

    /** @brief Reflection source; every entry names a plain public data member. */
    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<User>::audit_metadata(),
            core::behavior::Query<User>::query_metadata(),
            std::tuple{
                serde::FieldMeta<"token", &User::token, serde::FieldOptions{}>{},
                serde::FieldMeta<"value", &User::value, serde::FieldOptions{}>{},
                serde::FieldMeta<"auth_id", &User::auth_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"theme_id", &User::theme_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"is_email_sent", &User::is_email_sent, serde::FieldOptions{}>{},
                serde::FieldMeta<"user_id", &User::user_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"permission", &User::permission, serde::FieldOptions{}>{},
                serde::FieldMeta<"new_password", &User::new_password, serde::FieldOptions{}>{},
                serde::FieldMeta<"old_password", &User::old_password, serde::FieldOptions{}>{},
                serde::FieldMeta<"email_domain", &User::email_domain, serde::FieldOptions{}>{},
                serde::FieldMeta<"user_ids", &User::user_ids, serde::FieldOptions{}>{},
                serde::FieldMeta<"name", &User::name, serde::FieldOptions{}>{},
                serde::FieldMeta<"base_url", &User::base_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"client_id", &User::client_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"client_secret", &User::client_secret, serde::FieldOptions{}>{},
                serde::FieldMeta<"private_key", &User::private_key, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "organization_name",
                    &User::organization_name,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"recovery_codes", &User::recovery_codes, serde::FieldOptions{}>{},
                serde::FieldMeta<"password", &User::password, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "skip_two_factor_auth",
                    &User::skip_two_factor_auth,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"state", &User::state, serde::FieldOptions{}>{},
                serde::FieldMeta<"code", &User::code, serde::FieldOptions{}>{},
                serde::FieldMeta<"secret", &User::secret, serde::FieldOptions{}>{},
                serde::FieldMeta<"totp_url", &User::totp_url, serde::FieldOptions{}>{},
                serde::FieldMeta<"is_completed", &User::is_completed, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "remaining_attempts",
                    &User::remaining_attempts,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"totp", &User::totp, serde::FieldOptions{}>{},
                serde::FieldMeta<"recovery_code", &User::recovery_code, serde::FieldOptions{}>{},
                serde::FieldMeta<"from", &User::from, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "total_transferred",
                    &User::total_transferred,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"status_check", &User::status_check, serde::FieldOptions{}>{},
                serde::FieldMeta<"auth_type", &User::auth_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"email", &User::email, serde::FieldOptions{}>{},
                serde::FieldMeta<"role_id", &User::role_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"owner_id", &User::owner_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"owner_type", &User::owner_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"allow_signup", &User::allow_signup, serde::FieldOptions{}>{},
                serde::FieldMeta<"org_id", &User::org_id, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_id", &User::merchant_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_account_version",
                    &User::merchant_account_version,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_id", &User::profile_id, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "verification_days_left",
                    &User::verification_days_left,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "is_two_factor_auth_setup",
                    &User::is_two_factor_auth_setup,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "recovery_codes_left",
                    &User::recovery_codes_left,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"entity_type", &User::entity_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"version", &User::version, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "offer_engine_credential_source",
                    &User::offer_engine_credential_source,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"is_active", &User::is_active, serde::FieldOptions{}>{},
                serde::FieldMeta<"org", &User::org, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant", &User::merchant, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile", &User::profile, serde::FieldOptions{}>{},
                serde::FieldMeta<"status", &User::status, serde::FieldOptions{}>{},
                serde::FieldMeta<"role_name", &User::role_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"error", &User::error, serde::FieldOptions{}>{},
                serde::FieldMeta<"access_level", &User::access_level, serde::FieldOptions{}>{},
                serde::FieldMeta<"org_name", &User::org_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"org_type", &User::org_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"profile_name", &User::profile_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "merchant_account_type",
                    &User::merchant_account_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"company_name", &User::company_name, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "organization_type",
                    &User::organization_type,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"token_type", &User::token_type, serde::FieldOptions{}>{},
                serde::FieldMeta<"merchant_name", &User::merchant_name, serde::FieldOptions{}>{},
                serde::FieldMeta<"product_type", &User::product_type, serde::FieldOptions{}>{},
                serde::FieldMeta<
                    "organization_details",
                    &User::organization_details,
                    serde::FieldOptions{}>{},
                serde::FieldMeta<"metadata", &User::metadata, serde::FieldOptions{}>{},
                serde::FieldMeta<"users", &User::users, serde::FieldOptions{}>{},
                serde::FieldMeta<"is_skippable", &User::is_skippable, serde::FieldOptions{}>{},
                serde::FieldMeta<"auth_method", &User::auth_method, serde::FieldOptions{}>{},
                serde::FieldMeta<"record", &User::record, serde::FieldOptions{}>{},
                serde::FieldMeta<"connector", &User::connector, serde::FieldOptions{}>{},
                serde::FieldMeta<"min_amount", &User::min_amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"max_amount", &User::max_amount, serde::FieldOptions{}>{},
                serde::FieldMeta<"currency", &User::currency, serde::FieldOptions{}>{},
                serde::
                    FieldMeta<"business_country", &User::business_country, serde::FieldOptions{}>{},
                serde::FieldMeta<"business_label", &User::business_label, serde::FieldOptions{}>{},
                serde::FieldMeta<"type", &User::type, serde::FieldOptions{}>{}
            }
        );
    }

    static constexpr auto wire_view = serde::WireView::get;

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "sign_up_with_merchant_id_request";
    }
};

} // namespace app::model::user

namespace serde {
// These two single-field wrappers ride the upstream API as bare JSON strings
// ("email": "user@example.com", "token_type": "SIGNIN"), not as {"value": ...}
// objects. Explicit specializations keep the generic nested-object converter
// from being chosen for them.
#define CONGELADO_SCALAR_WRAPPER_CONVERTER(TYPE)                                                   \
    template<>                                                                                     \
    struct FieldConverter<TYPE>                                                                    \
    {                                                                                              \
        using rfl_type = std::string;                                                              \
        static simdjson::error_code                                                                \
        from_simdjson(simdjson::ondemand::value& json_value, TYPE& out)                            \
        {                                                                                          \
            std::string_view text;                                                                 \
            if (auto ec = json_value.get_string().get(text); ec)                                   \
                return ec;                                                                         \
            out.set_value(std::string{text});                                                      \
            return simdjson::error_code{};                                                         \
        }                                                                                          \
        static std::expected<TYPE, std::string>                                                    \
        from_toml(const toml::table& table, std::string_view field_name)                           \
        {                                                                                          \
            auto value = table[field_name].value<std::string>();                                   \
            if (!value)                                                                            \
                return std::unexpected{std::format("missing or invalid field '{}'", field_name)};  \
            TYPE result;                                                                           \
            result.set_value(std::move(*value));                                                   \
            return result;                                                                         \
        }                                                                                          \
        static rfl_type to_rfl(const TYPE& value)                                                  \
        {                                                                                          \
            return value.get_value();                                                              \
        }                                                                                          \
        static TYPE from_rfl(const rfl_type& value)                                                \
        {                                                                                          \
            TYPE result;                                                                           \
            result.set_value(value);                                                               \
            return result;                                                                         \
        }                                                                                          \
    }

CONGELADO_SCALAR_WRAPPER_CONVERTER(app::model::user::EmailValue);
CONGELADO_SCALAR_WRAPPER_CONVERTER(app::model::user::MerchantIdValue);
CONGELADO_SCALAR_WRAPPER_CONVERTER(app::model::user::OrganizationIdValue);
CONGELADO_SCALAR_WRAPPER_CONVERTER(app::model::user::TokenPurposeValue);
#undef CONGELADO_SCALAR_WRAPPER_CONVERTER
} // namespace serde
