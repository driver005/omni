export module core_mailbox:server;

import std;
import core_router;
import interfaces;
import :api;
import :http;

export namespace core::mailbox {

/** @brief Owns the mailbox router context and dispatches requests into it. */
class MailboxServer
{
public:
    explicit MailboxServer(MailboxApi& api) :
        m_context{std::make_unique<core::router::RouterContext<>>()},
        m_api{&api}
    {
        MailboxRouter::install(*m_context, *m_api);
        m_routes = std::make_unique<core::router::RouteHandler<>>(m_context->build());
    }

    void dispatch(
        interfaces::io::types::Method method,
        std::string_view path,
        interfaces::io::IRequest& request,
        interfaces::io::IResponse& response,
        std::function<void()> send
    )
    {
        m_routes->match(method, path, request, response, send);
    }

private:
    std::unique_ptr<core::router::RouterContext<>> m_context;
    std::unique_ptr<core::router::RouteHandler<>> m_routes;
    MailboxApi* m_api{nullptr};
};

} // namespace core::mailbox
