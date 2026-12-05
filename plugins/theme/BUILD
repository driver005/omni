load("//bazel:build_defs.bzl", "congelado_module_library")

congelado_module_library(
    name = "plugin_theme",
    primary_interface = "base.cppm",
    partitions = [
        "manifest.cppm",
        "package.cppm",
        "validator.cppm",
        "runtime.cppm",
        "theme.cppm",
        "builder.cppm",
    ],
    visibility = ["//visibility:public"],
)
