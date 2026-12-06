export module core_model:rule_types;

import std;

export namespace core::model {

/** @brief Firebase-style request auth: uid and custom claims from the ID token. */
class RuleAuth
{
    public:
    std::string uid{};
    std::map<std::string, std::string> claims{};
    bool authenticated{false};
};

/** @brief Per-request context handed to security rules. */
class RuleContext
{
    public:
    RuleAuth auth{};
    bool bypass{false};
};

} // namespace core::model
