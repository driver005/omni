module;

#define CONGELADO_GUEST
#include <congelado/plugin.h>

export module plugin_mailbox_server;

import congelado_plugin;
import std;

export namespace plugin::mailbox {

/** @brief Loadable mailbox server plugin. Host wiring lands in on_load/on_ready. */
class MailboxServerPlugin final : public congelado::Plugin
{
public:
    [[nodiscard]] std::string_view get_name() const noexcept override
    {
        return "mailbox_server";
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

CONGELADO_PLUGIN(plugin::mailbox::MailboxServerPlugin)
