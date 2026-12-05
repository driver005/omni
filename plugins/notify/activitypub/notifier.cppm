export module plugin_notify_activitypub:notifier;

import std;
import interfaces;
import :activity;
import :activity_type;
import :activitypub;

export namespace plugin::notify::activitypub {

/** @brief ActivityPub implementation of the shared IUserNotifier interface. */
class ActivityPubNotifier : public interfaces::notify::IActivityPubNotifier
{
public:
    [[nodiscard]] std::string_view channel() const noexcept override
    {
        return "activitypub";
    }

    interfaces::notify::Receipt send(const interfaces::notify::Message& message) override
    {
        if (message.recipients.empty()) {
            return {.accepted = false, .error = "no recipients"};
        }
        const std::string id = message.metadata.contains("id")
                                   ? message.metadata.at("id")
                                   : std::format("urn:uuid:{}", m_next++);
        Activity activity{
            id,
            ActivityType::Create,
            message.recipients.front().address,
            message.payload_json,
        };
        for (const auto& recipient: message.recipients) {
            activity.add_to(recipient.address);
        }
        m_activitypub.publish(std::move(activity));
        return {.accepted = true, .id = id};
    }

    [[nodiscard]] std::size_t sent_count() const noexcept override
    {
        return m_activitypub.outbox_size();
    }

    [[nodiscard]] bool
    verify(std::string_view message, std::span<const unsigned char> signature) const override
    {
        return m_activitypub.verify(message, signature);
    }

private:
    ActivityPub m_activitypub{};
    std::uint64_t m_next{1};
};

} // namespace plugin::notify::activitypub
