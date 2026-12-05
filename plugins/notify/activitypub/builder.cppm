export module plugin_notify_activitypub:builder;

import std;
import :activitypub;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace plugin::notify::activitypub {

/** @brief Fluent entry point — sole public way to construct an ActivityPub handle. */
class ActivityPubBuilder
{
public:
    ActivityPubBuilder& option(std::string key, std::string value)
    {
        m_options.insert_or_assign(std::move(key), std::move(value));
        return *this;
    }

    [[nodiscard]] ActivityPub build() const
    {
        return ActivityPub{};
    }

private:
    std::map<std::string, std::string> m_options{};
};

} // namespace plugin::notify::activitypub

#ifdef CONGELADO_TEST
namespace plugin::notify::activitypub::tests {
using namespace boost::ut;

suite<"plugin_notify_activitypub_activitypub_builder"> plugin_notify_activitypub_activitypub_builder_suite = []
{
    "builds an ActivityPub handle"_test = []
    {
        const ActivityPub ap = ActivityPubBuilder{}.option("domain", "x.example").build();
        expect(ap.inbox_size() == 0);
    };
};

} // namespace plugin::notify::activitypub::tests
#endif
