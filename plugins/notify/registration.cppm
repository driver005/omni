export module plugin_notify_registry;

import std;
import interfaces;

export namespace plugin::notify {

/** @brief Typed registry for IUserNotifier implementations. */
class NotifierRegistrar
{
public:
    void add(std::string_view name, std::shared_ptr<interfaces::notify::IUserNotifier> notifier)
    {
        m_notifiers.insert_or_assign(std::string{name}, std::move(notifier));
    }

    [[nodiscard]] std::shared_ptr<interfaces::notify::IUserNotifier>
    find(std::string_view name) const
    {
        const auto it = m_notifiers.find(std::string{name});
        return it == m_notifiers.end() ? nullptr : it->second;
    }

    [[nodiscard]] std::size_t size() const noexcept
    {
        return m_notifiers.size();
    }

private:
    std::map<std::string, std::shared_ptr<interfaces::notify::IUserNotifier>> m_notifiers{};
};

} // namespace plugin::notify
