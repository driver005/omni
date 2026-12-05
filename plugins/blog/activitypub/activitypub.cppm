export module blog_activitypub:activitypub;

import std;
import interfaces;
import plugin_notify_activitypub;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

export namespace blog::activitypub {

/** @brief Ghost ActivityPub bridge over the core ActivityPub facade. */
class ActivityPubService
{
public:
    explicit ActivityPubService(
        std::shared_ptr<interfaces::notify::IActivityPubNotifier> notifier = {}
    ) :
        m_notifier{
            notifier ? std::move(notifier)
                     : std::make_shared<plugin::notify::activitypub::ActivityPubNotifier>()
        }
    {
    }

    void publish_note(std::string id, std::string actor, std::string content)
    {
        interfaces::notify::Message message;
        message.channel = interfaces::notify::Channel::activitypub;
        message.audience = interfaces::notify::Audience::public_;
        message.recipients.push_back(
            interfaces::notify::Recipient{
                .address = std::move(actor),
            }
        );
        message.metadata["id"] = std::move(id);
        message.payload_json = std::move(content);
        (void)m_notifier->send(message);
    }

    [[nodiscard]] std::size_t published() const noexcept
    {
        return m_notifier->sent_count();
    }

    [[nodiscard]] bool verify(std::string_view message, std::span<const unsigned char> signature) const
    {
        const auto activitypub =
            std::dynamic_pointer_cast<interfaces::notify::IActivityPubNotifier>(m_notifier);
        return activitypub != nullptr && activitypub->verify(message, signature);
    }

private:
    std::shared_ptr<interfaces::notify::IActivityPubNotifier> m_notifier;
};

} // namespace blog::activitypub
#ifdef CONGELADO_TEST
namespace blog::activitypub::tests {
using namespace boost::ut;
suite<"blog_activitypub_activitypub"> blog_activitypub_activitypub_suite = []
{
    "publishes a note"_test = []
    {
        ActivityPubService service;
        service.publish_note("1", "https://x/u/ada", "hello");
        expect(service.published() == 1);
    };
};
} // namespace blog::activitypub::tests
#endif
