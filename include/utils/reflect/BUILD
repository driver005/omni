load("//bazel:build_defs.bzl", "congelado_module_library")

# Shared compile-time reflection primitives used by the typed core facades.

congelado_module_library(
    name = "utils_reflect",
    primary_interface = "base.cppm",
    partitions = [
        "string_literal.cppm",
        "member_pointer_traits.cppm",
    ],
    visibility = ["//visibility:public"],
)
