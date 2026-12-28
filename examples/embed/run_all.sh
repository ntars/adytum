#!/usr/bin/env bash
# Builds libadytum and runs the C / Python / Rust embedding examples.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"
cargo build -q --release -p adytum-capi
lib="target/release/libadytum.dylib"
[ -f "$lib" ] || lib="target/release/libadytum.so"
cc examples/embed/c/demo.c -Iinclude -Ltarget/release -ladytum -o target/embed_c_demo -Wl,-rpath,"$PWD/target/release"
./target/embed_c_demo
python3 examples/embed/python/embed.py "$lib"
rustc --edition 2021 examples/embed/rust/embed.rs -L target/release -l adytum -o target/embed_rust_demo
DYLD_LIBRARY_PATH="$PWD/target/release" LD_LIBRARY_PATH="$PWD/target/release" ./target/embed_rust_demo
echo "embed examples: ok"
