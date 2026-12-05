#define UUID_SYSTEM_GENERATOR
#include <uuid.h>

#include <cassert>
#include <cstdio>

import std;
import core_serde;
import core_model;
import core_behavior;
import core_outbox;
import core_database;
import core_router;
import interfaces;
import utils_buffering;
import memory_backends;

namespace {

class Post : public core::behavior::Resource<Post>
{
public:
    uuids::uuid id{};
    std::string title{};
    std::int64_t views{};
    bool deleted{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<
                "id",
                &Post::id,
                serde::FieldOptions::init().pk().cache_key()>{},
            serde::FieldMeta<
                "title",
                &Post::title,
                serde::FieldOptions::init().required().non_empty()>{},
            serde::FieldMeta<
                "views",
                &Post::views,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "deleted",
                &Post::deleted,
                serde::FieldOptions::init().soft_delete()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "pgrst_posts";
    }
};

class Doc : public core::behavior::Audit<Doc>
{
public:
    std::string title{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple_cat(
            core::behavior::Audit<Doc>::audit_metadata(),
            std::tuple{
                serde::FieldMeta<
                    "title",
                    &Doc::title,
                    serde::FieldOptions::init().required().non_empty()>{},
            }
        );
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "pgrst_docs";
    }
};

class TestRequest : public interfaces::io::IRequest
{
public:
    std::string path{};
    std::unordered_map<std::string, std::string> headers{};
    utils::buffering::BufferView body_view{};

    void set_body_text(std::string_view text)
    {
        std::vector<std::byte> bytes;
        bytes.reserve(text.size());
        for (const char c: text) {
            bytes.push_back(static_cast<std::byte>(c));
        }
        const std::size_t size = bytes.size();
        body_view.push_back(
            new utils::buffering::BufferNode(std::move(bytes)),
            0,
            size
        );
    }

    [[nodiscard]] std::string_view get_path() const noexcept override
    {
        return path;
    }

    [[nodiscard]] std::string_view
    find_header(std::variant<std::string_view, interfaces::io::types::Token> name
    ) const noexcept override
    {
        if (const auto* text = std::get_if<std::string_view>(&name)) {
            const auto found = headers.find(std::string{*text});
            return found == headers.end() ? std::string_view{} : std::string_view{found->second};
        }
        return {};
    }

    [[nodiscard]] std::string_view get_accept() const noexcept override
    {
        return find_header(std::string_view{"accept"});
    }

    [[nodiscard]] utils::buffering::BufferView& get_body() noexcept override
    {
        return body_view;
    }

    [[nodiscard]] const utils::buffering::BufferView& get_body() const noexcept override
    {
        return body_view;
    }
};

class TestResponse : public interfaces::io::IResponse
{
public:
    interfaces::io::types::Status status{interfaces::io::types::Status::OK};
    std::unordered_map<std::string, std::string> headers{};
    std::string body{};

    void set_status(interfaces::io::types::Status value) & override
    {
        status = value;
    }

    void set_header(
        std::variant<std::string_view, interfaces::io::types::Token> name,
        std::string_view value
    ) & override
    {
        if (const auto* text = std::get_if<std::string_view>(&name)) {
            headers[std::string{*text}] = std::string{value};
        }
    }

    void set_body(std::vector<std::byte> value) & override
    {
        body.clear();
        body.reserve(value.size());
        for (const std::byte byte: value) {
            body.push_back(static_cast<char>(byte));
        }
    }
};


class SecureDoc : public core::behavior::Resource<SecureDoc>
{
public:
    uuids::uuid id{};
    std::string owner_id{};
    bool published{};
    std::int64_t age{};
    double price{};
    std::string name{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<
                "id",
                &SecureDoc::id,
                serde::FieldOptions::init().pk().cache_key()>{},
            serde::FieldMeta<
                "owner_id",
                &SecureDoc::owner_id,
                serde::FieldOptions::init().required().non_empty()>{},
            serde::FieldMeta<
                "published",
                &SecureDoc::published,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "age",
                &SecureDoc::age,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "price",
                &SecureDoc::price,
                serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "name",
                &SecureDoc::name,
                serde::FieldOptions::init().collation(
                    serde::Collation::case_insensitive_ascii,
                    "en_US.utf8"
                )>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "secure_docs";
    }
};

class SecureRules : public core::model::RuleSet<SecureDoc>
{
public:
    SecureRules()
    {
        enable();
        allow_list_expr(
            [](const core::model::RuleContext& ctx)
            {
                core::model::RuleExprBuilder b;
                return b.or_({
                    b.eq(b.column("published"), b.boolean(true)),
                    b.eq(b.column("owner_id"), b.auth_uid()),
                });
            }
        );
        allow_read(
            [](const core::model::RuleContext& ctx, const SecureDoc& row)
            {
                return row.published || row.owner_id == ctx.auth.uid;
            }
        );
        allow_create(
            [](const core::model::RuleContext& ctx, const SecureDoc& row)
            {
                return row.owner_id == ctx.auth.uid;
            }
        );
        allow_update(
            [](const core::model::RuleContext& ctx, const SecureDoc& before)
            {
                return before.owner_id == ctx.auth.uid;
            },
            [](const core::model::RuleContext& ctx, const SecureDoc&, const SecureDoc& after)
            {
                return after.owner_id == ctx.auth.uid;
            }
        );
        allow_remove(
            [](const core::model::RuleContext& ctx, const SecureDoc& row)
            {
                return row.owner_id == ctx.auth.uid;
            }
        );
    }
};

} // namespace


