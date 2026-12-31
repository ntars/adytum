#!/usr/bin/env bash
# R5 blind-test regression assertions (92 defects: P/S/E/D waves).
# Usage: bash scripts/r5_regression.sh [path-to-adytum]
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "r5_regression: no adytum binary" >&2; exit 2; }
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fails=0
pass=0
check() { # check <id> <expected> <actual>
  local id="$1" exp="$2" got="$3"
  if [ "$exp" = "$got" ]; then
    pass=$((pass + 1))
  else
    echo "FAIL $id: expected [$exp] got [$got]" >&2
    fails=$((fails + 1))
  fi
}
ev() { "$bin" eval "$1" 2>&1; }
runfile() { "$bin" run "$1" 2>&1; }

# ---------------- P wave ----------------
out=$(ev "x=cat(1,[],1); y=cat(1,[],[1 2]); fprintf('%g %g %g\n', x, y(1), y(2));")
check P01 "1 1 2" "$out"

echo "r5_regression: $pass passed, $fails failed"
[ "$fails" -eq 0 ]
