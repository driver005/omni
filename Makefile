# Bazel-backed developer entry points.
#
# Override the target pattern with `make build TARGETS=//include/...` or the
# Bazel binary with `make BAZEL=bazelisk`. Configs come from .bazelrc.

BAZEL   ?= bazel
TARGET  ?= //include/io/base/leverage:io_base_leverage_ring_test
TARGETS ?= //...
FMT     ?= clang-format
FMT_DIRS = include bazel
LINT_DIRS = $(FMT_DIRS)

.PHONY: all build dev test prod release clean run query deps status fmt format lint help core fresh visual-install visual-dev visual-e2e

all: build

## build: build every target (default config)
build:
	$(BAZEL) build $(TARGETS)

## dev: build with debug symbols and no stripping (--config=debug)
dev:
	$(BAZEL) build --config=debug $(TARGETS)

## test: run all Bazel test targets
test:
	$(BAZEL) test $(TARGETS)

## prod / release: optimized build (--config=prod)
prod release:
	$(BAZEL) build --config=prod $(TARGETS)

## run: run a single binary target, e.g. make run TARGET=//include/io/base/leverage:io_base_leverage_ring_test
run:
	$(BAZEL) run $(TARGET)

## core: build just the new core module libraries (no third-party repos needed)
core:
	$(BAZEL) build //include/core/database:core_database //include/core/cache:core_cache

## query: list all targets; override with PATTERN
query:
	$(BAZEL) query '$(if $(PATTERN),$(PATTERN),"$(TARGETS)")'

## deps: show the dependency graph for a target, e.g. make deps TARGET=//include/core/cache:core_cache
deps:
	$(BAZEL) query 'deps($(TARGET))' --output=tree

## status: Bazel workspace info
status:
	$(BAZEL) info

## clean / fresh: drop the Bazel output tree
clean fresh:
	$(BAZEL) clean

## fmt / format: format C++ sources and Starlark files in place
fmt format:
	@find $(FMT_DIRS) -type f \( -name '*.cppm' -o -name '*.cc' -o -name '*.cpp' -o -name '*.h' \) \
		-not -path '*/build/*' -print0 | xargs -0 -r $(FMT) -i

## lint: verify formatting without modifying files
lint:
	@find $(LINT_DIRS) -type f \( -name '*.cppm' -o -name '*.cc' -o -name '*.cpp' -o -name '*.h' \) \
		-not -path '*/build/*' -print0 | xargs -0 -r $(FMT) --dry-run -Werror

## openapi: removed with include/app; the route metadata source no longer exists

## visual-install / visual-dev: Ghost frontend workspace copied into visual/
visual-install:
	cd visual && corepack pnpm install

visual-dev:
	cd visual && corepack pnpm dev

## visual-e2e: Playwright browser tests for the SDK/theme integration
visual-e2e:
	cd visual && corepack pnpm exec playwright test --config playwright.e2e.config.ts

## help: show this list
help:
	@grep -E '^## ' $(MAKEFILE_LIST) | sed 's/^## //'
