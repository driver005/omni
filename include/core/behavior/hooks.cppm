export module core_behavior:hooks;

import std;
import interfaces;
import core_model;

export namespace core::behavior {

/** @brief Before/after callbacks for one CRUD resource. Empty functions are skipped. */
template<class T>
struct ResourceHooks
{
    using CreateBefore = std::function<
        void(interfaces::io::IRequest&, const core::model::RuleContext&, T&)>;
    using CreateAfter = std::function<
        void(interfaces::io::IRequest&, const core::model::RuleContext&, const T&)>;

    using UpdateBefore = std::function<
        void(interfaces::io::IRequest&, const core::model::RuleContext&, const T&, T&)>;
    using UpdateAfter = std::function<
        void(interfaces::io::IRequest&, const core::model::RuleContext&, const T&, const T&)>;

    using DeleteBefore = std::function<
        void(interfaces::io::IRequest&, const core::model::RuleContext&, const T&)>;
    using DeleteAfter = std::function<
        void(interfaces::io::IRequest&, const core::model::RuleContext&, const T&)>;

    using ListAfter = std::function<
        void(interfaces::io::IRequest&, const core::model::RuleContext&, std::vector<T>&)>;
    using ReadAfter = std::function<
        void(interfaces::io::IRequest&, const core::model::RuleContext&, T&)>;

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
