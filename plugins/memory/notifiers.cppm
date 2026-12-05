export module memory_notifiers;

import std;
import core_bridge;
import interfaces;
import plugin_notify_registry;
import plugin_notify_email;
import plugin_notify_activitypub;
import memory_backends;

export namespace plugin::notify {

/** @brief Registers the in-memory notification channels on a Bridge. */
class MemoryNotifierBootstrap
{
public:
    void register_all(core::bridge::Bridge& bridge)
    {
        NotifierRegistrar registrar{bridge};
        registrar.add(
            "notify.email",
            std::make_shared<email::EmailNotifier>(
                std::make_unique<email::LocalEmailProvider>()
            )
        );
        registrar.add(
            "notify.activitypub",
            std::make_shared<activitypub::ActivityPubNotifier>()
        );
    }
};

} // namespace plugin::notify
