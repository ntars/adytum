#!/usr/bin/env bash
# Line coverage baseline for adytum-syntax via rustc -C instrument-coverage
# plus the toolchain's llvm-profdata/llvm-cov (MB-09).
#   scripts/coverage.sh [--floor 50]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
floor=50
while [ $# -gt 0 ]; do
    case "$1" in
        --floor) floor="$2"; shift 2 ;;
        --fail-under-lines) floor="$2"; shift 2 ;;
        *) echo "coverage: unknown argument $1" >&2; exit 2 ;;
    esac
done
bin="$(dirname "$(rustc --print target-libdir)")/bin"
[ -x "$bin/llvm-cov" ] && [ -x "$bin/llvm-profdata" ] || { echo "coverage: llvm tools missing" >&2; exit 2; }
# Preferred path: cargo-llvm-cov (workspace-wide line coverage, comparable).
if cargo llvm-cov --version >/dev/null 2>&1; then
    report=$(cargo llvm-cov --workspace --summary-only 2>/dev/null | tail -1)
    echo "$report"
    pct=$(printf '%s\n' "$report" | awk 'BEGIN{FS=" "} {n=0; for(i=1;i<=NF;i++) if ($i ~ /%$/) {n++; pct[i]=$i} } END{print ""}' >/dev/null; printf '%s\n' "$report" | grep -oE '[0-9.]+%' | sed -n '3p' | tr -d '%')
    [ -n "$pct" ] || { echo "coverage: cannot parse TOTAL lines percentage" >&2; exit 1; }
    echo "coverage: workspace line coverage ${pct}% (floor ${floor}%)"
    python3 -c "import sys; sys.exit(0 if float('${pct}') >= float('${floor}') else 1)"
    exit $?
fi

covdir="$root/target/coverage"
rm -rf "$covdir" && mkdir -p "$covdir"
export RUSTFLAGS="-C instrument-coverage"
export LLVM_PROFILE_FILE="$covdir/%p-%m.profraw"
# Whole-workspace coverage when COVERAGE_CRATE is unset or "workspace";
# a single crate can be selected with COVERAGE_CRATE=<name>.
crate="${COVERAGE_CRATE:-workspace}"
if [ "$crate" = "workspace" ]; then
    cargo test -q --workspace >/dev/null 2>&1 || true
    objs=$(cargo test --workspace --no-run --message-format=json 2>/dev/null | python3 -c '
import json,sys
for line in sys.stdin:
    try: m=json.loads(line)
    except Exception: continue
    if m.get("executable"): print(m["executable"])
')
else
    cargo test -q -p "$crate" >/dev/null 2>&1 || true
    objs=$(cargo test -p "$crate" --no-run --message-format=json 2>/dev/null | python3 -c '
import json,sys
for line in sys.stdin:
    try: m=json.loads(line)
    except Exception: continue
    if m.get("executable"): print(m["executable"])
')
fi
[ -n "$objs" ] || { echo "coverage: no test executables" >&2; exit 1; }
"$bin/llvm-profdata" merge -sparse "$covdir"/*.profraw -o "$covdir/merged.profdata"
args=""
for o in $objs; do args="$args -object $o"; done
report=$("$bin/llvm-cov" report -summary-only -instr-profile="$covdir/merged.profdata" $args 2>/dev/null)
echo "$report"
pct=$(printf '%s\n' "$report" | awk '/^TOTAL/ {for(i=1;i<=NF;i++) if ($i ~ /%$/) {print $i; exit}}' | tr -d '%')
[ -n "$pct" ] || { echo "coverage: cannot parse TOTAL" >&2; exit 1; }
echo "coverage: ${crate} line coverage ${pct}% (floor ${floor}%)"
python3 -c "import sys; sys.exit(0 if float('$pct') >= float('$floor') else 1)"