void test_rules()
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .register_entity<SecureDoc>()
                                .build();

    core::behavior::RestOptions options;
    options.proof_cache = std::make_shared<core::model::RuleProofCache>();
    options.resolve_context = [](interfaces::io::IRequest& req)
    {
        core::model::RuleContext ctx;
        const auto uid = req.find_header("x-user-id");
        if (!uid.empty()) {
            ctx.auth.uid = std::string{uid};
            ctx.auth.authenticated = true;
        }
        ctx.bypass = !req.find_header("x-admin").empty();
        return ctx;
    };

    auto context = std::make_unique<core::router::RouterContext<>>();
    core::behavior::Resource<SecureDoc, SecureRules>{SecureRules{}}.install(
        *context,
        db,
        options
    );
    auto routes = context->build();

    const auto send = [&routes](
                          interfaces::io::types::Method method,
                          const std::string& path,
                          std::string_view uid,
                          std::string_view body,
                          bool admin = false
                      )
    {
        TestRequest request;
        request.path = path;
        if (!uid.empty()) {
            request.headers["x-user-id"] = std::string{uid};
        }
        if (admin) {
            request.headers["x-admin"] = "1";
        }
        if (!body.empty()) {
            request.set_body_text(body);
        }
        TestResponse response;
        bool sent = false;
        routes.match(
            method,
            request.path,
            request,
            response,
            [&sent]
            {
                sent = true;
            }
        );
        assert(sent);
        return response;
    };

    const auto created = send(
        interfaces::io::types::Method::POST,
        "/secure_docs",
        "u1",
        R"({"owner_id":"u1","published":false})"
    );
    assert(created.status == interfaces::io::types::Status::CREATED);

    const auto spoofed = send(
        interfaces::io::types::Method::POST,
        "/secure_docs",
        "u1",
        R"({"owner_id":"u2","published":false})"
    );
    assert(spoofed.status == interfaces::io::types::Status::FORBIDDEN);

    const auto all = db.all<SecureDoc>();
    assert(all.size() == 1);
    const std::string id = uuids::to_string(all.front().id);

    const auto unconstrained = send(
        interfaces::io::types::Method::GET,
        "/secure_docs",
        "u2",
        ""
    );
    assert(unconstrained.status == interfaces::io::types::Status::FORBIDDEN);

    const auto owner_list = send(
        interfaces::io::types::Method::GET,
        "/secure_docs?owner_id=eq.u1",
        "u1",
        ""
    );
    assert(owner_list.status == interfaces::io::types::Status::OK);
    assert(owner_list.body.find(id) != std::string::npos);
    assert(options.proof_cache->size() > 0);

    const auto foreign_list = send(
        interfaces::io::types::Method::GET,
        "/secure_docs?owner_id=eq.u2",
        "u1",
        ""
    );
    assert(foreign_list.status == interfaces::io::types::Status::FORBIDDEN);

    const auto public_list = send(
        interfaces::io::types::Method::GET,
        "/secure_docs?published=eq.true",
        "u2",
        ""
    );
    assert(public_list.status == interfaces::io::types::Status::OK);

    const auto private_list = send(
        interfaces::io::types::Method::GET,
        "/secure_docs?published=eq.false",
        "u2",
        ""
    );
    assert(private_list.status == interfaces::io::types::Status::FORBIDDEN);

    const auto own_read = send(
        interfaces::io::types::Method::GET,
        "/secure_docs/" + id,
        "u1",
        ""
    );
    assert(own_read.status == interfaces::io::types::Status::OK);

    const auto other_read = send(
        interfaces::io::types::Method::GET,
        "/secure_docs/" + id,
        "u2",
        ""
    );
    assert(other_read.status == interfaces::io::types::Status::FORBIDDEN);

    const auto other_patch = send(
        interfaces::io::types::Method::PATCH,
        "/secure_docs/" + id,
        "u2",
        R"({"published":true})"
    );
    assert(other_patch.status == interfaces::io::types::Status::FORBIDDEN);

    const auto other_delete = send(
        interfaces::io::types::Method::DELETE,
        "/secure_docs/" + id,
        "u2",
        ""
    );
    assert(other_delete.status == interfaces::io::types::Status::FORBIDDEN);

    const auto admin_read = send(
        interfaces::io::types::Method::GET,
        "/secure_docs/" + id,
        "",
        "",
        true
    );
    assert(admin_read.status == interfaces::io::types::Status::OK);

    const auto own_delete = send(
        interfaces::io::types::Method::DELETE,
        "/secure_docs/" + id,
        "u1",
        ""
    );
    assert(own_delete.status == interfaces::io::types::Status::NO_CONTENT);
}

