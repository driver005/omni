export module core_behavior:resource;

import std;
import interfaces;
import core_database;
import core_router;
import core_model;
import :rest_types;
import :model;
import :serializer;
import :hooks;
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
template<
    class T,
    class Rules = core::model::RuleSet<T>,
    class Hooks = ResourceHooks<T>>
class Resource : public Serializer<T>
{
public:
    Resource() = default;

    explicit Resource(Rules rules, Hooks hooks = {}) :
        m_rules{std::move(rules)},
        m_hooks{std::move(hooks)}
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
        if (options.create_table && db.is_open()) {
            db.register_table(core::db::reflect::EntityMeta<T>::table);
        }
        const std::string base = options.path.empty()
                                     ? std::string{
                                           core::db::reflect::EntityMeta<T>::table
                                       }
                                     : std::string{options.path};

        ListHandler<T, Rules, Hooks> list{db, m_rules, m_hooks, options};
        CreateHandler<T, Rules, Hooks> create{db, base, m_rules, m_hooks, options};
        BulkPatchHandler<T, Rules, Hooks> bulk_patch{
            db,
            options.allow_bulk,
            m_rules,
            m_hooks,
            options
        };
        BulkDeleteHandler<T, Rules, Hooks> bulk_delete{
            db,
            options.allow_bulk,
            m_rules,
            m_hooks,
            options
        };
        ReadHandler<T, Rules, Hooks> read{db, m_rules, m_hooks, options};
        ReplaceHandler<T, Rules, Hooks> replace{db, m_rules, m_hooks, options};
        PatchHandler<T, Rules, Hooks> patch{db, m_rules, m_hooks, options};
        DeleteHandler<T, Rules, Hooks> remove{db, m_rules, m_hooks, options};

        core::router::Router<> base_router{router, base};
        if (options.enable_list) {
            base_router = std::move(base_router)
                              .get(
                                  [list](
                                      interfaces::io::IRequest& request,
                                      interfaces::io::IResponse& response,
                                      std::function<void()> send
                                  )
                                  {
                                      list.handle(request, response, std::move(send));
                                  }
                              );
        }
        if (options.enable_create) {
            base_router = std::move(base_router)
                              .post(
                                  [create](
                                      interfaces::io::IRequest& request,
                                      interfaces::io::IResponse& response,
                                      std::function<void()> send
                                  )
                                  {
                                      create.handle(request, response, std::move(send));
                                  }
                              );
        }
        if (options.enable_bulk_patch) {
            base_router = std::move(base_router)
                              .patch(
                                  [bulk_patch](
                                      interfaces::io::IRequest& request,
                                      interfaces::io::IResponse& response,
                                      std::function<void()> send
                                  )
                                  {
                                      bulk_patch.handle(request, response, std::move(send));
                                  }
                              );
        }
        if (options.enable_bulk_delete) {
            base_router = std::move(base_router)
                              .delt(
                                  [bulk_delete](
                                      interfaces::io::IRequest& request,
                                      interfaces::io::IResponse& response,
                                      std::function<void()> send
                                  )
                                  {
                                      bulk_delete.handle(request, response, std::move(send));
                                  }
                              );
        }

        if (options.enable_read || options.enable_replace || options.enable_patch ||
            options.enable_delete) {
            core::router::Router<> item_router{router, ":id"};
            if (options.enable_read) {
                item_router = std::move(item_router)
                                  .get(
                                      [read](
                                          interfaces::io::IRequest& request,
                                          interfaces::io::IResponse& response,
                                          std::function<void()> send
                                      )
                                      {
                                          read.handle(request, response, std::move(send));
                                      }
                                  );
            }
            if (options.enable_replace) {
                item_router = std::move(item_router)
                                  .put(
                                      [replace](
                                          interfaces::io::IRequest& request,
                                          interfaces::io::IResponse& response,
                                          std::function<void()> send
                                      )
                                      {
                                          replace.handle(request, response, std::move(send));
                                      }
                                  );
            }
            if (options.enable_patch) {
                item_router = std::move(item_router)
                                  .patch(
                                      [patch](
                                          interfaces::io::IRequest& request,
                                          interfaces::io::IResponse& response,
                                          std::function<void()> send
                                      )
                                      {
                                          patch.handle(request, response, std::move(send));
                                      }
                                  );
            }
            if (options.enable_delete) {
                item_router = std::move(item_router)
                                  .delt(
                                      [remove](
                                          interfaces::io::IRequest& request,
                                          interfaces::io::IResponse& response,
                                          std::function<void()> send
                                      )
                                      {
                                          remove.handle(request, response, std::move(send));
                                      }
                                  );
            }
            base_router = std::move(base_router).add_router(std::move(item_router));
        }

        if (options.extend_routes) {
            options.extend_routes(router, db);
        }
    }

    /** @brief Decodes a JSON object into T using the model's reflected fields. */
    [[nodiscard]] std::expected<T, std::string> from_json(std::string_view body) const
    {
        return RestSerializer<T>{}.from_json(body);
    }

private:
    Rules m_rules{};
    Hooks m_hooks{};
};

} // namespace core::behavior
