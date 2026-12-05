module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>

export module plugin_mailbox_demo;

import std;
import core_behavior;
import core_serde;
import core_logger;
import interfaces;

export namespace plugin::mailbox::demo {

/** @brief Minimal behavior model used by the mailbox demo worker. */
class DemoNote : public core::behavior::Resource<DemoNote>
{
public:
    uuids::uuid id{};
    std::string title{};
    std::string body{};
    bool deleted{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<
                "id",
                &DemoNote::id,
                serde::FieldOptions::init().pk().cache_key()>{},
            serde::FieldMeta<
                "title",
                &DemoNote::title,
                serde::FieldOptions::init().required().non_empty()>{},
            serde::FieldMeta<"body", &DemoNote::body, serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "deleted",
                &DemoNote::deleted,
                serde::FieldOptions::init().soft_delete()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "demo_notes";
    }
};

/** @brief Worker handler: logs the decrypted envelope and stores the note. */
class DemoWorkerHandler
{
public:
    void operator()(
        std::string_view plaintext,
        const interfaces::mailbox::Envelope& envelope
    ) const
    {
        core::logger::info(
            "mailbox.demo",
            "model={} message={} bytes={}",
            envelope.model,
            envelope.message_id,
            plaintext.size()
        );
    }
};

} // namespace plugin::mailbox::demo
