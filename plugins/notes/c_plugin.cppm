module;

#include <libpq-fe.h>
#include <uuid.h>

#include <congelado/cpp_plugin.hpp>

#include <cstdlib>

export module notes_plugin;

import std;
import behavior;
import core_database;
import core_logger;
import core_router;
import core_serde;
import interfaces;
import shared;

namespace plugin::notes {

// ─── Connection settings ─────────────────────────────────────────────────────

/** @brief libpq connection parameters, sourced from plugin config or DATABASE_URL. */
class ConnectionSettings
{
public:
    std::string host{"127.0.0.1"};
    std::string port{"5432"};
    std::string dbname{"congelado"};
    std::string user{"postgres"};
    std::string password{};

    [[nodiscard]] static ConnectionSettings from_config(const CongeladoConfig* cfg)
    {
        ConnectionSettings settings;
        if (cfg == nullptr) {
            return settings;
        }
        for (std::size_t i = 0; i + 1 < cfg->count; i += 2) {
            const std::string key{cfg->entries[i].data, cfg->entries[i].size};
            const std::string value{cfg->entries[i + 1].data, cfg->entries[i + 1].size};
            if (key == "host") {
                settings.host = value;
            } else if (key == "port") {
                settings.port = value;
            } else if (key == "dbname") {
                settings.dbname = value;
            } else if (key == "user") {
                settings.user = value;
            } else if (key == "password") {
                settings.password = value;
            }
        }
        return settings;
    }

    /** @brief Parses `postgres://user:password@host:port/dbname`. */
    [[nodiscard]] static std::optional<ConnectionSettings> from_url(std::string_view url)
    {
        const auto SCHEME = url.find("://");
        if (SCHEME == std::string_view::npos) {
            return std::nullopt;
        }
        std::string_view rest = url.substr(SCHEME + 3);
        ConnectionSettings settings;

        if (const auto at = rest.rfind('@'); at != std::string_view::npos) {
            const std::string_view CREDENTIALS = rest.substr(0, at);
            rest = rest.substr(at + 1);
            const auto colon = CREDENTIALS.find(':');
            settings.user = std::string{CREDENTIALS.substr(0, colon)};
            if (colon != std::string_view::npos) {
                settings.password = std::string{CREDENTIALS.substr(colon + 1)};
            }
        }

        if (const auto query = rest.find('?'); query != std::string_view::npos) {
            rest = rest.substr(0, query);
        }
        if (const auto slash = rest.find('/'); slash != std::string_view::npos) {
            settings.dbname = std::string{rest.substr(slash + 1)};
            rest = rest.substr(0, slash);
        }
        if (const auto colon = rest.rfind(':'); colon != std::string_view::npos) {
            settings.host = std::string{rest.substr(0, colon)};
            settings.port = std::string{rest.substr(colon + 1)};
        } else {
            settings.host = std::string{rest};
        }
        return settings;
    }

    /**
     * @brief Parses a libpq keyword/value conninfo string (`host=... port=... dbname=...`).
     * @note The harness and most deploy tooling pass DATABASE_URL in this form, not as a URI —
     * without this every keyword/value DSN silently fell back to the 5432 defaults.
     * @param text the conninfo string.
     * @return the parsed settings, or nullopt when there is no `key=value` pair in it.
     */
    [[nodiscard]] static std::optional<ConnectionSettings> from_kv(std::string_view text)
    {
        if (text.find('=') == std::string_view::npos) {
            return std::nullopt;
        }

        ConnectionSettings settings;
        std::size_t position = 0;
        while (position < text.size()) {
            while (position < text.size() &&
                   std::isspace(static_cast<unsigned char>(text[position])) != 0) {
                ++position;
            }
            std::size_t end = position;
            while (end < text.size() && std::isspace(static_cast<unsigned char>(text[end])) == 0) {
                ++end;
            }
            const std::string_view TOKEN = text.substr(position, end - position);
            position = end;

            const auto equals = TOKEN.find('=');
            if (equals == std::string_view::npos) {
                continue;
            }
            const std::string_view KEY = TOKEN.substr(0, equals);
            std::string_view value = TOKEN.substr(equals + 1);
            if (value.size() >= 2 && (value.front() == '\'' || value.front() == '"') &&
                value.back() == value.front()) {
                value = value.substr(1, value.size() - 2);
            }

            if (KEY == "host") {
                settings.host = std::string{value};
            } else if (KEY == "port") {
                settings.port = std::string{value};
            } else if (KEY == "dbname") {
                settings.dbname = std::string{value};
            } else if (KEY == "user") {
                settings.user = std::string{value};
            } else if (KEY == "password") {
                settings.password = std::string{value};
            }
        }
        return settings;
    }
};

// ─── interfaces::IDatabase over a single blocking libpq connection ───────────

/**
 * @brief libpq-backed `interfaces::IDatabase`.
 *
 * One blocking connection guarded by a mutex: HTTP/2 contract workers hit the same instance
 * from several threads. SELECTs marshal to a JSON array of objects, commands marshal to
 * `{"affected":N}`, and any failure logs and returns an empty string.
 */
class PostgresDatabase final : public interfaces::IDatabase
{
public:
    PostgresDatabase() = default;

