#include <sodium.h>
#include <cassert>
#include <cstdio>

import std;
import core_mailbox;
import core_database;
import interfaces;
import memory_backends;

int main()
{
    core::db::Database db = core::db::DatabaseBuilder{}
                                .use_backend(std::make_unique<core::db::InMemoryBackend>())
                                .build();
    core::mailbox::ModelQueue queue{db};
    queue.append(interfaces::mailbox::Envelope{
        .message_id = "m1",
        .model = "posts",
        .recipient_key_id = "key-1",
        .ciphertext = "sealed",
        .created_at = "0",
    });
    queue.append(interfaces::mailbox::Envelope{
        .message_id = "m2",
        .model = "posts",
        .recipient_key_id = "key-1",
        .ciphertext = "sealed2",
        .created_at = "0",
    });

    auto first = queue.claim("posts", "worker-a", 1, 30);
    assert(first.size() == 1);
    auto second = queue.claim("posts", "worker-b", 10, 30);
    assert(second.size() == 1);
    assert(second[0].envelope.message_id != first[0].envelope.message_id);
    assert(queue.ack(first[0].id, first[0].lease_token));
    assert(!queue.ack(first[0].id, first[0].lease_token));
    assert(queue.nack(second[0].id, second[0].lease_token, "retry"));

    std::array<unsigned char, crypto_box_SECRETKEYBYTES> alice_secret{};
    std::array<unsigned char, crypto_box_SECRETKEYBYTES> bob_secret{};
    randombytes_buf(alice_secret.data(), alice_secret.size());
    randombytes_buf(bob_secret.data(), bob_secret.size());
    const auto alice_public = core::mailbox::SealedEnvelope::public_key(alice_secret);
    const auto bob_public = core::mailbox::SealedEnvelope::public_key(bob_secret);
    const auto sealed = core::mailbox::SealedEnvelope::seal(alice_public, "hello");
    assert(!sealed.empty());
    const auto opened = core::mailbox::SealedEnvelope::open(
        alice_public,
        alice_secret,
        sealed
    );
    assert(opened.has_value() && *opened == "hello");
    assert(!core::mailbox::SealedEnvelope::open(bob_public, bob_secret, sealed).has_value());

    core::mailbox::ResponseInbox responses{db};
    responses.append(interfaces::mailbox::ResponseEnvelope{
        .response_id = "r1",
        .model = "posts",
        .client_key_id = "client-1",
        .ciphertext = "opaque",
        .created_at = "0",
    });
    auto inbox = responses.take("client-1", 10);
    assert(inbox.size() == 1);
    assert(responses.ack("r1"));
    assert(responses.take("client-1", 10).empty());

    core::mailbox::TokenStore tokens{db};
    assert(tokens.consume("hash-1", "posts"));
    assert(!tokens.consume("hash-1", "posts"));

    std::string received;
    core::mailbox::ModelWorkerRunner runner{
        queue,
        {{"workers", core::mailbox::ModelWorkerRunner::KeyPair{
                         .secret = alice_secret,
                         .public_key = alice_public,
                     }}},
        [&](std::string_view plaintext, const interfaces::mailbox::Envelope&)
        {
            received = std::string{plaintext};
        },
    };
    const auto worker_sealed = core::mailbox::SealedEnvelope::seal(alice_public, "worker payload");
    queue.append(interfaces::mailbox::Envelope{
        .message_id = "m3",
        .model = "workers",
        .recipient_key_id = "key-1",
        .ciphertext = std::string{
            reinterpret_cast<const char*>(worker_sealed.data()),
            worker_sealed.size(),
        },
        .created_at = "0",
    });
    assert(runner.run_once("workers", "worker-a", 10, 30) == 1);
    assert(received == "worker payload");

    core::mailbox::BlindRsaIssuer issuer{3072};
    const std::string token = core::mailbox::BlindRsaIssuer::random_token();
    const auto blinded = issuer.blind(token);
    const auto signed_blinded = issuer.sign_blinded(blinded.blinded);
    const auto signature = issuer.unblind(signed_blinded, blinded.inverse);
    assert(issuer.verify(token, signature));
    assert(!issuer.verify("wrong", signature));

    std::array<unsigned char, crypto_sign_PUBLICKEYBYTES> server_public{};
    std::array<unsigned char, crypto_sign_SECRETKEYBYTES> server_secret{};
    crypto_sign_keypair(server_public.data(), server_secret.data());
    core::mailbox::KeyDirectory directory{db, server_secret};
    directory.add_worker("posts", "worker-1", "public");
    directory.add_client("client-1", "client-public");
    assert(directory.worker_key("posts", "worker-1").has_value());
    assert(directory.client_key("client-1").has_value());
    directory.revoke_worker("worker-1");
    assert(!directory.worker_key("posts", "worker-1").has_value());

    core::mailbox::PushRegistry pushes;
    std::string pushed;
    pushes.register_client("client-1", [&](std::string_view value) { pushed = std::string{value}; });
    assert(pushes.push("client-1", "opaque"));
    assert(pushed == "opaque");
    assert(!pushes.push("missing", "opaque"));

    core::mailbox::MailboxApi api{queue, responses, tokens, issuer, directory, pushes};
    const std::string api_token = core::mailbox::BlindRsaIssuer::random_token();
    const auto api_blinded = issuer.blind(api_token);
    const auto api_signed = issuer.sign_blinded(api_blinded.blinded);
    const auto api_signature = issuer.unblind(api_signed, api_blinded.inverse);
    const bool enqueued = api.enqueue(
        interfaces::mailbox::Envelope{
            .message_id = "api-1",
            .model = "api-model",
            .recipient_key_id = "key-1",
            .ciphertext = "opaque",
            .created_at = "0",
        },
        api_token,
        api_signature
    );
    assert(enqueued);
    assert(!api.enqueue(
        interfaces::mailbox::Envelope{
            .message_id = "api-2",
            .model = "api-model",
            .recipient_key_id = "key-1",
            .ciphertext = "opaque",
            .created_at = "0",
        },
        api_token,
        api_signature
    ));
    const auto api_claimed = api.pull("api-model", "worker-a", 10, 30);
    assert(api_claimed.size() == 1);
    assert(api.ack(api_claimed[0].id, api_claimed[0].lease_token));

    api.response(interfaces::mailbox::ResponseEnvelope{
        .response_id = "api-r1",
        .model = "api-model",
        .client_key_id = "client-1",
        .ciphertext = "response",
        .created_at = "0",
    });
    assert(pushes.push("client-1", "second"));

    std::puts("core_mailbox tests passed");
    return 0;
}
