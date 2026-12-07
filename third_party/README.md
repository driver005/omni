# Reference checkouts

`temporal/` is a shallow clone of [temporalio/temporal](https://github.com/temporalio/temporal)
(MIT) used as the architecture reference for the Rust-native durable engine. Reproduce it with:

```
bash scripts/fetch-temporal.sh
```

It is not a cargo workspace member, is not built by `cargo`, and is intentionally git-ignored:
the checkout is 66 MB of Go and no part of it is linked into the product. Only the design
mapping in `docs/design/payments/0010-durable-execution.md` is kept in the repository.
