load("//bazel:build_defs.bzl", "congelado_cc_test", "congelado_module_library")

# Crypto primitives shared by behavior, mailbox and plugins. This module wraps
# OpenSSL and libsodium only; it must not depend on database, serde, behavior or
# mailbox code.
congelado_module_library(
    name = "core_crypto",
    primary_interface = "base.cppm",
    partitions = [
        "bytes.cppm",
        "random.cppm",
        "hash.cppm",
        "hmac.cppm",
        "aes_gcm.cppm",
        "sealed_box.cppm",
        "ed25519.cppm",
        "blind_rsa.cppm",
    ],
    deps = [
        "@libsodium//:libsodium",
        "@openssl//:crypto",
    ],
    visibility = ["//visibility:public"],
)

congelado_cc_test(
    name = "crypto",
    srcs = ["crypto_test.cc"],
    deps = [":core_crypto"],
)
