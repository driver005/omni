module;

export module behavior:encryption;

import std;
import core_crypto;
import core_database;
import core_serde;
import :model;
import :rest_types;

export namespace behavior {

/** @brief Behavior-facing alias for the shared AES-256-GCM primitive. */
using Aes256Gcm = core::crypto::Aes256Gcm;

/** @brief Applies a FieldCipherOptions to the string fields of one model. */
template<class T>
class FieldCipher
{
public:
    FieldCipher(const RestModel<T>& model, const FieldCipherOptions& options) :
        m_model{&model},
        m_options{&options}
    {
    }

    void encrypt(T& row) const
    {
        if (m_options->enabled()) {
            apply(row, m_options->encrypt);
        }
    }

    void decrypt(T& row) const
    {
        if (m_options->enabled()) {
            apply(row, m_options->decrypt);
        }
    }

private:
    void apply(T& row, const std::function<std::string(std::string_view)>& transform) const
    {
        for (const std::string& field: m_options->fields) {
            (void)m_model->with_field(
                field,
                [&](auto descriptor)
                {
                    using Descriptor = decltype(descriptor);
                    const auto& value = serde::field_value<Descriptor>(row);
                    using V = std::remove_cvref_t<decltype(value)>;
                    if constexpr (std::same_as<V, std::string>) {
                        if (!value.empty()) {
                            serde::set_field_value<Descriptor>(row, transform(value));
                        }
                    }
                }
            );
        }
    }

    const RestModel<T>* m_model{nullptr};
    const FieldCipherOptions* m_options{nullptr};
};

} // namespace behavior
