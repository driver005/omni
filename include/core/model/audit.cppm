module;
#define UUID_SYSTEM_GENERATOR
#include <uuid.h>

export module core_model:audit;

import std;
import core_serde;
import :serializer;

export namespace core::model {

/** @brief Identity, timestamps and soft-delete shared by every model. */
template<class D>
class Audit : public core::model::Serializer<D>
{
    public:
    uuids::uuid id{};
    std::string created_at{};
    std::string updated_at{};
    std::string deleted_at{};
    bool deleted{};

    [[nodiscard]] static constexpr auto audit_metadata()
    {
        return std::tuple{
            serde::FieldMeta<"id", &Audit::id, serde::FieldOptions::init().pk().cache_key()>{},
            serde::FieldMeta<
                "created_at",
                &Audit::created_at,
                serde::FieldOptions::init().created_at()>{},
            serde::FieldMeta<
                "updated_at",
                &Audit::updated_at,
                serde::FieldOptions::init().updated_at()>{},
            serde::FieldMeta<"deleted_at", &Audit::deleted_at, serde::FieldOptions{}>{},
            serde::
                FieldMeta<"deleted", &Audit::deleted, serde::FieldOptions::init().soft_delete()>{}
        };
    }
};

} // namespace core::model
