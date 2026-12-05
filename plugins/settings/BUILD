load("//bazel:build_defs.bzl", "congelado_module_library")

congelado_module_library(
    name = "plugin_settings",
    primary_interface = "base.cppm",
    partitions = [
        "setting_value.cppm",
        "setting_key.cppm",
        "validator.cppm",
        "map.cppm",
        "runtime.cppm",
        "settings.cppm",
        "builder.cppm",
    ],
    visibility = ["//visibility:public"],
)
