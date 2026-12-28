#!/usr/bin/env bash
# Builds the release CLI twice and compares the binary sha256 (MB-09).
# Usage: bash scripts/reproducible.sh [--out docs/reproducible.md]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
out=""
while [ $# -gt 0 ]; do
    case "$1" in
        --out) out="$2"; shift 2 ;;
        *) echo "reproducible: unknown argument $1" >&2; exit 2 ;;
    esac
done
hash_file() { shasum -a 256 "$1" 2>/dev/null | awk '{print $1}' || sha256sum "$1" | awk '{print $1}'; }
rustc_version="$(rustc --version 2>/dev/null || echo unknown)"
cargo build --release --locked -p adytum-cli >/dev/null
h1="$(hash_file target/release/adytum)"
touch crates/adytum-cli/src/main.rs
cargo build --release --locked -p adytum-cli >/dev/null
h2="$(hash_file target/release/adytum)"
status="identical"
[ "$h1" = "$h2" ] || status="different"
report="# Reproducible build check

- rustc: $rustc_version
- first build sha256:  \`$h1\`
- second build sha256: \`$h2\`
- result: **$status**

Check: \`bash scripts/reproducible.sh\` rebuilds \`adytum\` twice from the same
\`--locked\` inputs and compares the binary hashes.
"
if [ -n "$out" ]; then
    printf '%s' "$report" > "$out"
    echo "wrote $out ($status)"
else
    printf '%s' "$report"
fi
[ "$status" = "identical" ]
