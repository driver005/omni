#!/usr/bin/env bash
# Builds static/app.css with the pinned Tailwind CSS standalone CLI.
# The binary is cached under tools/ and not committed; the compiled CSS is committed
# and embedded in the Rust binary, so `cargo run` needs no Node or network.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION="v4.3.5"
BIN="${TAILWIND_BIN:-tools/tailwindcss-$VERSION}"
if [ ! -x "$BIN" ]; then
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) ASSET=tailwindcss-linux-x64 ;;
    Linux-aarch64) ASSET=tailwindcss-linux-arm64 ;;
    Darwin-arm64) ASSET=tailwindcss-macos-arm64 ;;
    Darwin-x86_64) ASSET=tailwindcss-macos-x64 ;;
    *) echo "unsupported platform; set TAILWIND_BIN" >&2; exit 1 ;;
  esac
  mkdir -p tools
  curl -sL -o "$BIN" "https://github.com/tailwindlabs/tailwindcss/releases/download/$VERSION/$ASSET"
  chmod +x "$BIN"
fi
"$BIN" -i static/input.css -o static/app.css --minify
