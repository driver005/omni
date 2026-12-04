export module core_behavior:resource;

import std;
import interfaces;
import core_database;
import core_router;
import core_model;
import :rest_types;
import :model;
import :serializer;
import :list_handler;
import :create_handler;
import :read_handler;
import :replace_handler;
import :patch_handler;
import :delete_handler;
import :bulk_patch_handler;
import :bulk_delete_handler;

export namespace core::behavior {

/**
 * @brief PostgREST-style CRUD resource for a reflected model.
 *
 * The model opts in by inheriting `Resource<T>` and declaring `field_metadata()`
 * plus `table_name()`. `install()` registers `/table` and `/table/:id` handlers.
 */
template<class T, class Rules = core::model::RuleSet<T>>
class Resource : public Serializer<T>
{
public:
    Resource() = default;

    explicit Resource(Rules rules) :
        m_rules{std::move(rules)}
    {
    }

    void install(
        core::router::RouterContext<>& router,
        core::db::Database& db,
        RestOptions options = {}
    )
    {
        static_assert(
            core::db::reflect::ReflectedEntity<T>,
            "Resource<T> requires a reflected entity with field_metadata() and table_name()"
        );
        const std::string base = options.path.empty()
                                     ? std::string{
                                           core::db::reflect::EntityMeta<T>::table
                                       }
                                     : std::string{options.path};

        ListHandler<T, Rules> list{db, m_rules, options};
        CreateHandler<T, Rules> create{db, base, m_rules, options};
        BulkPatchHandler<T, Rules> bulk_patch{db, options.allow_bulk, m_rules, options};
        BulkDeleteHandler<T, Rules> bulk_delete{db, options.allow_bulk, m_rules, options};
        ReadHandler<T, Rules> read{db, m_rules, options};
        ReplaceHandler<T, Rules> replace{db, m_rules, options};
        PatchHandler<T, Rules> patch{db, m_rules, options};
        DeleteHandler<T, Rules> remove{db, m_rules, options};

        core::router::Router<>{router, base}
            .get(
                [list](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    list.handle(request, response, std::move(send));
                }
            )
            .post(
                [create](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    create.handle(request, response, std::move(send));
                }
            )
            .patch(
                [bulk_patch](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    bulk_patch.handle(request, response, std::move(send));
                }
            )
            .delt(
                [bulk_delete](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    bulk_delete.handle(request, response, std::move(send));
                }
            )
            .add_router(
                core::router::Router<>{router, ":id"}
                    .get(
                        [read](
                            interfaces::io::IRequest& request,
                            interfaces::io::IResponse& response,
                            std::function<void()> send
                        )
                        {
                            read.handle(request, response, std::move(send));
                        }
                    )
                    .put(
                        [replace](
                            interfaces::io::IRequest& request,
                            interfaces::io::IResponse& response,
                            std::function<void()> send
                        )
                        {
                            replace.handle(request, response, std::move(send));
                        }
                    )
                    .patch(
                        [patch](
                            interfaces::io::IRequest& request,
                            interfaces::io::IResponse& response,
                            std::function<void()> send
                        )
                        {
                            patch.handle(request, response, std::move(send));
                        }
                    )
                    .delt(
                        [remove](
                            interfaces::io::IRequest& request,
                            interfaces::io::IResponse& response,
                            std::function<void()> send
                        )
                        {
                            remove.handle(request, response, std::move(send));
                        }
                    )
            );
    }

    /** @brief Decodes a JSON object into T using the model's reflected fields. */
    [[nodiscard]] std::expected<T, std::string> from_json(std::string_view body) const
    {
        return RestSerializer<T>{}.from_json(body);
    }

private:
    Rules m_rules;
};

} // namespace core::behavior
