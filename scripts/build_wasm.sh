#!/usr/bin/env bash
# Builds the WASM REPL glue for examples/wasm/index.html.
# Requires: rustup target add wasm32-unknown-unknown
#           cargo install wasm-bindgen-cli --version 0.2.130
#
# Builds the release profile by default and enforces the size gate:
#   uncompressed <= 3,000,000 bytes and gzip <= 1,000,000 bytes.
# Pass `--debug` for a local debug build (the size gate is skipped).
set -euo pipefail
cd "$(dirname "$0")/.."

profile=release
build_flags=(--release)
for arg in "$@"; do
  case "$arg" in
    --debug)
      profile=debug
      build_flags=()
      ;;
  esac
done

cargo build -p adytum-wasm --target wasm32-unknown-unknown "${build_flags[@]}"
wasm-bindgen --target web --out-dir examples/wasm/pkg \
  "target/wasm32-unknown-unknown/$profile/adytum_wasm.wasm"

wasm="examples/wasm/pkg/adytum_wasm_bg.wasm"
size=$(wc -c < "$wasm" | tr -d ' ')
gzip_size=$(gzip -c "$wasm" | wc -c | tr -d ' ')
echo "Wrote examples/wasm/pkg ($profile): $size bytes ($gzip_size gzip)"
echo "(open examples/wasm/index.html via a local web server)."

if [ "$profile" = "release" ]; then
  limit_raw=3000000
  limit_gz=1000000
  if [ "$size" -gt "$limit_raw" ] || [ "$gzip_size" -gt "$limit_gz" ]; then
    echo "build_wasm: size gate FAILED: $size > $limit_raw or $gzip_size > $limit_gz" >&2
    exit 1
  fi
  echo "build_wasm: size gate ok (>$((limit_raw - size)) bytes raw, $((limit_gz - gzip_size)) gzip spare)"
fi