void test_parser()
{
// ── PostgREST query parser ───────────────────────────────────────────────
{
    const auto query = core::behavior::RestQueryParser{}.parse(
        "/posts?select=id,title&order=views.desc,title.asc&limit=5&offset=2&title=eq.Hello"
    );
    assert(query.has_value());
    assert(query->select.size() == 2);
    assert(query->select[0] == "id");
    assert(query->select[1] == "title");
    assert(query->order.size() == 2);
    assert(query->order[0].column == "views");
    assert(query->order[0].direction == core::db::SortOrder::DESC);
    assert(query->limit == 5);
    assert(query->offset == 2);
    assert(query->filters.size() == 1);
    assert(query->filters[0].column == "title");
    assert(query->filters[0].op == "eq");
    assert(query->filters[0].value == "Hello");
}

// ── AND / OR / IN / IS / LIKE ────────────────────────────────────────────
{
    const auto query = core::behavior::RestQueryParser{}.parse(
        "/posts?and=(views.gte.10,title.ilike.*hello*)"
        "&or=(views.eq.0,views.eq.1)"
        "&id=in.(a,b)"
        "&deleted_at=is.null"
    );
    assert(query.has_value());
    assert(query->filters.size() == 4); // two from `and`, one `in`, one `is`
    assert(query->or_groups.size() == 1); // one `or`
    assert(query->or_groups[0].size() == 2);
}

// ── Invalid query is rejected, not silently ignored ─────────────────────
{
    const auto query = core::behavior::RestQueryParser{}.parse("/posts?order=views.sideways");
    assert(!query.has_value());
}
}

