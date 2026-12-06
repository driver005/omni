export module core_model:policy_types;

import std;

export namespace core::model {

class AuthSpec
{
    public:
    std::string_view permission{};
    bool allow_connected{false};
    bool allow_platform{false};
    bool allow_connected_scope_operation{false};
    bool allow_platform_self_operation{false};
};

class Scope
{
    public:
    std::string merchant_id{};
    std::string profile_id{};
    std::string org_id{};
    std::string connected_merchant_id{};
};

class CallContext
{
    public:
    std::string operation{};
    std::string merchant_id{};
    std::string profile_id{};
    std::string org_id{};
    std::string connected_merchant_id{};
    std::string client_secret{};
    std::vector<std::string> path_segments{};
    std::unordered_map<std::string, std::string> query{};
    std::unordered_map<std::string, std::string> headers{};
    std::unordered_map<std::string, std::string> claims{};
};

} // namespace core::model
