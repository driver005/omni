module;

#define CONGELADO_GUEST
#include <congelado/plugin.h>

export module plugin_mailbox_worker;

import congelado_plugin;
import std;

export namespace plugin::mailbox {

/** @brief Loadable mailbox worker plugin. Pull loop wiring lands in on_ready. */
class MailboxWorkerPlugin final : public congelado::Plugin
{
public:
    [[nodiscard]] std::string_view get_name() const noexcept override
    {
        return "mailbox_worker";
    }

    [[nodiscard]] std::string_view get_version() const noexcept override
    {
        return "0.1.0";
    }

    [[nodiscard]] std::string_view get_unique_type() const noexcept override
    {
        return "mailbox";
    }
};

} // namespace plugin::mailbox

CONGELADO_PLUGIN(plugin::mailbox::MailboxWorkerPlugin)
