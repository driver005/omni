export module mailbox:envelope;

import core_crypto;

export namespace mailbox {

/** @brief Mailbox-facing alias for the shared sealed-box envelope. */
using SealedEnvelope = core::crypto::SealedEnvelope;

} // namespace mailbox
