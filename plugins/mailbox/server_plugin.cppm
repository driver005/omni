module;

#include <congelado/c_plugin.h>

export module plugin_mailbox_server;

import plugin_cpp;
import std;

namespace plugin::mailbox {

class MailboxServerPlugin final : public plugin::CppPlugin
{
public:
    static std::string_view plugin_name()
    {
        return "mailbox_server";
    }

    static std::string_view plugin_version()
    {
        return "0.1.0";
    }

    static std::uint32_t plugin_capabilities()
    {
        return 1;
    }

    std::string_view name() const override
    {
        return plugin_name();
    }

    std::string_view version() const override
    {
        return plugin_version();
    }
};

} // namespace plugin::mailbox

CONGELADO_CPP_PLUGIN(plugin::mailbox::MailboxServerPlugin)
