#include <cassert>
#include <cstdio>

import std;
import plugin_storage_s3;

int main()
{
    using plugin::storage::s3::S3Config;
    using plugin::storage::s3::S3Signer;

    const S3Config config{
        "http://localhost:9000",
        "omni",
        "us-east-1",
        "minio",
        "minio-secret",
        true,
    };
    assert(config.valid());
    assert(config.object_path("blobs/a b") == "/omni/blobs/a%20b");
    assert(config.object_url("blobs/a") == "http://localhost:9000/omni/blobs/a");

    const S3Signer signer{config};
    const auto signed_get = signer.sign("GET", "blobs/a", {});
    assert(signed_get.method == "GET");
    assert(signed_get.url == "http://localhost:9000/omni/blobs/a");
    assert(signed_get.headers.size() == 4);
    assert(signed_get.headers[3].starts_with(
        "Authorization: AWS4-HMAC-SHA256 Credential=minio/"
    ));
    assert(signed_get.headers[3].find("SignedHeaders=host;x-amz-content-sha256;x-amz-date") !=
           std::string::npos);

    const char payload[] = "hello";
    const auto signed_put = signer.sign(
        "PUT",
        "blobs/b",
        std::span<const std::byte>{
            reinterpret_cast<const std::byte*>(payload),
            sizeof(payload) - 1,
        }
    );
    assert(signed_put.method == "PUT");
    assert(signed_put.headers[1].find("x-amz-content-sha256:") == 0);

    std::puts("s3 signer tests passed");
    return 0;
}
