load("//bazel:build_defs.bzl", "congelado_module_library")

# io_base_compressions: shared HPACK/QPACK primitives, both header codecs, and byte codecs.

congelado_module_library(
    name = "io_base_compressions",
    primary_interface = "compressions.cppm",
    partitions = [
        "shared/shared.cppm",
        "shared/consts.cppm",
        "shared/types.cppm",
        "shared/table.cppm",
        "shared/atom.cppm",
        "shared/lowlevel.cppm",
        "shared/huffman.cppm",
        "byte_codec.cppm",
        "hpack/hpack.cppm",
        "hpack/consts.cppm",
        "hpack/types.cppm",
        "hpack/table.cppm",
        "qpack/qpack.cppm",
        "qpack/types.cppm",
        "qpack/table.cppm",
    ],
    deps = [
        "//include/interfaces:interfaces",
        "//include/core/error:core_error",
        "//include/io/shared:io_shared",
        "//include/shared:shared",
        "//include/utils/codec:utils_codec",
        "//include/utils/hashmap:hashmap",
    ],
    visibility = ["//visibility:public"],
)
