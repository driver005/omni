# 0010 — Cache, scheduler, storage, events

Status: Deferred (skeletons present)

## Objective
Port the C++ cache, cron, object storage and event bus modules behind the same ports.

## Planned crates
- `cache`: moka-backed in-process cache, Redis plugin for shared leases and hot metadata.
- `scheduler`: cron expressions for lease sweeps, prekey rotation and outbox draining.
- `storage`: `object_store` backed blobs, S3 plugin.
- `events`: broadcast bus plus outbox adapters.

## Constraints
- Cache values may include ciphertext only; no plaintext payload caching.
- The scheduler may call reconcile and requeue, never decrypt.
- Storage keys are opaque and content-addressed.

## Deferred
All four crates are empty skeletons in this revision; the orchestrator, relay and webhooks
are the implemented control plane.