    ~PostgresDatabase() override
    {
        disconnect();
    }

    [[nodiscard]] bool connect(const ConnectionSettings& settings)
    {
        const std::lock_guard lock{m_mutex};
        const char* keywords[] = {"host", "port", "dbname", "user", "password", nullptr};
        const char* values[] = {
            settings.host.c_str(),
            settings.port.c_str(),
            settings.dbname.c_str(),
            settings.user.c_str(),
            settings.password.c_str(),
            nullptr,
        };
        m_conn = PQconnectdbParams(keywords, values, 0);
        if (m_conn == nullptr || PQstatus(m_conn) != CONNECTION_OK) {
            core::logger::error(
                "notes",
                "postgres connect failed for {}:{}/{}: {}",
                settings.host,
                settings.port,
                settings.dbname,
                m_conn != nullptr ? PQerrorMessage(m_conn) : "no connection object"
            );
            if (m_conn != nullptr) {
                PQfinish(m_conn);
                m_conn = nullptr;
            }
            return false;
        }
        return true;
    }

    void disconnect() noexcept
    {
        const std::lock_guard lock{m_mutex};
        if (m_conn != nullptr) {
            PQfinish(m_conn);
            m_conn = nullptr;
        }
    }

    [[nodiscard]] std::string_view backend_name() const noexcept override
    {
        return "postgres";
    }

    [[nodiscard]] bool is_connected() const noexcept override
    {
        const std::lock_guard lock{m_mutex};
        return m_conn != nullptr;
    }

    void query(std::string_view sql, shared::QueryReadFn&& result) noexcept override
    {
        execute(sql, std::move(result));
    }

    void insert(std::string_view sql, shared::QueryReadFn&& result) noexcept override
    {
        execute(sql, std::move(result));
    }

    void update(std::string_view sql, shared::QueryReadFn&& result) noexcept override
    {
        execute(sql, std::move(result));
    }

    void remove(std::string_view sql, shared::QueryReadFn&& result) noexcept override
    {
        execute(sql, std::move(result));
    }

private:
    [[nodiscard]] static std::string escape_json(std::string_view value)
    {
        std::string out;
        out.reserve(value.size());
        for (const char c: value) {
            switch (c) {
                case '"':
                    out += "\\\"";
                    break;
                case '\\':
                    out += "\\\\";
                    break;
                case '\n':
                    out += "\\n";
                    break;
                case '\r':
                    out += "\\r";
                    break;
                case '\t':
                    out += "\\t";
                    break;
                default:
                    if (static_cast<unsigned char>(c) < 0x20) {
                        out += std::format("\\u{:04x}", static_cast<unsigned char>(c));
                    } else {
                        out += c;
                    }
            }
        }
        return out;
    }

    /** @brief True for Postgres types that should cross the wire as JSON numbers. */
    [[nodiscard]] static bool numeric_type(Oid type) noexcept
    {
        switch (type) {
            case 20:  // int8
            case 21:  // int2
            case 23:  // int4
            case 26:  // oid
            case 700: // float4
            case 701: // float8
            case 1700: // numeric
                return true;
            default:
                return false;
        }
    }