void test_model()
{
// ── Model behavior: UUID PK, CRUD, validation ────────────────────────────
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .register_entity<Post>()
                                .build();

    Post post;
    post.title = "Hello";
    post.views = 3;

    const Post saved = post.insert(db);
    assert(!saved.id.is_nil());

    const auto found = db.find<Post>(core::db::to_db_value(saved.id));
    assert(found.has_value());
    assert(found->title == "Hello");
    assert(found->views == 3);

    Post invalid;
    invalid.title = "";
    const auto validation = Post::validate_value(invalid);
    assert(!validation.has_value());

    const auto decoded = Post{}.from_json(R"({"title":"From JSON","views":9})");
    assert(decoded.has_value());
    assert(decoded->title == "From JSON");
    assert(decoded->views == 9);

    const auto rejected = Post{}.from_json(R"({"title":"","views":9})");
    assert(!rejected.has_value());
    const auto unknown = Post{}.from_json(R"({"nope":1})");
    assert(!unknown.has_value());

    // Resource<T> installs /pgrst_posts and /pgrst_posts/:id.
    core::router::RouterContext<> context;
    const std::size_t before = context.get_router_size();
    core::behavior::Resource<Post>{}.install(context, db);
    assert(context.get_router_size() > before);
    auto routes = context.build();

    TestRequest request;
    request.path = "/pgrst_posts?order=views.desc&limit=1";
    TestResponse response;
    bool sent = false;
    routes.match(
        interfaces::io::types::Method::GET,
        request.path,
        request,
        response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(response.status == interfaces::io::types::Status::OK);
    assert(response.body.find("Hello") != std::string::npos);
    assert(response.body.find("\"views\":3") != std::string::npos);

    TestRequest create_request;
    create_request.path = "/pgrst_posts";
    create_request.headers["prefer"] = "return=representation";
    create_request.set_body_text(R"({"title":"Created","views":11})");
    TestResponse create_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::POST,
        create_request.path,
        create_request,
        create_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(create_response.status == interfaces::io::types::Status::CREATED);
    assert(create_response.body.find("Created") != std::string::npos);

    TestRequest filter_request;
    filter_request.path = "/pgrst_posts?title=eq.Created&select=title";
    TestResponse filter_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::GET,
        filter_request.path,
        filter_request,
        filter_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(filter_response.status == interfaces::io::types::Status::OK);
    assert(filter_response.body.find("Created") != std::string::npos);
    assert(filter_response.body.find("Hello") == std::string::npos);
    assert(filter_response.body.find("views") == std::string::npos);

    TestRequest or_request;
    or_request.path = "/pgrst_posts?or=(views.eq.3,views.eq.11)&order=views.asc";
    TestResponse or_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::GET,
        or_request.path,
        or_request,
        or_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(or_response.status == interfaces::io::types::Status::OK);
    assert(or_response.body.find("Hello") != std::string::npos);
    assert(or_response.body.find("Created") != std::string::npos);

    TestRequest in_request;
    in_request.path = "/pgrst_posts?title=in.(Hello,Created)";
    TestResponse in_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::GET,
        in_request.path,
        in_request,
        in_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(in_response.status == interfaces::io::types::Status::OK);
    assert(in_response.body.find("Hello") != std::string::npos);
    assert(in_response.body.find("Created") != std::string::npos);

    const std::string id = uuids::to_string(saved.id);
    TestRequest read_request;
    read_request.path = "/pgrst_posts/" + id;
    TestResponse read_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::GET,
        read_request.path,
        read_request,
        read_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(read_response.status == interfaces::io::types::Status::OK);
    assert(read_response.body.find("Hello") != std::string::npos);

    TestRequest patch_request;
    patch_request.path = "/pgrst_posts/" + id;
    patch_request.headers["prefer"] = "return=representation";
    patch_request.set_body_text(R"({"views":42})");
    TestResponse patch_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::PATCH,
        patch_request.path,
        patch_request,
        patch_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(patch_response.status == interfaces::io::types::Status::OK);
    assert(patch_response.body.find("\"views\":42") != std::string::npos);

    TestRequest delete_request;
    delete_request.path = "/pgrst_posts/" + id;
    TestResponse delete_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::DELETE,
        delete_request.path,
        delete_request,
        delete_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(delete_response.status == interfaces::io::types::Status::NO_CONTENT);

    TestRequest missing_request;
    missing_request.path = "/pgrst_posts/" + id;
    TestResponse missing_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::GET,
        missing_request.path,
        missing_request,
        missing_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(missing_response.status == interfaces::io::types::Status::NOT_FOUND);

    TestRequest invalid_request;
    invalid_request.path = "/pgrst_posts";
    invalid_request.set_body_text(R"({"title":"","views":1})");
    TestResponse invalid_response;
    sent = false;
    routes.match(
        interfaces::io::types::Method::POST,
        invalid_request.path,
        invalid_request,
        invalid_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(invalid_response.status == interfaces::io::types::Status::BAD_REQUEST);
}
}

void test_audit()
{
// ── Audit base: UUID, timestamps, soft delete ────────────────────────────
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .register_entity<Doc>()
                                .build();

    Doc doc;
    doc.title = "Audited";
    const Doc saved = doc.insert(db);
    assert(!saved.id.is_nil());
    assert(!saved.created_at.empty());
    assert(!saved.updated_at.empty());
    assert(!saved.deleted);

    const auto found = db.find<Doc>(core::db::to_db_value(saved.id));
    assert(found.has_value());
    assert(found->title == "Audited");

    Doc to_delete = *found;
    to_delete.remove(db);
    assert(to_delete.deleted);
    const auto after = db.find<Doc>(core::db::to_db_value(saved.id));
    assert(after.has_value());
    assert(after->deleted);
}
}


