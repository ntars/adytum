#!/usr/bin/env bash
# Builds the WASM REPL glue for examples/wasm/index.html.
# Requires: rustup target add wasm32-unknown-unknown
#           cargo install wasm-bindgen-cli --version 0.2.130
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -p adytum-wasm --target wasm32-unknown-unknown "${@:-}"
wasm-bindgen --target web --out-dir examples/wasm/pkg \
  target/wasm32-unknown-unknown/debug/adytum_wasm.wasm
echo "Wrote examples/wasm/pkg (open examples/wasm/index.html via a local web server)."