    [[nodiscard]] static std::string rows_to_json(PGresult* result)
    {
        const int COLUMNS = PQnfields(result);
        std::vector<std::string> names;
        names.reserve(static_cast<std::size_t>(COLUMNS));
        for (int column = 0; column < COLUMNS; ++column) {
            names.emplace_back(PQfname(result, column));
        }
        std::string out = "[";
        for (int row = 0; row < PQntuples(result); ++row) {
            if (row > 0) {
                out += ",";
            }
            out += "{";
            for (int column = 0; column < COLUMNS; ++column) {
                if (column > 0) {
                    out += ",";
                }
                out += std::format(
                    "\"{}\":",
                    escape_json(names[static_cast<std::size_t>(column)])
                );
                if (PQgetisnull(result, row, column) != 0) {
                    out += "null";
                } else {
                    const std::string_view CELL = PQgetvalue(result, row, column);
                    const Oid TYPE = PQftype(result, column);
                    if (TYPE == 16) { // bool
                        out += (CELL == "t") ? "true" : "false";
                    } else if (numeric_type(TYPE)) {
                        out += CELL;
                    } else {
                        out += std::format("\"{}\"", escape_json(CELL));
                    }
                }
            }
            out += "}";
        }
        out += "]";
        return out;
    }

    /** @brief Runs one statement, serializing all access to the shared connection. */
    void execute(std::string_view sql, shared::QueryReadFn result) noexcept
    {
        try {
            const std::lock_guard lock{m_mutex};
            if (m_conn == nullptr) {
                core::logger::error("notes", "postgres query without a connection");
                result("");
                return;
            }
            const std::string STATEMENT{sql};
            PGresult* raw = PQexec(m_conn, STATEMENT.c_str());
            const ExecStatusType status = PQresultStatus(raw);
            if (status == PGRES_TUPLES_OK) {
                result(rows_to_json(raw));
            } else if (status == PGRES_COMMAND_OK) {
                const std::string AFFECTED{PQcmdTuples(raw)};
                std::uint64_t affected = 0;
                if (!AFFECTED.empty()) {
                    std::from_chars(
                        AFFECTED.data(),
                        AFFECTED.data() + AFFECTED.size(),
                        affected
                    );
                }
                result(std::format("{{\"affected\":{}}}", affected));
            } else {
                core::logger::error("notes", "postgres error: {}", PQresultErrorMessage(raw));
                result("");
            }
            PQclear(raw);
        } catch (...) {
            core::logger::error("notes", "postgres exception while executing statement");
            result("");
        }
    }

    mutable std::mutex m_mutex{};
    PGconn* m_conn{nullptr};
};

// ─── core::db::StorageBackend adapter ───────────────────────────────────────

/** @brief Translates behavior SQL into the plugin's IDatabase, then rows back to DbValue. */
class NotesPostgresBackend final : public core::db::StorageBackend
{
public:
    NotesPostgresBackend(interfaces::IDatabase& database, std::string create_sql) :
        m_database{database},
        m_create_sql{std::move(create_sql)}
    {
    }

    [[nodiscard]] std::string_view name() const noexcept override
    {
        return m_database.backend_name();
    }

    [[nodiscard]] bool is_open() const noexcept override
    {
        return m_database.is_connected();
    }

    void open() override
    {
    }

    void close() override
    {
    }

    void create_table(std::string_view) override
    {
        if (!m_create_sql.empty()) {
            (void)execute(m_create_sql);
        }
    }

    void begin() override
    {
    }

    void commit() override
    {
    }

    void rollback() override
    {
    }

    [[nodiscard]] core::db::QueryResult run(const core::db::QuerySpec& spec) override
    {
        core::db::QueryResult result;
        const std::string JSON = execute(spec.to_sql());
        if (JSON.empty()) {
            return result;
        }
        auto document = core_serde::JsonCodec{}.decode<serde::Value>(JSON);
        if (!document) {
            core::logger::error("notes", "could not decode query result: {}", JSON);
            return result;
        }
        const auto* array = std::get_if<serde::Value::Array>(&document->get());
        if (array == nullptr) {
            return result;
        }
        for (const auto& entry: *array) {
            const auto* object = std::get_if<serde::Value::Object>(&entry.get());
            if (object == nullptr) {
                continue;
            }
            core::db::Row row;
            for (const auto& [key, value]: *object) {
                row.cells[key] = to_db_value(value);
            }
            result.rows.push_back(std::move(row));
        }
        result.rows_affected = static_cast<std::uint64_t>(result.rows.size());
        return result;
    }

