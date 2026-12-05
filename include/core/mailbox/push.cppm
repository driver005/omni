export module core_mailbox:push;

import std;

export namespace core::mailbox {

/** @brief In-process registry of live client response streams. */
class PushRegistry
{
public:
    using PushFn = std::function<void(std::string_view)>;

    void register_client(std::string client_id, PushFn push)
    {
        std::scoped_lock lock{m_mutex};
        m_clients.insert_or_assign(std::move(client_id), std::move(push));
    }

    void unregister_client(std::string_view client_id)
    {
        std::scoped_lock lock{m_mutex};
        m_clients.erase(std::string{client_id});
    }

    bool push(std::string_view client_id, std::string_view envelope) const
    {
        PushFn callback;
        {
            std::scoped_lock lock{m_mutex};
            const auto found = m_clients.find(std::string{client_id});
            if (found == m_clients.end()) {
                return false;
            }
            callback = found->second;
        }
        callback(envelope);
        return true;
    }

private:
    mutable std::mutex m_mutex;
    std::map<std::string, PushFn, std::less<>> m_clients{};
};

} // namespace core::mailbox
