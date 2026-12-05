load("//bazel:build_defs.bzl", "congelado_module_library")

# helper.cppm is a real partition, imported by stream.cppm but never re-exported by http2.cppm.

congelado_module_library(
    name = "io_layer_http2",
    primary_interface = "http2.cppm",
    partitions = [
        "consts.cppm",
        "executor.cppm",
        "extension.cppm",
        "flow.cppm",
        "frame.cppm",
        "handshake.cppm",
        "helper.cppm",
        "plugin.cppm",
        "req.cppm",
        "res.cppm",
        "session.cppm",
        "settings.cppm",
        "stream.cppm",
    ],
    deps = [
        "//include/shared:shared",
        "//include/core/logger:core_logger",
        "//include/utils/buffering:utils_buffering",
        "//include/io/layer/http2:io_layer_shared",
        "//include/interfaces:interfaces",
        "//include/core/events:core_events",
        "//include/core/contracts:core_contract",
        "//include/core/error:core_error",
        "//include/utils/codec:utils_codec",
        "//include/core/config:core_config",
        "//include/core/router:core_router",
        "//include/io/base/engine:io_base_engine",
        "//include/io/base/leverage:io_base_leverage",
        "//include/utils/hashmap:hashmap",
        "//include/io/base/compressions:io_base_compressions",
        "//include/utils:utils_encode",
    ],
    visibility = ["//visibility:public"],
)

# Moved from layer/shared: HTTP/2 frame types and the ping tracker.
congelado_module_library(
    name = "io_layer_shared",
    primary_interface = "shared.cppm",
    partitions = [
        "shared_types.cppm",
        "shared_ping.cppm",
    ],
    visibility = ["//visibility:public"],
)