    std::uint64_t insert(
        std::string_view table,
        const std::map<std::string, core::db::DbValue>& values
    ) override
    {
        std::string columns;
        std::string literals;
        for (const auto& [column, value]: values) {
            columns += (columns.empty() ? "" : ",") + column;
            literals += (literals.empty() ? "" : ",") + core::db::DbValueLiteral{}(value);
        }
        const auto OUT = execute(
            std::format("INSERT INTO {} ({}) VALUES ({})", table, columns, literals)
        );
        return affected(OUT);
    }

    std::uint64_t update(
        std::string_view table,
        const std::map<std::string, core::db::DbValue>& values,
        std::string_view key,
        const core::db::DbValue& key_value
    ) override
    {
        std::string assignments;
        for (const auto& [column, value]: values) {
            assignments += (assignments.empty() ? "" : ",") + column + "=" +
                           core::db::DbValueLiteral{}(value);
        }
        const auto OUT = execute(
            std::format(
                "UPDATE {} SET {} WHERE {}={}",
                table,
                assignments,
                key,
                core::db::DbValueLiteral{}(key_value)
            )
        );
        return affected(OUT);
    }

    std::uint64_t remove(
        std::string_view table,
        std::string_view key,
        const core::db::DbValue& key_value
    ) override
    {
        const auto OUT = execute(
            std::format(
                "DELETE FROM {} WHERE {}={}",
                table,
                key,
                core::db::DbValueLiteral{}(key_value)
            )
        );
        return affected(OUT);
    }

private:
    [[nodiscard]] std::string execute(std::string_view sql)
    {
        std::promise<std::string> promise;
        auto future = promise.get_future();
        m_database.query(
            sql,
            [&promise](std::string_view result)
            {
                promise.set_value(std::string{result});
            }
        );
        return future.get();
    }

    [[nodiscard]] static std::uint64_t affected(std::string_view output)
    {
        if (output.empty()) {
            return 0;
        }
        auto document = core_serde::JsonCodec{}.decode<serde::Value>(output);
        if (!document) {
            return 1;
        }
        const auto* object = std::get_if<serde::Value::Object>(&document->get());
        if (object == nullptr) {
            return 1;
        }
        for (const auto& [key, value]: *object) {
            if (key == "affected") {
                return static_cast<std::uint64_t>(as_integer(value));
            }
        }
        return 1;
    }

    [[nodiscard]] static std::int64_t as_integer(const serde::Value& value)
    {
        return std::visit(
            [](const auto& item) -> std::int64_t
            {
                using T = std::decay_t<decltype(item)>;
                if constexpr (std::same_as<T, bool>) {
                    return item ? 1 : 0;
                } else if constexpr (std::is_integral_v<T>) {
                    return static_cast<std::int64_t>(item);
                } else if constexpr (std::is_floating_point_v<T>) {
                    return static_cast<std::int64_t>(item);
                } else {
                    return 0;
                }
            },
            value.get()
        );
    }

    [[nodiscard]] static core::db::DbValue to_db_value(const serde::Value& value)
    {
        return std::visit(
            [&value](const auto& item) -> core::db::DbValue
            {
                using T = std::decay_t<decltype(item)>;
                if constexpr (std::same_as<T, std::nullptr_t>) {
                    return core::db::Null{};
                } else if constexpr (std::same_as<T, bool>) {
                    return item;
                } else if constexpr (std::is_integral_v<T>) {
                    return static_cast<std::int64_t>(item);
                } else if constexpr (std::is_floating_point_v<T>) {
                    return static_cast<double>(item);
                } else if constexpr (std::same_as<T, std::string>) {
                    return item;
                } else {
                    return serde::Ser::encode_json(value);
                }
            },
            value.get()
        );
    }

