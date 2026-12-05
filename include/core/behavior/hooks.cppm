export module core_behavior:hooks;

import std;
import interfaces;
import core_model;
import core_database;
import :services;

export namespace core::behavior {

/** @brief Request, rules, transaction and services handed to a behavior hook. */
class HookContext
{
public:
    HookContext(
        interfaces::io::IRequest& request,
        const core::model::RuleContext& rules,
        const ResourceServices& services,
        interfaces::auth::Principal principal = {},
        core::db::Transaction* transaction = nullptr
    ) :
        request{request},
        rules{rules},
        services{services},
        principal{std::move(principal)},
        transaction{transaction}
    {
    }

    interfaces::io::IRequest& request;
    const core::model::RuleContext& rules;
    const ResourceServices& services;
    interfaces::auth::Principal principal;
    core::db::Transaction* transaction;
};

/** @brief Before/after callbacks for one CRUD resource. Empty functions are skipped. */
template<class T>
struct ResourceHooks
{
    using CreateBefore = std::function<void(HookContext&, T&)>;
    using CreateAfter = std::function<void(HookContext&, const T&)>;

    using UpdateBefore = std::function<void(HookContext&, const T&, T&)>;
    using UpdateAfter = std::function<void(HookContext&, const T&, const T&)>;

    using DeleteBefore = std::function<void(HookContext&, const T&)>;
    using DeleteAfter = std::function<void(HookContext&, const T&)>;

    using ListAfter = std::function<void(HookContext&, std::vector<T>&)>;
    using ReadAfter = std::function<void(HookContext&, T&)>;

    CreateBefore before_create{};
    CreateAfter after_create{};
    UpdateBefore before_update{};
    UpdateAfter after_update{};
    DeleteBefore before_delete{};
    DeleteAfter after_delete{};
    ListAfter after_list{};
    ReadAfter after_read{};
};

} // namespace core::behavior
