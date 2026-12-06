// NOLINTBEGIN
#pragma once
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C"
{
#endif

#define CONGELADO_PLUGIN_ABI_VERSION 1u

#define CONGELADO_SERVICE_ROUTER_CONTEXT     100u
#define CONGELADO_SERVICE_CONTRACT_GROUP     101u
#define CONGELADO_SERVICE_CONTRACT_REGISTRY  102u
#define CONGELADO_SERVICE_LEVERAGER          103u
#define CONGELADO_SERVICE_CONFIG             104u

    typedef struct
    {
        const char* data;
        size_t size;
    } CongeladoStr;

    typedef struct
    {
        const uint8_t* data;
        size_t size;
    } CongeladoBytes;

    typedef enum
    {
        CONGELADO_VALUE_NONE = 0,
        CONGELADO_VALUE_BOOL,
        CONGELADO_VALUE_I64,
        CONGELADO_VALUE_U64,
        CONGELADO_VALUE_F64,
        CONGELADO_VALUE_STR,
        CONGELADO_VALUE_BYTES,
        CONGELADO_VALUE_HANDLE,
    } CongeladoValueTag;

    typedef struct
    {
        uint32_t tag;
        uint32_t flags;
        union
        {
            int32_t b;
            int64_t i64;
            uint64_t u64;
            double f64;
            void* ptr;
            CongeladoStr str;
            CongeladoBytes bytes;
        };
    } CongeladoValue;

    typedef struct
    {
        const CongeladoStr* entries;
        size_t count;
    } CongeladoConfig;

    typedef struct CongeladoHostVTable CongeladoHostVTable;

    struct CongeladoHostVTable
    {
        uint32_t abi_version;
        uint32_t struct_size;

        void* (*alloc)(size_t size);
        void (*free)(void* ptr);

        void (*log)(void* ctx, int32_t level, CongeladoStr message);
        void (*schedule)(void* ctx);

        int32_t (*service_call)(
            void* ctx,
            uint32_t service,
            uint32_t operation,
            const CongeladoValue* args,
            size_t arg_count,
            CongeladoValue* out
        );

        void* ctx;
    };

    typedef struct CongeladoPluginVTable CongeladoPluginVTable;

    struct CongeladoPluginVTable
    {
        uint32_t abi_version;
        uint32_t struct_size;

        CongeladoStr (*name)(void);
        CongeladoStr (*version)(void);
        uint32_t (*capabilities)(void);

        void* (*create)(const CongeladoHostVTable* host, const CongeladoConfig* config);
        void (*destroy)(void* instance);

        int32_t (*on_ready)(void* instance);
        void (*on_shutdown)(void* instance);

        int32_t (*call)(
            void* instance,
            uint32_t operation,
            const CongeladoValue* args,
            size_t arg_count,
            CongeladoValue* out
        );
    };

    /* The only exported plugin symbol. */
    const CongeladoPluginVTable* congelado_plugin_entry(uint32_t host_abi_version);

#ifdef __cplusplus
}

#define CONGELADO_CPP_PLUGIN(T)                                                                    \
    extern "C" const CongeladoPluginVTable* congelado_plugin_entry(std::uint32_t host_abi_version) \
    {                                                                                              \
        return host_abi_version == CONGELADO_PLUGIN_ABI_VERSION                                     \
                   ? plugin::CppPluginVTable<T>::entry()                                            \
                   : nullptr;                                                                      \
    }
#endif
// NOLINTEND