    interfaces::IDatabase& m_database;
    std::string m_create_sql;
};

// ─── Notes resource ──────────────────────────────────────────────────────────

class Notes : public behavior::Resource<Notes>
{
public:
    uuids::uuid id{};
    std::string title{};
    std::string body{};
    std::int64_t created_at{};

    [[nodiscard]] static constexpr auto field_metadata()
    {
        return std::tuple{
            serde::FieldMeta<
                "id",
                &Notes::id,
                serde::FieldOptions::init().pk().cache_key()>{},
            serde::FieldMeta<
                "title",
                &Notes::title,
                serde::FieldOptions::init().required().non_empty()>{},
            serde::FieldMeta<"body", &Notes::body, serde::FieldOptions::init()>{},
            serde::FieldMeta<
                "created_at",
                &Notes::created_at,
                serde::FieldOptions::init().created_at()>{},
        };
    }

    [[nodiscard]] static constexpr std::string_view table_name()
    {
        return "notes";
    }
};

/** @brief DDL the backend runs when the facade registers the Notes table. */
[[nodiscard]] inline std::string notes_ddl()
{
    return "CREATE TABLE IF NOT EXISTS notes ("
           "id TEXT PRIMARY KEY,"
           "title TEXT NOT NULL,"
           "body TEXT NOT NULL DEFAULT '',"
           "created_at BIGINT NOT NULL DEFAULT 0)";
}

// ─── Plugin entry ────────────────────────────────────────────────────────────

class NotesPlugin final : public plugin::CppPlugin
{
public:
    static std::string_view plugin_name()
    {
        return "notes";
    }

    static std::string_view plugin_version()
    {
        return "0.1.0";
    }

    static std::uint32_t plugin_capabilities()
    {
        return CONGELADO_CAP_CUSTOM;
    }

    std::string_view name() const override
    {
        return plugin_name();
    }

    std::string_view version() const override
    {
        return plugin_version();
    }

    void configure(const CongeladoConfig* config) override
    {
        m_settings = ConnectionSettings::from_config(config);
    }

    std::int32_t on_ready() override
    {
        auto* router = static_cast<core::router::RouterContext<>*>(
            service(CONGELADO_SERVICE_ROUTER_CONTEXT)
        );
        if (router == nullptr) {
            core::logger::error("notes", "router context service is unavailable");
            return -1;
        }

        ConnectionSettings settings = m_settings;
        if (const char* url = std::getenv("DATABASE_URL"); url != nullptr && *url != '\0') {
            if (auto parsed = ConnectionSettings::from_url(url)) {
                settings = std::move(*parsed);
            } else if (auto parsed = ConnectionSettings::from_kv(url)) {
                settings = std::move(*parsed);
            }
        }
        if (!m_database.connect(settings)) {
            return -1;
        }

        try {
            m_db = core::db::DatabaseBuilder{}
                       .use_backend(
                           std::make_unique<NotesPostgresBackend>(m_database, notes_ddl())
                       )
                       .register_entity<Notes>()
                       .build();
            if (!m_db.is_open()) {
                core::logger::error("notes", "database handle did not open");
                return -1;
            }

            behavior::RestOptions options;
            options.default_representation = true;
            Notes notes;
            notes.install(*router, m_db, options);
        } catch (const std::exception& error) {
            core::logger::error("notes", "resource install failed: {}", error.what());
            return -1;
        } catch (...) {
            core::logger::error("notes", "resource install failed");
            return -1;
        }
        return 0;
    }

    void on_shutdown() override
    {
        m_db.close();
        m_database.disconnect();
    }

private:
    [[nodiscard]] void* service(std::uint32_t id) const
    {
        const auto* host = this->host();
        if (host == nullptr) {
            return nullptr;
        }
        CongeladoValue out{};
        if (host->service_call(host->ctx, id, 0, nullptr, 0, &out) != 0 ||
            out.tag != CONGELADO_VALUE_HANDLE) {
            return nullptr;
        }
        return out.ptr;
    }

    ConnectionSettings m_settings{};
    PostgresDatabase m_database{};
    core::db::Database m_db{};
};

} // namespace plugin::notes

CONGELADO_CPP_PLUGIN(plugin::notes::NotesPlugin)
