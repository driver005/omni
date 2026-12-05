export module plugin_notify_registry;

import std;
import core_bridge;
import interfaces;

export namespace plugin::notify {

/** @brief Registers IUserNotifier implementations with the core service registry. */
class NotifierRegistrar
{
public:
    explicit NotifierRegistrar(core::bridge::Bridge& bridge) :
        m_bridge{bridge}
    {
    }

    void add(std::string_view name, std::shared_ptr<interfaces::notify::IUserNotifier> notifier)
    {
        const auto key = core::bridge::ServiceKey{}.make<
            std::shared_ptr<interfaces::notify::IUserNotifier>
        >(name);
        (void)m_bridge.register_service(key, std::move(notifier));
    }

private:
    core::bridge::Bridge& m_bridge;
};

} // namespace plugin::notify
