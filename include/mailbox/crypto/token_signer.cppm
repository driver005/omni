export module mailbox:token_signer;

import core_crypto;

export namespace mailbox {

/** @brief Mailbox-facing alias for the shared blind RSA issuer. */
using BlindRsaIssuer = core::crypto::BlindRsaIssuer;

} // namespace mailbox
