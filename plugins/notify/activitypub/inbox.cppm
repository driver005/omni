export module plugin_notify_activitypub:inbox;

import std;
import :activity;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::notify::activitypub {

/** @brief Per-actor inbox: ordered list of received activities. */
class Inbox
{
public:
    Inbox() = default;

    explicit Inbox(std::string owner) :
        m_owner{std::move(owner)}
    {
    }

    [[nodiscard]] const std::string& owner() const noexcept
    {
        return m_owner;
    }

    void receive(Activity activity)
    {
        m_activities.push_back(std::move(activity));
    }

    [[nodiscard]] const std::vector<Activity>& activities() const noexcept
    {
        return m_activities;
    }

    [[nodiscard]] std::size_t size() const noexcept
    {
        return m_activities.size();
    }

private:
    std::string m_owner{};
    std::vector<Activity> m_activities{};
};

} // namespace plugin::notify::activitypub

#ifdef CONGELADO_TEST
namespace plugin::notify::activitypub::tests {
using namespace boost::ut;

suite<"plugin_notify_activitypub_inbox"> plugin_notify_activitypub_inbox_suite = []
{
    "receives activities in order"_test = []
    {
        Inbox inbox{"https://x/u/ada"};
        inbox.receive(Activity{"1", ActivityType::Create, "https://x/u/bob", "o1"});
        inbox.receive(Activity{"2", ActivityType::Like, "https://x/u/bob", "o1"});
        expect(inbox.size() == 2);
        expect(inbox.activities()[0].id() == "1");
    };
};

} // namespace plugin::notify::activitypub::tests
#endif
