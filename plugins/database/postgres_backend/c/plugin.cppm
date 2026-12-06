module;

#define CONGELADO_GUEST
#include <congelado/cpp_plugin.hpp>
#include <libpq-fe.h>

export module postgres_backend_c_plugin;

import interfaces;
import shared;
import core_logger;
import core_events;
import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

/**
 * @brief Storage-only Postgres backend for the core database abstraction.
 *
 * Implements `interfaces::IDatabase` over a single blocking libpq connection
 * and advertises `CONGELADO_CAP_STORAGE`, so the host's `storage_get` dispatch
 * can hand this instance to `connector::Connector::set_database()`. Connection
 * setup uses `PQconnectdbParams` (keyword/value arrays) rather than string
 * interpolation, so a quote in a config value cannot break the connstring.
 *
 * A failed connect leaves `m_conn` null and every call degrades to an empty
 * result — the same optional-infra behaviour as the existing postgres plugin.
 */
class PostgresBackendPlugin final :
    public plugin::CppPlugin,
    public interfaces::IDatabase
{
public:
    static std::string_view plugin_name()
    {
        return "postgres_backend";
    }

    static std::string_view plugin_version()
    {
        return "0.1.0";
    }

    static std::uint32_t plugin_capabilities()
    {
        return 4;
    }

    std::string_view name() const override
    {
        return plugin_name();
    }

    std::string_view version() const override
    {
        return plugin_version();
    }

    void configure(const CongeladoConfig* cfg) override
    /**
     * @brief Opens the libpq connection from config.
     * @param host host callback table (used only for `host.log`).
     * @param cfg config view: `user` (postgres), `password` (empty), `host`
     * (localhost), `dbname` (congelado), `port` (5432).
     */
    {
        const auto params = connection_params(cfg);
        const char* keywords[] = {
            "host", "port", "dbname", "user", "password", nullptr
        };
        const char* values[] = {
            params.host.c_str(),
            params.port.c_str(),
            params.dbname.c_str(),
            params.user.c_str(),
            params.password.c_str(),
            nullptr
        };
        m_conn = PQconnectdbParams(keywords, values, 0);
        if (PQstatus(m_conn) != CONNECTION_OK) {
            const std::string message = std::format("postgres_backend: {}", PQerrorMessage(m_conn));
            core::logger::warning("postgres_backend", "connect failed: {}", PQerrorMessage(m_conn));
            core::events::publish("postgres_backend.connection.failed", {{"host", params.host}});
            PQfinish(m_conn);
            m_conn = nullptr;
            return;
        }
        core::logger::debug(
            "postgres_backend",
            "connected to {}:{}/{}",
            params.host,
            params.port,
            params.dbname
        );
        core::events::publish(
            "postgres_backend.connection.established",
            {{"host", params.host}, {"dbname", params.dbname}}
        );
    }

    void on_shutdown() override
    {
        if (m_conn != nullptr) {
            PQfinish(m_conn);
            m_conn = nullptr;
        }
    }

    std::int32_t call(
        std::uint32_t operation,
        const CongeladoValue*,
        std::size_t,
        CongeladoValue* out
    ) override
    {
        if (operation != 0 || out == nullptr) {
            return -1;
        }
        out->tag = CONGELADO_VALUE_HANDLE;
        out->ptr = static_cast<interfaces::IDatabase*>(this);
        return 0;
    }

    [[nodiscard]] std::string_view backend_name() const noexcept override
    {
        return "postgres";
    }

    [[nodiscard]] bool is_connected() const noexcept override
    {
        return m_conn != nullptr;
    }

    void query(std::string_view sql, shared::QueryReadFn&& result) noexcept override
    {
        exec(sql, std::move(result));
    }

    void insert(std::string_view sql, shared::QueryReadFn&& result) noexcept override
    {
        exec(sql, std::move(result));
    }

    void update(std::string_view sql, shared::QueryReadFn&& result) noexcept override
    {
        exec(sql, std::move(result));
    }

    void remove(std::string_view sql, shared::QueryReadFn&& result) noexcept override
    {
        exec(sql, std::move(result));
    }

private:
    /** @brief Connection parameters with local-dev defaults. Pure, testable. */
    class ConnectionParams
    {
        public:
        std::string user{"postgres"};
        std::string password{};
        std::string host{"localhost"};
        std::string dbname{"congelado"};
        std::string port{"5432"};
    };

    [[nodiscard]] static ConnectionParams connection_params(const CongeladoConfig* cfg)
    {
        ConnectionParams params;
        if (cfg == nullptr) {
            return params;
        }
        for (std::size_t i = 0; i + 1 < cfg->count; i += 2) {
            const std::string key{cfg->entries[i].data, cfg->entries[i].size};
            const std::string value{cfg->entries[i + 1].data, cfg->entries[i + 1].size};
            if (key == "user") {
                params.user = value;
            } else if (key == "password") {
                params.password = value;
            } else if (key == "host") {
                params.host = value;
            } else if (key == "dbname") {
                params.dbname = value;
            } else if (key == "port") {
                params.port = value;
            }
        }
        return params;
    }

    /** @brief Escapes a value for embedding in a single-quoted SQL literal. */
    [[nodiscard]] static std::string escape_sql_literal(std::string_view value)
    {
        std::string out;
        out.reserve(value.size());
        for (const char c: value) {
            out += (c == '\'') ? "''" : std::string_view{&c, 1};
        }
        return out;
    }

    /** @brief Escapes a cell for a JSON string literal. */
    [[nodiscard]] static std::string escape_json(std::string_view value)
    {
        std::string out;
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

    /** @brief Marshals a SELECT result into a JSON array of column->cell objects. */
    [[nodiscard]] static std::string rows_to_json(PGresult* result)
    {
        const int column_count = PQnfields(result);
        std::vector<std::string> names;
        for (int column = 0; column < column_count; ++column) {
            names.emplace_back(PQfname(result, column));
        }
        std::string out = "[";
        for (int row = 0; row < PQntuples(result); ++row) {
            if (row > 0) {
                out += ",";
            }
            out += "{";
            for (int column = 0; column < column_count; ++column) {
                if (column > 0) {
                    out += ",";
                }
                out += std::format("\"{}\":", escape_json(names[static_cast<std::size_t>(column)]));
                out += PQgetisnull(result, row, column) != 0
                           ? "null"
                           : std::format("\"{}\"", escape_json(PQgetvalue(result, row, column)));
            }
            out += "}";
        }
        out += "]";
        return out;
    }

    /**
     * @brief Runs raw SQL. The sql text is a trusted caller payload (same trust
     * boundary as every other IDatabase backend in this codebase); values must
     * be escaped by the caller via `escape_sql_literal`/parameterization.
     */
    void exec(std::string_view sql, shared::QueryReadFn result) noexcept
    {
        if (m_conn == nullptr) {
            core::logger::warning("postgres_backend", "exec skipped, no connection: {}", sql);
            result("");
            return;
        }
        try {
            const std::string statement{sql};
            PGresult* raw = PQexec(m_conn, statement.c_str());
            const ExecStatusType status = PQresultStatus(raw);
            if (status == PGRES_TUPLES_OK) {
                result(rows_to_json(raw));
            } else if (status == PGRES_COMMAND_OK) {
                result("ok");
            } else {
                core::events::publish(
                    "postgres_backend.exec.failed",
                    {{"error", PQresultErrorMessage(raw)}}
                );
                result("");
            }
            PQclear(raw);
        } catch (...) {
            core::events::publish("postgres_backend.exec.exception", {{"sql", std::string{sql}}});
            result("");
        }
    }

    PGconn* m_conn{nullptr};
};

CONGELADO_CPP_PLUGIN(PostgresBackendPlugin)