void test_solver()
{
    core::model::RuleExprBuilder b;
    core::model::RuleContext ctx;
    ctx.auth.uid = "u1";
    core::model::RuleSolver<SecureDoc> solver;

    const auto age = b.column("age");
    assert(solver.implies(
        b.ge(age, b.integer(18)),
        b.gt(age, b.integer(10)),
        ctx,
        {}
    ));
    assert(!solver.implies(
        b.gt(age, b.integer(10)),
        b.ge(age, b.integer(18)),
        ctx,
        {}
    ));

    const auto price = b.column("price");
    assert(solver.implies(
        b.le(b.add(price, b.real(5.0)), b.real(100.0)),
        b.le(price, b.real(95.0)),
        ctx,
        {}
    ));
    assert(!solver.implies(
        b.le(price, b.real(100.0)),
        b.le(b.add(price, b.real(5.0)), b.real(100.0)),
        ctx,
        {}
    ));

    const auto name = b.column("name");
    assert(solver.implies(
        b.like(name, "abc%"),
        b.like(name, "a%"),
        ctx,
        {}
    ));
    assert(solver.implies(
        b.like(name, "abc%"),
        b.like(name, "%b%"),
        ctx,
        {}
    ));
    assert(!solver.implies(
        b.like(name, "a%"),
        b.like(name, "%b%"),
        ctx,
        {}
    ));
    assert(solver.implies(
        b.ilike(name, "ABC%"),
        b.ilike(name, "abc%"),
        ctx,
        {}
    ));
    assert(solver.implies(
        b.like(name, "a_c"),
        b.like(name, "a_c"),
        ctx,
        {}
    ));

    const auto secure_ddl = core::db::reflect::SqlGenerator{}.create_table<SecureDoc>();
    assert(secure_ddl.find("COLLATE en_US.utf8") != std::string::npos);

    core::model::RuleSolverOptions sql_server_options;
    sql_server_options.like_dialect = core::model::LikeDialect::sql_server;
    core::model::RuleSolver<SecureDoc> sql_server{sql_server_options};
    assert(sql_server.implies(
        b.like(name, "[a-c]%"),
        b.like(name, "[a-c]%"),
        ctx,
        {}
    ));

    core::model::RuleProofCache cache{1, std::chrono::seconds{60}};
    assert(!cache.contains("proof"));
    cache.put("proof");
    assert(cache.contains("proof"));
    assert(cache.size() == 1);

    core::model::RuleSolverOptions limited_options;
    limited_options.max_nodes = 1;
    core::model::RuleSolver<SecureDoc> limited{limited_options};
    assert(!limited.implies(
        b.ge(age, b.integer(18)),
        b.gt(age, b.integer(10)),
        ctx,
        {}
    ));

    core::model::RuleLookup batch_lookup{
        [](const std::vector<std::pair<std::string, std::string>>& keys)
        {
            std::vector<core::model::RuleFact> facts;
            for (const auto& [path, field]: keys) {
                facts.push_back(
                    core::model::RuleFact{
                        .path = path,
                        .field = field,
                        .value = "admin",
                        .exists = true,
                    }
                );
            }
            return facts;
        }
    };
    auto batch_facts = batch_lookup.collect({b.exists("/users/u1"), b.get("/users/u1", "role")});
    assert(batch_facts.size() == 2);

    core::model::RuleLookup lookup{
        [](std::string_view path, std::string_view) -> std::optional<core::model::RuleFact>
        {
            if (path == "/memberships/u1_team1") {
                return core::model::RuleFact{.path = std::string{path}, .exists = true};
            }
            return std::nullopt;
        }
    };
    auto loaded = lookup.collect({b.exists("/memberships/u1_team1")});
    assert(loaded.size() == 1);

    const core::model::RuleFact membership{
        .path = "/memberships/u1_team1",
        .exists = true,
    };
    assert(solver.implies(
        b.boolean(true),
        b.exists("/memberships/u1_team1"),
        ctx,
        {membership}
    ));
    assert(!solver.implies(
        b.boolean(true),
        b.exists("/memberships/u1_team1"),
        ctx,
        {}
    ));

    const core::model::RuleFact role{
        .path = "/users/u1",
        .field = "role",
        .value = "admin",
        .exists = true,
    };
    assert(solver.implies(
        b.boolean(true),
        b.eq(b.get("/users/u1", "role"), b.string("admin")),
        ctx,
        {role}
    ));
}


