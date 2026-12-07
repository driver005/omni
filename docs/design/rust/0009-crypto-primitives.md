# 0009 — Cryptography primitives

Status: Implemented (`crypto`)

## Objective
One audited-by-default primitive layer used by Signal sessions, webhooks and tokens.

## Design
- AES-256-GCM `Cipher` with random 96-bit nonces and optional AAD.
- X25519 `KeyExchange`, rejecting all-zero shared secrets.
- Ed25519 `Signer`/`Verifier`.
- SHA-256 `Digest`, HMAC-SHA256 `Mac`.
- `SecretKey` and `SharedSecret` zeroize on drop and redact `Debug`.
- Random bytes via `rand`.

## Rules
- No hand-rolled constructions.
- No `unwrap` on untrusted input.
- Keys never serialize into API-facing structs; only public keys and signatures cross the
  control plane.
