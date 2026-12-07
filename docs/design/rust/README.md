# Rust port — design docs

Google-style design documents for the Rust port. One document per subsystem, written or
updated before the code lands. Template: Objective, Background, Goals, Non-goals, Design,
Alternatives, Cross-cutting concerns, Migration and rollout, Metrics, Open questions.

| Doc | Subject | Owner |
|---|---|---|
| 0001 | Workspace, crate graph, code style | foundation |
| 0002 | Transport and routing backends | transport |
| 0003 | Encrypted relay | relay |
| 0004 | Signal sessions and prekeys | crypto |
| 0005 | Blind orchestrator DAG | orchestrator |
| 0006 | Workers and database ownership | worker |
| 0007 | Webhook results | relay |
| 0008 | Plugin ABI and generator plugins | generators |
| 0009 | Cryptography primitives | crypto |
| 0010 | Cache, scheduler, storage, events | foundation |
| 0011 | Migrations and control schema | storage |
| 0012 | Generated REST pipeline and cutover | generators |

Invariants every doc must restate:

- The server never holds a private key and never decrypts a payload.
- Payload columns are ciphertext; only routing metadata and `ControlToken` are plaintext.
- Workers own the application database; the server owns orchestration metadata only.