void test_hooks()
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .build();

    core::behavior::ResourceHooks<Post> hooks;
    hooks.before_create = [](core::behavior::HookContext&, Post& row)
    {
        row.title = "hooked";
    };
    std::string created_title;
    hooks.after_create = [&](core::behavior::HookContext&, const Post& row)
    {
        created_title = row.title;
    };

    bool extended = false;
    core::behavior::RestOptions options;
    options.extend_routes = [&](core::router::RouterContext<>&, core::db::Database&)
    {
        extended = true;
    };

    core::router::RouterContext<> context;
    core::behavior::Resource<Post, core::model::RuleSet<Post>, core::behavior::ResourceHooks<Post>>
        resource{core::model::RuleSet<Post>{}, hooks};
    resource.install(context, db, options);
    assert(extended);

    auto routes = context.build();
    TestRequest request;
    request.path = "/pgrst_posts";
    request.set_body_text(R"({"title":"raw","views":1})");
    TestResponse response;
    bool sent = false;
    routes.match(
        interfaces::io::types::Method::POST,
        request.path,
        request,
        response,
        [&sent]
        {
            sent = true;
        }
    );

    assert(sent);
    assert(response.status == interfaces::io::types::Status::CREATED);
    assert(created_title == "hooked");
}


void test_custom_behavior()
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .build();

    std::string published_id;
    core::behavior::RestOptions options;
    options.enable_list = false;
    options.enable_delete = false;
    options.enable_bulk_delete = false;
    options.extend_routes = [&](core::router::RouterContext<>& context, core::db::Database&)
    {
        core::router::Router<>{context, "pgrst_posts/publish"}
            .post(
                [&published_id](
                    interfaces::io::IRequest& request,
                    interfaces::io::IResponse& response,
                    std::function<void()> send
                )
                {
                    published_id = core::behavior::RestPath{request.get_path()}.id();
                    response.set_status(interfaces::io::types::Status::OK);
                    send();
                }
            );
    };

    core::router::RouterContext<> context;
    core::behavior::Resource<Post>{}.install(context, db, options);
    auto routes = context.build();

    TestRequest publish_request;
    publish_request.path = "/pgrst_posts/publish";
    TestResponse publish_response;
    bool sent = false;
    routes.match(
        interfaces::io::types::Method::POST,
        publish_request.path,
        publish_request,
        publish_response,
        [&sent]
        {
            sent = true;
        }
    );
    assert(sent);
    assert(publish_response.status == interfaces::io::types::Status::OK);
    assert(published_id == "publish");

    bool list_rejected = false;
    try {
        TestRequest list_request;
        list_request.path = "/pgrst_posts";
        TestResponse list_response;
        routes.match(
            interfaces::io::types::Method::GET,
            list_request.path,
            list_request,
            list_response,
            [] {}
        );
    } catch (const std::runtime_error&) {
        list_rejected = true;
    }
    assert(list_rejected);

    bool delete_rejected = false;
    try {
        TestRequest delete_request;
        delete_request.path = "/pgrst_posts/abc";
        TestResponse delete_response;
        routes.match(
            interfaces::io::types::Method::DELETE,
            delete_request.path,
            delete_request,
            delete_response,
            [] {}
        );
    } catch (const std::runtime_error&) {
        delete_rejected = true;
    }
    assert(delete_rejected);
}


void test_transaction_core()
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .register_entity<Post>()
                                .build();

    Post post;
    post.title = "rolled back";
    {
        auto transaction = db.transaction();
        (void)post.insert(db);
        transaction.rollback();
    }
    assert(db.count<Post>() == 0);

    bool committed = false;
    {
        auto transaction = db.transaction();
        transaction.after_commit([&] { committed = true; });
        transaction.commit();
    }
    assert(committed);

    bool rolled_back = false;
    {
        auto transaction = db.transaction();
        transaction.after_commit([&] { rolled_back = true; });
        transaction.rollback();
    }
    assert(!rolled_back);
}

void test_transaction_hook_rollback()
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .build();

    core::behavior::ResourceHooks<Post> failing;
    failing.after_create = [](core::behavior::HookContext&, const Post&)
    {
        throw std::runtime_error("hook failed");
    };
    core::router::RouterContext<> context;
    core::behavior::Resource<Post, core::model::RuleSet<Post>, core::behavior::ResourceHooks<Post>>
        resource{core::model::RuleSet<Post>{}, failing};
    resource.install(context, db);
    auto routes = context.build();

    TestRequest request;
    request.path = "/pgrst_posts";
    request.set_body_text(R"({"title":"rejected","views":1})");
    TestResponse response;
    bool threw = false;
    try {
        routes.match(
            interfaces::io::types::Method::POST,
            request.path,
            request,
            response,
            [] {}
        );
    } catch (const std::runtime_error&) {
        threw = true;
    }
    assert(threw);
    assert(db.count<Post>() == 0);
}

