module;

#define CONGELADO_GUEST
#include <congelado/c_plugin.h>
#include <hiredis/hiredis.h>

export module redis_backend_c_plugin;

import plugin_cpp;
import interfaces;
import shared;
import core_logger;
import core_events;
import std;
#ifdef CONGELADO_TEST
import boost.ut;
#endif

/**
 * @brief Cache-only Redis backend for the core cache abstraction.
 *
 * Implements `interfaces::ICache` over one blocking hiredis connection and
 * advertises `CONGELADO_CAP_CACHE`, so the host's `cache_get` dispatch can hand
 * this instance to `connector::Connector::set_cache()`. All commands are
 * binary-safe via hiredis `%b`, so JSON blobs round-trip intact.
 *
 * A failed connect leaves `m_ctx` null and every call degrades to an empty
 * result, matching the optional-infra behaviour of the existing redis plugin.
 */
class RedisBackendPlugin final :
    public plugin::CppPlugin,
    public interfaces::ICache
{
public:
    static std::string_view plugin_name() { return "redis_backend"; }
    static std::string_view plugin_version() { return "0.1.0"; }
    static std::uint32_t plugin_capabilities() { return 1024; }
    std::string_view name() const override { return plugin_name(); }
    std::string_view version() const override { return plugin_version(); }

    void configure(const CongeladoConfig* cfg) override
    /** @brief Reads connection params, builds the prefix and connects. */
    {
        const auto params = connection_params(cfg);
        m_key_prefix = params.key_prefix;
        m_ctx = redisConnect(params.host.c_str(), params.port);
        if (m_ctx == nullptr || m_ctx->err != 0) {
            const std::string message =
                std::format("redis_backend: connect failed: {}",
                            m_ctx != nullptr ? m_ctx->errstr : "allocation failure");
            core::logger::warning("redis_backend", "{}", message);
            core::events::publish("redis_backend.connection.failed", {{"host", params.host}});
            if (m_ctx != nullptr) {
                redisFree(m_ctx);
                m_ctx = nullptr;
            }
            return;
        }
        if (!params.password.empty()) {
            auto* reply = static_cast<redisReply*>(
                redisCommand(m_ctx, "AUTH %b", params.password.data(), params.password.size())
            );
            const bool authenticated = reply != nullptr && reply->type != REDIS_REPLY_ERROR;
            if (reply != nullptr) {
                freeReplyObject(reply);
            }
            if (!authenticated) {
                core::logger::warning("redis_backend", "AUTH failed");
                redisFree(m_ctx);
                m_ctx = nullptr;
                return;
            }
        }
        if (params.db != 0) {
            auto* reply = static_cast<redisReply*>(redisCommand(m_ctx, "SELECT %d", params.db));
            if (reply != nullptr) {
                freeReplyObject(reply);
            }
        }
        core::logger::debug("redis_backend", "connected to {}:{}", params.host, params.port);
        core::events::publish("redis_backend.connection.established", {{"host", params.host}});
    }

    void on_shutdown() override
    {
        if (m_ctx != nullptr) {
            redisFree(m_ctx);
            m_ctx = nullptr;
        }
    }

    /** @brief Capability hook: exposes this instance as `interfaces::ICache*`. */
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
        out->ptr = static_cast<interfaces::ICache*>(this);
        return 0;
    }

    [[nodiscard]] std::string_view backend_name() const noexcept override
    {
        return "redis";
    }

    void get(std::string_view key, shared::QueryReadFn&& result) noexcept override
    {
        if (m_ctx == nullptr) {
            result("");
            return;
        }
        const std::string full = full_key(key);
        auto* reply = static_cast<redisReply*>(
            redisCommand(m_ctx, "GET %b", full.data(), full.size())
        );
        if (reply != nullptr && reply->type == REDIS_REPLY_STRING) {
            result(std::string_view{reply->str, static_cast<std::size_t>(reply->len)});
        } else {
            result("");
        }
        if (reply != nullptr) {
            freeReplyObject(reply);
        }
    }

    void set(std::string_view key, std::string_view value, shared::QueryReadFn&& result) noexcept override
    {
        if (m_ctx == nullptr) {
            result("");
            return;
        }
        const std::string full = full_key(key);
        auto* reply = static_cast<redisReply*>(redisCommand(
            m_ctx,
            "SET %b %b",
            full.data(),
            full.size(),
            value.data(),
            value.size()
        ));
        const bool ok = reply != nullptr && reply->type == REDIS_REPLY_STATUS;
        if (reply != nullptr) {
            freeReplyObject(reply);
        }
        result(ok ? "ok" : "");
    }

    void remove(std::string_view key, shared::QueryReadFn&& result) noexcept override
    {
        if (m_ctx == nullptr) {
            result("");
            return;
        }
        const std::string full = full_key(key);
        auto* reply = static_cast<redisReply*>(
            redisCommand(m_ctx, "DEL %b", full.data(), full.size())
        );
        const bool ok = reply != nullptr && reply->type == REDIS_REPLY_INTEGER;
        if (reply != nullptr) {
            freeReplyObject(reply);
        }
        result(ok ? "ok" : "");
    }

private:
    struct ConnectionParams
    {
        std::string host{"localhost"};
        int port{6379};
        std::string password{};
        int db{0};
        std::string key_prefix{"congelado:"};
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
            if (key == "host") {
                params.host = value;
            } else if (key == "port") {
                try { params.port = std::stoi(value); } catch (...) {}
            } else if (key == "password") {
                params.password = value;
            } else if (key == "db") {
                try { params.db = std::stoi(value); } catch (...) {}
            } else if (key == "key_prefix") {
                params.key_prefix = value;
            }
        }
        return params;
    }

    [[nodiscard]] std::string full_key(std::string_view key) const noexcept
    {
        return m_key_prefix + std::string{key};
    }

    redisContext* m_ctx{nullptr};
    std::string m_key_prefix{"congelado:"};
};

CONGELADO_CPP_PLUGIN(RedisBackendPlugin)
