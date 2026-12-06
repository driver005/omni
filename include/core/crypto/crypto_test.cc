#include <cassert>
#include <cstdio>

#include <sodium.h>

import std;
import core_crypto;

int main()
{
    const std::array<std::byte, 3> raw{
        std::byte{0x00},
        std::byte{0xab},
        std::byte{0xff},
    };
    assert(core::crypto::hex_encode(raw) == "00abff");
    const auto decoded_hex = core::crypto::hex_decode("00ABff");
    assert(decoded_hex.has_value());
    assert(decoded_hex->size() == 3);
    assert((*decoded_hex)[1] == std::byte{0xab});
    assert(!core::crypto::hex_decode("0").has_value());
    assert(!core::crypto::hex_decode("zz").has_value());

    assert(core::crypto::base64_encode(raw) == "AKv/");
    const auto decoded_b64 = core::crypto::base64_decode("AKv/");
    assert(decoded_b64.has_value());
    assert(*decoded_b64 == std::vector<std::byte>(raw.begin(), raw.end()));
    assert(!core::crypto::base64_decode("A").has_value());

    assert(
        core::crypto::sha256_hex("") ==
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert(
        core::crypto::sha256_hex("abc") ==
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    const std::string digest = core::crypto::sha256_hex("congelado");
    assert(digest.size() == 64);
    assert(digest == core::crypto::sha256_hex("congelado"));

    // RFC 4231 test case 1.
    const std::string hmac = core::crypto::hmac_sha256_hex(
        std::string(20, '\x0b'),
        "Hi There"
    );
    assert(hmac == "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
    const auto tag = core::crypto::hmac_sha256(std::string(20, '\x0b'), "Hi There");
    assert(tag.size() == 32);
    assert(core::crypto::constant_time_equal(tag, tag));
    assert(!core::crypto::constant_time_equal(
        tag,
        core::crypto::hmac_sha256("other", "Hi There")
    ));

    const auto random = core::crypto::random_bytes(32);
    assert(random.size() == 32);
    assert(core::crypto::random_bytes(0).empty());

    const auto cipher = core::crypto::Aes256Gcm::from_hex(
        "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f"
    );
    assert(cipher.has_value());
    const std::string encrypted = cipher->encrypt("hello world");
    assert(encrypted.starts_with("v1:"));
    const auto decrypted = cipher->decrypt(encrypted);
    assert(decrypted.has_value());
    assert(*decrypted == "hello world");
    const auto wrong = core::crypto::Aes256Gcm::from_hex(
        "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
    );
    assert(wrong.has_value());
    assert(!wrong->decrypt(encrypted).has_value());

    std::array<unsigned char, crypto_box_SECRETKEYBYTES> alice_secret{};
    randombytes_buf(alice_secret.data(), alice_secret.size());
    const auto alice_public = core::crypto::SealedEnvelope::public_key(alice_secret);
    const auto sealed = core::crypto::SealedEnvelope::seal(alice_public, "hello");
    assert(!sealed.empty());
    const auto opened = core::crypto::SealedEnvelope::open(
        alice_public,
        alice_secret,
        sealed
    );
    assert(opened.has_value());
    assert(*opened == "hello");

    std::array<unsigned char, crypto_sign_PUBLICKEYBYTES> sign_public{};
    core::crypto::Ed25519::SecretKey sign_secret{};
    crypto_sign_keypair(sign_public.data(), sign_secret.data());
    const auto signature = core::crypto::Ed25519::sign(sign_secret, "message");
    assert(signature.has_value());
    assert(core::crypto::Ed25519::verify(sign_public, "message", *signature));
    assert(!core::crypto::Ed25519::verify(sign_public, "other", *signature));

    const std::string token = core::crypto::BlindRsaIssuer::random_token();
    assert(!token.empty());

    std::puts("core_crypto tests passed");
    return 0;
}
