# Rust workspace entry points.

CARGO ?= cargo
TARGETS ?= --workspace

.PHONY: all build release test fmt check style lint generate smoke e2e ci clean help

all: build

## build: compile the workspace
build:
	$(CARGO) build $(TARGETS)

## release: optimized build
release:
	$(CARGO) build --release $(TARGETS)

## test: run all workspace tests
test:
	$(CARGO) test $(TARGETS)

## fmt: format in place
fmt:
	$(CARGO) fmt --all

## check: formatting + style + clippy + tests
check:
	./scripts/rust-ci.sh

## style: enforce one-type-per-file, one impl, no free functions
style:
	$(CARGO) xtask check-style crates apps plugins

## lint: formatting check + style + clippy
lint:
	$(CARGO) fmt --all --check
	$(CARGO) xtask check-style crates apps plugins
	$(CARGO) clippy --workspace --all-targets -- -D warnings

## generate: regenerate REST artifacts from migrations
generate:
	$(CARGO) xtask generate

## smoke / e2e: server + workers + client (needs APP_DATABASE_URL)
smoke e2e:
	bash tests/smoke.sh

## payments-e2e: routing + Stripe worker + payment client
payments-e2e:
	bash tests/payments_e2e.sh

## ci: full gate including smoke when APP_DATABASE_URL is set
ci:
	./scripts/rust-ci.sh

## clean: drop build artifacts
clean:
	$(CARGO) clean

## help: show this list
help:
	@grep -E '^## ' $(MAKEFILE_LIST)
