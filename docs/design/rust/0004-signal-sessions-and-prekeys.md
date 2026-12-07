# 0004 — Signal sessions and prekeys

Status: Implemented (`crypto`, `signal`)

## Objective
End-to-end encryption between client and worker with X3DH key agreement and a Double
Ratchet, so the control plane only moves ciphertext.

## Goals
- X3DH initiator/responder secrets over DH1..DH4 with the specification prefix.
- Double Ratchet with DH ratchet steps, skipped-key handling and a bounded skipped set.
- Public prekey bundles only: `contracts::PreKeyBundle` carries no private material.
- Encrypted session persistence: `EncryptedSessionStore` seals stored sessions with AES-GCM.
- Single-use one-time prekeys.

## Non-goals
- Header encryption.
- Group messaging.
- Wire compatibility with libsignal (AGPL, incompatible with this license).

## Design
`IdentityKeyPair` holds X25519 identity plus Ed25519 signing. `SignedPreKey` is signed by the
identity; `PreKeyBundleBuilder` verifies before emitting. `X3dh` derives a 32-byte root key.
`Session` stores root key, local/remote ratchet keys, sending/receiving chain keys, counters
and skipped keys; envelopes are versioned base64 JSON with the header as AEAD associated data.

## Alternatives
- `libsignal` — rejected: AGPL.
- Symmetric chain only — rejected: no post-compromise security.

## Security notes
- Nonces are random per message; counters and ratchet keys are authenticated metadata.
- Skipped-key eviction is oldest-first; flooding new chains can evict old keys but never
  produces a false decrypt.
- `StoredSession` is serde-plaintext by design; persistence must use
  `EncryptedSessionStore`.
