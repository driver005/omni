load("//bazel:build_defs.bzl", "congelado_module_library")

# io_base_engine: socket (sonic) + flow + zero-copy engine pieces.
congelado_module_library(
    name = "io_base_engine",
    primary_interface = "engine.cppm",
    partitions = [
        "sonic/socket.cppm",
        "sonic/consts.cppm",
        "sonic/posix.cppm",
        "flow/flow.cppm",
        "flow/sender/sender.cppm",
        "flow/sender/async.cppm",
        "flow/sender/sync.cppm",
        "flow/receiver/reveiver.cppm",
        "flow/receiver/async.cppm",
        "flow/receiver/sync.cppm",
        "flow/socket/socket.cppm",
        "flow/socket/sync.cppm",
        "types.cppm",
        "slab_pool.cppm",
        "connection_window.cppm",
        "backend.cppm",
        "zero_copy_connection.cppm",
    ],
    deps = [
        "//include/core/contracts:core_contract",
        "//include/core/events:core_events",
        "//include/core/logger:core_logger",
        "//include/interfaces:interfaces",
        "//include/io/base/leverage:io_base_leverage",
        "//include/io/error:io_error",
        "//include/shared:shared",
        "//include/utils:utils_errno_translator",
        "//include/utils/buffering:utils_buffering",
        "//include/utils/hashmap:hashmap",
    ],
    visibility = ["//visibility:public"],
)