void test_transaction_after_commit()
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .build();

    bool side_effect = false;
    core::behavior::ResourceHooks<Post> deferred;
    deferred.after_create = [&](core::behavior::HookContext& hook, const Post&)
    {
        hook.transaction->after_commit([&] { side_effect = true; });
    };
    core::router::RouterContext<> context;
    core::behavior::Resource<Post, core::model::RuleSet<Post>, core::behavior::ResourceHooks<Post>>
        resource{core::model::RuleSet<Post>{}, deferred};
    resource.install(context, db);
    auto routes = context.build();

    TestRequest request;
    request.path = "/pgrst_posts";
    request.set_body_text(R"({"title":"committed","views":2})");
    TestResponse response;
    bool sent = false;
    routes.match(
        interfaces::io::types::Method::POST,
        request.path,
        request,
        response,
        [&sent] { sent = true; }
    );
    assert(sent);
    assert(side_effect);
    assert(db.count<Post>() == 1);
}


void test_outbox()
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .build();

    core::outbox::OutboxStore store{db};
    core::behavior::RestOptions options;
    options.outbox = &store;

    core::router::RouterContext<> context;
    core::behavior::Resource<Post>{}.install(context, db, options);
    auto routes = context.build();

    TestRequest request;
    request.path = "/pgrst_posts";
    request.set_body_text(R"({"title":"persisted","views":1})");
    TestResponse response;
    bool sent = false;
    routes.match(
        interfaces::io::types::Method::POST,
        request.path,
        request,
        response,
        [&sent] { sent = true; }
    );
    assert(sent);

    auto events = store.pending();
    assert(events.size() == 1);
    assert(events[0].type == "pgrst_posts.created");

    // A new store over the same database sees the durable row.
    core::outbox::OutboxStore reopened{db};
    assert(reopened.pending().size() == 1);

    // Appends inside a rolled-back transaction never survive.
    {
        auto transaction = db.transaction();
        reopened.append(core::outbox::Event{"ignored", "{}", "none"});
        transaction.rollback();
    }
    assert(reopened.pending().size() == 1);

    class CountingAdapter final : public core::outbox::Adapter
    {
    public:
        void dispatch(const core::outbox::Event&) override
        {
            ++count;
        }

        int count{0};
    };

    CountingAdapter adapter;
    core::outbox::OutboxDrainer drainer{reopened, adapter};
    assert(drainer.on_fire("other.job") == 0);
    assert(drainer.on_fire(core::outbox::OutboxDrainer::job_name) == 1);
    assert(adapter.count == 1);
    assert(reopened.pending().empty());
}


void test_service_adapter()
{
    class FakeNotifier final : public interfaces::notify::IUserNotifier
    {
    public:
        [[nodiscard]] std::string_view channel() const noexcept override
        {
            return "fake";
        }

        interfaces::notify::Receipt send(const interfaces::notify::Message& message) override
        {
            last = message;
            ++count;
            return interfaces::notify::Receipt{true, "1", ""};
        }

        [[nodiscard]] std::size_t sent_count() const noexcept override
        {
            return count;
        }

        interfaces::notify::Message last{};
        std::size_t count{0};
    };

    class FakeWorkers final : public interfaces::IWorkerOrchestrator
    {
    public:
        [[nodiscard]] std::string_view backend_name() const noexcept override
        {
            return "fake";
        }

        void enqueue(
            std::string_view task_type,
            const interfaces::Value& value,
            std::move_only_function<void(std::optional<std::string>)> callback
        ) override
        {
            last_task = task_type;
            input_was_null = value.is_null();
            callback(std::string{"task-1"});
        }

        void claim(
            std::string_view,
            std::optional<std::string_view>,
            std::move_only_function<void(std::optional<std::string>)> callback
        ) override
        {
            callback(std::nullopt);
        }

        void submit_result(
            std::string_view,
            bool,
            const std::unordered_map<std::string, std::string>&,
            std::move_only_function<void(bool)> callback
        ) override
        {
            callback(true);
        }

        void requeue(
            std::string_view,
            std::move_only_function<void(std::size_t)> callback
        ) override
        {
            callback(0);
        }

        void queue_size(
            std::string_view,
            std::move_only_function<void(std::size_t)> callback
        ) override
        {
            callback(0);
        }

        void start_workflow(
            std::string_view,
            const std::unordered_map<std::string, std::string>&,
            std::move_only_function<void(std::optional<std::string>)> callback
        ) override
        {
            callback(std::nullopt);
        }

        void start_server() override {}

        void shutdown_all() override {}

        void set_health_callback(
            std::move_only_function<void(const interfaces::OrchestratorInfo&)>
        ) override
        {
        }

        std::string last_task{};
        bool input_was_null{true};
    };

    FakeNotifier notifier;
    FakeWorkers workers;
    core::outbox::ServiceAdapter adapter{&notifier, nullptr, &workers};
    adapter.bind(
        core::outbox::OutboxBinding{
            .event_type = "post.created",
            .target = core::outbox::OutboxTarget::notify,
            .destination = {},
            .channel = interfaces::notify::Channel::email,
            .recipients = {{.address = "reader@example.com"}},
            .subject = "New post",
        }
    );

    adapter.bind(
        core::outbox::OutboxBinding{
            .event_type = "post.updated",
            .target = core::outbox::OutboxTarget::worker,
            .destination = "post-indexer",
        }
    );

    adapter.dispatch(core::outbox::Event{"post.created", R"({"id":"1"})", "1"});
    assert(notifier.count == 1);
    assert(notifier.last.subject == "New post");
    assert(notifier.last.text == R"({"id":"1"})");
    assert(notifier.last.recipients.size() == 1);
    assert(notifier.last.recipients[0].address == "reader@example.com");

    adapter.dispatch(core::outbox::Event{"post.updated", R"({"id":"2"})", "2"});
    assert(workers.last_task == "post-indexer");
    assert(!workers.input_was_null);
}


