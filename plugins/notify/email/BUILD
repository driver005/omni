load("//bazel:build_defs.bzl", "congelado_module_library")

congelado_module_library(
    name = "plugin_notify_email",
    primary_interface = "base.cppm",
    partitions = [
        "address.cppm",
        "message.cppm",
        "template_engine.cppm",
        "provider.cppm",
        "runtime.cppm",
        "email.cppm",
        "builder.cppm",
        "notifier.cppm",
    ],
    deps = ["//include/interfaces:interfaces"],
    visibility = ["//visibility:public"],
)
