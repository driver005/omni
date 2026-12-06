load("//bazel:build_defs.bzl", "congelado_module_library")

# HTTP Message Signatures (RFC 9421) via the shared core_crypto HMAC — no
# hand-written crypto.
congelado_module_library(
    name = "plugin_notify_activitypub",
    primary_interface = "base.cppm",
    partitions = [
        "activity_type.cppm",
        "actor.cppm",
        "activity.cppm",
        "inbox.cppm",
        "outbox.cppm",
        "http_signature.cppm",
        "runtime.cppm",
        "activitypub.cppm",
        "builder.cppm",
        "notifier.cppm",
    ],
    deps = [
        "//include/core/crypto:core_crypto",
        "//include/interfaces:interfaces",
        "@openssl//:crypto",
    ],
    visibility = ["//visibility:public"],
)