void test_resource_services()
{
    class FakeNotifier final : public interfaces::notify::IUserNotifier
    {
    public:
        [[nodiscard]] std::string_view channel() const noexcept override
        {
            return "fake";
        }

        interfaces::notify::Receipt send(const interfaces::notify::Message& message) override
        {
            last = message;
            ++count;
            return interfaces::notify::Receipt{true, "1", ""};
        }

        [[nodiscard]] std::size_t sent_count() const noexcept override
        {
            return count;
        }

        interfaces::notify::Message last{};
        std::size_t count{0};
    };

    FakeNotifier notifier;
    core::behavior::ResourceServices services{
        nullptr,
        nullptr,
        nullptr,
        &notifier,
    };

    core::behavior::ResourceHooks<Post> hooks;
    hooks.after_create = [](core::behavior::HookContext& hook, const Post& post)
    {
        (void)hook.services.notify(
            interfaces::notify::Message{
                .channel = interfaces::notify::Channel::email,
                .recipients = {{.address = "reader@example.com"}},
                .subject = post.title,
                .text = post.title,
            }
        );
    };

    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .build();
    core::behavior::RestOptions options;
    options.services = services;

    core::router::RouterContext<> context;
    core::behavior::Resource<Post, core::model::RuleSet<Post>, core::behavior::ResourceHooks<Post>>
        resource{core::model::RuleSet<Post>{}, hooks};
    resource.install(context, db, options);
    auto routes = context.build();

    TestRequest request;
    request.path = "/pgrst_posts";
    request.set_body_text(R"({"title":"notified","views":1})");
    TestResponse response;
    bool sent = false;
    routes.match(
        interfaces::io::types::Method::POST,
        request.path,
        request,
        response,
        [&sent] { sent = true; }
    );

    assert(sent);
    assert(notifier.count == 1);
    assert(notifier.last.subject == "notified");
    assert(notifier.last.recipients.size() == 1);
    assert(!services.cache_get("missing").has_value());
    assert(services.cache_erase("missing") == false);
}


void test_field_encryption()
{
    const auto cipher = core::behavior::Aes256Gcm::from_hex(
        "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    );
    assert(cipher.has_value());
    const std::string encrypted = cipher->encrypt("hello world");
    assert(encrypted.starts_with("v1:"));
    const auto decrypted = cipher->decrypt(encrypted);
    assert(decrypted.has_value());
    assert(*decrypted == "hello world");

    const auto wrong = core::behavior::Aes256Gcm::from_hex(
        "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
    );
    assert(wrong.has_value());
    assert(!wrong->decrypt(encrypted).has_value());
}

int main()
{
    test_parser();
    test_model();
    test_hooks();
    test_custom_behavior();
    test_transaction_core();
    test_transaction_hook_rollback();
    test_transaction_after_commit();
    test_outbox();
    test_service_adapter();
    test_field_encryption();
    test_resource_services();
    test_audit();
    test_rules();
    test_solver();

    std::puts("core_behavior tests passed");
    return 0;
}
