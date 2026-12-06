load("//bazel:build_defs.bzl", "congelado_module_library")

# `interfaces` spans 2 dirs (interfaces/, io/), all partitions of one flat module.

congelado_module_library(
    name = "interfaces",
    primary_interface = "interfaces.cppm",
    partitions = [
        "cache.cppm",
        "client.cppm",
        "consts.cppm",
        "cron.cppm",
        "database.cppm",
        "events.cppm",
        "logger.cppm",
        "otel.cppm",
        "payload_storage.cppm",
        "notify.cppm",
        "auth.cppm",
        "permission.cppm",
        "mailbox.cppm",
        "protocol.cppm",
        "search.cppm",
        "serde.cppm",
        "worker.cppm",
        "worker_orchestrator.cppm",
        "workflow_orchestrator.cppm",
        "io/dispatch.cppm",
        "io/header.cppm",
        "io/io.cppm",
        "io/request.cppm",
        "io/response.cppm",
        "io/response_sink.cppm",
        "io/types.cppm",
    ],
    deps = [
        "//include/shared:shared",
        "//include/utils/buffering:utils_buffering",
        "//include/utils:utils_encode",
        "@reflect_cpp//:reflect-cpp",  # interfaces/serde.cppm: #include <rfl/Generic.hpp>
    ],
    visibility = ["//visibility:public"],
)
