# 0002 — Transport and routing backends

Status: Implemented

## Objective
Serve HTTP/2 over TLS with hyper, while keeping route definition independent of the HTTP
framework so the same table can be mounted on several backends.

## Background
The C++ tree owns 36k lines of socket, TLS, HPACK, HTTP/2 and QUIC code. Rust replaces all
of it with tokio, hyper, rustls and h2.

## Goals
- One `RouteTable` produced by `routing::RouteTableBuilder`.
- Three interchangeable backends: `TrieBackend`, `AxumBackend`, `HyperServiceBackend`.
- TLS is HTTP/2-only with ALPN `h2`; plaintext stays available for local development.
- Body limits enforced before handlers.

## Non-goals
- kTLS, io_uring zero-copy, QUIC. The custom engine is deleted, not ported.
- HTTP/3.

## Design
`routing` owns `Method`, `Route`, `Handler`, `RequestContext`, `Router`, `RouteTableBuilder`.
`transport` owns `TlsConfig`, `ServerConfig`, `HttpServer`, `ServerHandle`.
Handlers receive a buffered `http::Request<Bytes>` and return `Response<Bytes>` or an
`AppError`, which the backend renders as `{"error":{"code","message"}}`.

## Alternatives
- Axum-only: rejected, the product requires pluggable backends.
- Actix: rejected, hyper keeps one reactor stack.

## Cross-cutting
- Request bodies are bounded by `ServerConfig::max_body_bytes`; oversized requests get 413.
- Graceful shutdown cancels the accept loop and drains live connections.
- Path parameters and the principal header arrive through `RequestContext` extensions.

## Metrics
- Same route table served identically by all three backends (covered by tests).
- 100 KiB body round-trip.
