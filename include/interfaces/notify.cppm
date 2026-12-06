export module interfaces:notify;

import std;

export namespace interfaces::notify {

enum class Audience
{
    direct,
    group,
    public_,
};

enum class Channel
{
    email,
    activitypub,
    webhook,
    sms,
};

class Recipient
{
    public:
    std::string id{};
    std::string address{};
    std::string name{};
};

class Attachment
{
    public:
    std::string filename{};
    std::string content_type{};
    std::vector<std::byte> bytes{};
};

class Message
{
    public:
    Channel channel{Channel::email};
    Audience audience{Audience::direct};
    std::vector<Recipient> recipients{};
    std::string subject{};
    std::string text{};
    std::string html{};
    std::vector<Attachment> attachments{};
    std::map<std::string, std::string> metadata{};
    std::string payload_json{};
};

class Receipt
{
    public:
    bool accepted{false};
    std::string id{};
    std::string error{};
};

class IUserNotifier
{
public:
    virtual ~IUserNotifier() = default;

    [[nodiscard]] virtual std::string_view channel() const noexcept = 0;
    virtual Receipt send(const Message& message) = 0;
    [[nodiscard]] virtual std::size_t sent_count() const noexcept = 0;
};

class IEmailNotifier : public IUserNotifier
{
public:
    [[nodiscard]] virtual std::string
    render(std::string_view source, const std::map<std::string, std::string>& values) const = 0;
};

class IActivityPubNotifier : public IUserNotifier
{
public:
    [[nodiscard]] virtual bool
    verify(std::string_view message, std::span<const unsigned char> signature) const = 0;
};

} // namespace interfaces::notify
