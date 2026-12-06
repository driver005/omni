load("//bazel:build_defs.bzl", "congelado_module_library")

# plugin_auth: Argon2id password hashing + JWT + sessions + RBAC.
# libsodium (BCR) supplies the crypto primitives — no hand-written crypto.
congelado_module_library(
    name = "plugin_auth",
    primary_interface = "base.cppm",
    partitions = [
        "status.cppm",
        "password_hash.cppm",
        "password_hasher.cppm",
        "token.cppm",
        "jwt_signer.cppm",
        "session_store.cppm",
        "permission.cppm",
        "role.cppm",
        "rbac.cppm",
        "api_key.cppm",
        "api_key_policy.cppm",
        "runtime.cppm",
        "auth.cppm",
        "builder.cppm",
        "ghost.cppm",
    ],
    deps = [
        "//include/core/crypto:core_crypto",
        "//include/interfaces:interfaces",
        "@libsodium//:libsodium",
    ],
    visibility = ["//visibility:public"],
)
