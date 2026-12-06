module;

#include <openssl/rand.h>

export module core_crypto:random;

import std;

export namespace core::crypto {

/** @brief Fills `out` from OpenSSL's CSPRNG; returns false on failure. */
[[nodiscard]] inline bool fill_random(std::span<std::byte> out) noexcept
{
    if (out.empty()) {
        return true;
    }
    if (out.size() > static_cast<std::size_t>(std::numeric_limits<int>::max())) {
        return false;
    }
    return RAND_bytes(
               reinterpret_cast<unsigned char*>(out.data()),
               static_cast<int>(out.size())
           ) == 1;
}

/** @brief Fills an unsigned-byte buffer from OpenSSL's CSPRNG. */
[[nodiscard]] inline bool fill_random(std::span<unsigned char> out) noexcept
{
    return fill_random(std::span<std::byte>{
        reinterpret_cast<std::byte*>(out.data()),
        out.size(),
    });
}

/** @brief Returns `size` secure random bytes. Empty on RNG failure. */
[[nodiscard]] inline std::vector<std::byte> random_bytes(std::size_t size)
{
    std::vector<std::byte> out(size);
    if (!fill_random(out)) {
        return {};
    }
    return out;
}

} // namespace core::crypto
