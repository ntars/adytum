#!/usr/bin/env bash
# §1.4 memory/timeout pressure probe: bounded workloads under mem_guard.py.
#
# Usage: bash scripts/memory_pressure_probe.sh [--bin <path-to-adytum>]
# Every command is guarded by `mem_guard.py --limit-mb 1024 --timeout 30`
# (plus a 30 s shell timeout); 4 commands x <=30 s keeps total <=120 s.
# Any RSS >1024 MB, timeout, unexpected failure or residual adytum process
# fails the probe with a non-zero exit code.
set -u

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1
guard="$root/scripts/mem_guard.py"
bin=""
while [ $# -gt 0 ]; do
    case "$1" in
        --bin) bin="${2:-}"; shift 2 ;;
        -h|--help) sed -n '2,7p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "memory_pressure_probe: unknown argument: $1" >&2; exit 2 ;;
    esac
done
if [ -z "$bin" ]; then
    for candidate in target/release/adytum target/debug/adytum; do
        if [ -x "$candidate" ]; then bin="$candidate"; break; fi
    done
fi
if [ ! -x "$bin" ]; then
    echo "memory_pressure_probe: no adytum binary found; build with 'cargo build -p adytum-cli' first" >&2
    exit 2
fi
if [ ! -f "$guard" ]; then
    echo "memory_pressure_probe: missing $guard" >&2
    exit 2
fi
abs_bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/adytum-mem-probe.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# Bounded scenario scripts (no unbounded loops, no huge arrays).
printf 'x=[];\nfor i=1:200\n  x=[x i];\nend\nfprintf("%%d\\n",numel(x));\n' > "$tmp/concat.m"
cat > "$tmp/rec_ok.m" <<'M'
function r=rec(k)
  if k<=0
    r=0;
  else
    r=1+rec(k-1);
  end
end
r=rec(200);
fprintf('%d\n',r);
M
cat > "$tmp/rec_deep.m" <<'M'
function r=rec(k)
  if k<=0
    r=0;
  else
    r=1+rec(k-1);
  end
end
r=rec(10000000);
fprintf('%d\n',r);
M

status=0
fail() { printf 'FAIL memory_pressure_probe: %s\n' "$*" >&2; status=1; }

# Check for any live (non-zombie) adytum process started from this binary.
no_leaks() {
    python3 - "$abs_bin" <<'PY'
import os, subprocess, sys
binpath = os.path.abspath(sys.argv[1])
out = subprocess.check_output(["ps", "-axo", "pid=,comm=,args="]).decode("utf-8", "replace")
leaks = []
for line in out.splitlines():
    parts = line.split(None, 2)
    if len(parts) < 3:
        continue
    pid, comm, args = int(parts[0]), parts[1], parts[2]
    if pid == os.getpid():
        continue
    if args.startswith(binpath + " ") or args == binpath or comm == "(adytum)":
        leaks.append(f"{pid}:{args[:80]}")
if leaks:
    print("residual adytum: " + "; ".join(leaks), file=sys.stderr)
    sys.exit(1)
PY
}

run_guarded() {
    # run_guarded <label> <expect: ok|fail> <command...>
    local label="$1" expect="$2"; shift 2
    local log="$tmp/$label.log"
    local t0 t1 rc elapsed summary peak
    t0="$(python3 -c 'import time; print(time.time())')"
    timeout 30 python3 "$guard" --limit-mb 1024 --timeout 30 --cleanup \
        --poll-interval 0.02 "$@" >"$log" 2>&1
    rc=$?
    t1="$(python3 -c 'import time; print(time.time())')"
    elapsed="$(python3 -c "print(f'{float('$t1')-float('$t0'):.2f}')")"
    summary="$(grep '^mem_guard: ' "$log" | tail -1)"
    peak="$(printf '%s\n' "$summary" | sed -n 's/.*peak RSS \([0-9]*\) MB.*/\1/p')"
    printf '[%-14s] %s rc=%-3d elapsed=%ss peak_rss=%sMB\n' \
        "$label" "$([ "$expect" = ok ] && echo PASS || echo FAIL-EXPECTED)" "$rc" "$elapsed" "${peak:-?}"
    if [ -z "$peak" ] || [ -z "$summary" ]; then
        fail "$label: guard did not report peak RSS / elapsed"
        sed -n '1,6p' "$log" >&2
        return
    fi
    if [ "$expect" = ok ]; then
        if [ "$rc" -ne 0 ]; then
            fail "$label: expected rc=0, got $rc ($summary)"
            sed -n '1,6p' "$log" >&2
        elif [ "$(python3 -c "print(1 if float('$elapsed') <= 30.5 else 0)")" -ne 1 ]; then
            fail "$label: exceeded 30 s budget ($elapsed s)"
        fi
    else
        # Illegal over-deep call must fail on its own (not via guard timeout or RSS limit).
        if [ "$rc" -eq 0 ] || [ "$rc" -eq 124 ] || [ "$rc" -eq 125 ]; then
            fail "$label: expected in-time failure, got rc=$rc ($summary)"
            sed -n '1,6p' "$log" >&2
        elif [ "$(python3 -c "print(1 if float('$elapsed') < 30 else 0)")" -ne 1 ]; then
            fail "$label: did not fail within 30 s ($elapsed s)"
        fi
    fi
    if ! no_leaks; then
        fail "$label: residual adytum process after guard cleanup"
    fi
}

echo "memory_pressure_probe: guard=--limit-mb 1024 --timeout 30 (limit 1024 MB, per-command 30 s)"

# 1. Large array (~11 MB payload; sum(A(:)) adds bounded temporary pressure).
run_guarded big_array ok \
    "$bin" eval "A=rand(1200,1200); s=sum(A(:)); fprintf('%.1f\n',s);"

# 2. Bounded 200-step concatenation (guards against abnormal growth).
#    20 bounded repetitions give a measurable RSS sample window; each run is
#    still exactly 200 steps of x=[x i] on a 200-element vector.
run_guarded loop_concat ok bash -c '
  for _ in $(seq 1 20); do "$1" run "$2" || exit $?; done
' _ "$bin" "$tmp/concat.m"

# 3. Bounded recursion depth k=200 (20 repetitions for RSS sampling).
run_guarded recursion_ok ok bash -c '
  for _ in $(seq 1 20); do "$1" run "$2" || exit $?; done
' _ "$bin" "$tmp/rec_ok.m"

# 4. Illegal over-deep recursion: must fail within the timeout, no leaked processes.
run_guarded recursion_deep fail \
    "$bin" run "$tmp/rec_deep.m"

if [ "$status" -eq 0 ]; then
    echo "memory_pressure_probe: all bounded pressure scenarios passed"
fi
exit "$status"
