#!/usr/bin/env bash
# Usability gate (U1-U6): runs the user-facing acceptance checks against the
# built CLI and the gates. Exit 0 when every check passes.
#
# Usage: bash scripts/usability_gate.sh [--bin <path-to-adytum>]
set -u

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1

bin=""
while [ $# -gt 0 ]; do
    case "$1" in
        --bin) bin="${2:-}"; shift 2 ;;
        -h|--help) sed -n '2,7p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "usability_gate: unknown argument: $1" >&2; exit 2 ;;
    esac
done
if [ -z "$bin" ]; then
    for candidate in target/release/adytum target/debug/adytum; do
        if [ -x "$candidate" ]; then bin="$candidate"; break; fi
    done
fi
if [ -z "$bin" ]; then
    echo "usability_gate: no adytum binary found; build with 'cargo build -p adytum-cli' first" >&2
    exit 2
fi

status=0
pass() { printf 'ok: %s\n' "$*"; }
fail() { printf 'FAIL: %s\n' "$*" >&2; status=1; }

# Known-fail ratchet for standard-syntax checks (RT-11c). Entries in
# scripts/gate_known_fail.txt use the "gate:<id>" prefix; a listed check that
# PASSES is a stale entry and fails the gate.
kf_file="$root/scripts/gate_known_fail.txt"
kf_list=""
if [ -f "$kf_file" ]; then
    kf_list="$(grep -vE '^[[:space:]]*(#|$)' "$kf_file" | tr -d ' \r')"
fi
kf_contains() { printf '%s\n' "$kf_list" | grep -qx "gate:$1"; }

check_std() {
    # check_std <id> <description> <kind> <args...>
    #   kind = contains <expected> <cmd...> | lines <min> <cmd...> | exit0 <cmd...>
    local id="$1" desc="$2" kind="$3"
    shift 3
    local ok=0
    case "$kind" in
        contains)
            local expected="$1"; shift
            local out
            if out=$("$@" 2>&1) && printf '%s' "$out" | grep -qF -- "$expected"; then ok=1; fi
            ;;
        lines)
            local minlines="$1"; shift
            local out n
            out=$("$@" 2>&1) || true
            n=$(printf '%s\n' "$out" | wc -l | tr -d ' ')
            if [ "$n" -ge "$minlines" ]; then ok=1; fi
            ;;
        exit0)
            if "$@" >/dev/null 2>&1; then ok=1; fi
            ;;
        *)
            fail "check_std: unknown kind $kind"
            return
            ;;
    esac
    if [ "$ok" -eq 1 ]; then
        if kf_contains "$id"; then
            fail "stale known-fail entry gate:$id now passes — 从 scripts/gate_known_fail.txt 删除该条"
        else
            pass "$desc"
        fi
    else
        if kf_contains "$id"; then
            printf 'kfail: %s (gate:%s)\n' "$desc" "$id"
        else
            fail "$desc"
        fi
    fi
}

check_contains() {
    # check_contains <description> <expected substring> <command...>
    local desc="$1" expected="$2"; shift 2
    local out
    if out=$("$@" 2>&1) && printf '%s' "$out" | grep -qF -- "$expected"; then
        pass "$desc"
    else
        fail "$desc (expected '$expected', got: $(printf '%s' "$out" | head -2 | tr '\n' ' '))"
    fi
}

# U1: direct use from the shell — version, eval, script with shebang.
check_contains "version" "adytum " "$bin" --version
check_contains "eval arithmetic" "5" "$bin" eval "disp(2+3)"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/adytum-usability.XXXXXX")
printf '#!/usr/bin/env adytum\nx = 2; disp(x)\n' > "$tmp/script.m"
check_contains "direct script with shebang" "2" "$bin" "$tmp/script.m"
if "$bin" run "$tmp/script.m" 2>/dev/null | grep -q "ans =" ; then
    fail "run prints a spurious ans ="
else
    pass "run prints no spurious ans ="
fi

# U2: core language and math.
check_contains "classdef + object" "7" "$bin" eval "p = Pt(); disp(p.x)
classdef Pt
  properties
    x = 7
  end
end"
check_contains "linear algebra" "1  1" "$bin" eval "x = [2 1; 1 2] \\ [3; 3]; disp(x')"
check_contains "struct array indexed assignment" "2" "$bin" eval "s=struct(); s(1).a=1; s(2).a=2; disp(numel(s))"

# U3: data and strings.
check_contains "regexp" "1,22" "$bin" eval "s=regexp('a1b22','[0-9]+','match'); disp(strjoin(s,','))"
check_contains "double-quoted string class" "string" "$bin" eval "disp(class(\"abc\"))"
printf '1,2\n3,4\n' > "$tmp/data.csv"
check_contains "readmatrix CSV" "1  2" "$bin" eval "disp(readmatrix('$tmp/data.csv'))"

# U3: examples — every examples/ex*.m must match examples/expected/<name>.txt.
ex_total=0
ex_bad=0
for f in examples/ex*.m; do
    name="$(basename "${f%.m}")"
    exp="examples/expected/$name.txt"
    ex_total=$((ex_total + 1))
    if [ ! -f "$exp" ]; then
        fail "example $name missing expected"
        ex_bad=$((ex_bad + 1))
        continue
    fi
    out=$("$bin" eval "$(printf '%s\ndisp(result)' "$(cat "$f")")" 2>&1)
    if [ "$out" != "$(cat "$exp")" ]; then
        fail "example $name mismatch (got: $(printf '%s' "$out" | head -1))"
        ex_bad=$((ex_bad + 1))
    fi
done
if [ "$ex_total" -ge 40 ] && [ "$ex_bad" -eq 0 ]; then
    pass "examples ($ex_total/$ex_total)"
else
    fail "examples ($((ex_total - ex_bad))/$ex_total)"
fi

# U4: help, diagnostics and the plot suite (>=20 frozen SVG goldens).
check_contains "help plot" "plot" "$bin" eval "help plot"
plot_report=$("$bin" oracle run --suite plot --json 2>/dev/null)
if printf '%s' "$plot_report" | python3 -c 'import json,sys
d=json.load(sys.stdin)
sys.exit(0 if d["cases_total"] >= 20 and d["cases_passed"] == d["cases_total"] else 1)' 2>/dev/null; then
    pass "oracle suite plot (>=20 frozen goldens)"
else
    fail "oracle suite plot"
fi

# U5: performance harness (smoke must pass 7/7).
smoke=$("$bin" bench --suite smoke --json 2>/dev/null)
if printf '%s' "$smoke" | python3 -c 'import json,sys
d=json.load(sys.stdin); m={x["name"]:x["value"] for x in d["metrics"]}
sys.exit(0 if m.get("cases_passed") == m.get("cases_total") and m.get("cases_total",0) > 0 else 1)' 2>/dev/null; then
    pass "bench smoke all pass"
else
    fail "bench smoke"
fi

# U5: perf baseline (loop / matmul / fft / csv / str) vs bench/usability_baseline.json
if [ -f bench/usability_baseline.json ]; then
    if python3 - "$bin" bench/usability_baseline.json << 'PYU5'
import json, subprocess, sys
binary, basepath = sys.argv[1], sys.argv[2]
base = json.load(open(basepath))
mult = base.get("threshold_multiplier", 2.0)
runs = []
for _ in range(2):
    try:
        out = subprocess.run([binary, "bench", "--suite", "perf", "--json"], capture_output=True, text=True).stdout
        runs.append(json.loads(out))
    except Exception:
        pass
if not runs:
    sys.exit(1)
cases = {}
for c in runs[0].get("cases", []):
    vals = [r["cases"][i]["duration_ms"] for r in runs for i in range(len(r.get("cases", []))) if r["cases"][i]["name"] == c["name"]]
    cases[c["name"]] = min(vals) if vals else c["duration_ms"]
ok = True
for name, b in base.get("cases", {}).items():
    if name not in cases:
        print(f"usability_gate: U5 missing perf case {name}", file=sys.stderr)
        ok = False
        continue
    limit = b * mult
    status = "ok" if cases[name] <= limit else "FAIL"
    print(f"U5 {name}: {cases[name]} ms (baseline {b}, limit {limit:.1f}) {status}")
    if cases[name] > limit:
        ok = False
sys.exit(0 if ok else 1)
PYU5
    then
        pass "U5 perf baseline (5 categories)"
    else
        fail "U5 perf baseline"
    fi
fi

# U5b: scale suite (6 larger workloads, RSS cap from bench/scale_baseline.json).
if python3 - "$bin" bench/scale_baseline.json << 'PYU5B'
import json, subprocess, sys
binary, basepath = sys.argv[1], sys.argv[2]
base = json.load(open(basepath))
mult = base.get("threshold_multiplier", 2.0)
cap = base.get("rss_cap_mb", 2048)
runs = []
for _ in range(2):
    try:
        out = subprocess.run([binary, "bench", "--suite", "scale", "--json"], capture_output=True, text=True).stdout
        runs.append(json.loads(out))
    except Exception:
        pass
if not runs:
    sys.exit(1)
d = runs[0]
mm = {x["name"]: x["value"] for x in d.get("metrics", [])}
cases = {}
for c in d.get("cases", []):
    vals = [r["cases"][i]["duration_ms"] for r in runs for i in range(len(r.get("cases", []))) if r["cases"][i]["name"] == c["name"]]
    cases[c["name"]] = min(vals) if vals else c["duration_ms"]
rss_vals = []
for r in runs:
    for x in r.get("metrics", []):
        if x.get("name") == "rss_mb":
            rss_vals.append(x.get("value", 1e9))
rss = min(rss_vals) if rss_vals else 1e9
ok = mm.get("cases_total", 0) >= 6 and mm.get("cases_passed") == mm.get("cases_total") and rss <= cap
for name, b in base.get("cases", {}).items():
    if name not in cases:
        print("missing", name, file=sys.stderr); ok = False; continue
    if cases[name] > (b or 1) * mult and cases[name] > 50:
        print(f"slow {name}: {cases[name]} > {b * mult:.0f}", file=sys.stderr); ok = False
print(f"scale: {mm.get('cases_passed')}/{mm.get('cases_total')} rss_mb={rss} cap={cap}")
sys.exit(0 if ok else 1)
PYU5B
then
    pass "U5b scale suite (6 cases + rss cap)"
else
    fail "U5b scale suite"
fi

# U5c: JIT consistency — ADYTUM_JIT=0 gives identical verdicts and
# jit_cases_passed = 0.
if bash scripts/jit_consistency.sh "$bin" >/dev/null 2>&1; then
    pass "U5c jit consistency (ADYTUM_JIT=0)"
else
    fail "U5c jit consistency"
fi

# U6: Track T suites run and pass.
for suite in core builtins linalg program sparse lang toolbox io table formats syntax; do
    report=$("$bin" oracle run --suite "$suite" --json 2>/dev/null)
    if printf '%s' "$report" | python3 -c 'import json,sys
d=json.load(sys.stdin); sys.exit(0 if d["cases_passed"] == d["cases_total"] else 1)' 2>/dev/null; then
        pass "oracle suite $suite"
    else
        fail "oracle suite $suite"
    fi
done

# Standard MATLAB syntax checks (RT-11c; ratchet via scripts/gate_known_fail.txt).
check_std eig_similarity "eig 3x3 similarity matrix eigenvalues" exit0 "$bin" eval "P=[1 1 0;0 1 1;1 0 1]; A=P*diag([1 2 3])*inv(P); v=sort(real(eig(A))); d=0; for k=1:3, d=max(d,abs(v(k)-k)); end; if d >= 1e-8, error('eig mismatch'); end"
check_std help_sin "help sin has >= 3 lines" lines 3 "$bin" help sin
check_std datetime_days "datetime('2026-12-30') + days(10)" exit0 "$bin" eval "d=datetime('2026-12-30'); d2=d+days(10); if ~strcmp(class(d2),'datetime'), error('datetime'); end"
check_std complex_sum "sum([1+2i 3]) == 4+2i" contains "4.0000 + 2.0000i" "$bin" eval "disp(sum([1+2i 3]))"
check_std fzero_basic "fzero(@(x) x^2-2, 1)" exit0 "$bin" eval "r=fzero(@(x) x^2-2, 1); if abs(r-sqrt(2)) > 1e-6, error('fzero'); end"
check_std png_title "PNG title pixels via png_probe" exit0 bash -c "[ -f scripts/plot_pixel_checks.sh ] && [ -f scripts/png_probe.py ] && bash scripts/plot_pixel_checks.sh >/dev/null 2>&1"
check_std table_std "standard table([1;2],[3;4]) position constructor" contains "2" "$bin" eval "T = table([1;2], [3;4]); disp(height(T))"

# U7: offline bundle contents (MB2-07).
if bash scripts/build_offline.sh --out "$tmp/offline" >/dev/null 2>&1; then
    tgz=$(ls "$tmp"/offline/adytum-offline-*.tar.gz 2>/dev/null | head -1)
    if [ -n "$tgz" ] && tar tzf "$tgz" | grep -q "bin/adytum" \
        && tar tzf "$tgz" | grep -q "share/adytum/stdlib/" \
        && tar tzf "$tgz" | grep -q "share/adytum/LICENSE"; then
        pass "U7 offline bundle contents"
    else
        fail "U7 offline bundle contents"
    fi
else
    fail "U7 offline bundle build"
fi

# §1.4: bounded memory/timeout pressure probe (RSS ceiling 1024 MB, 30 s/command).
if [ -f scripts/memory_pressure_probe.sh ]; then
    if out=$(timeout 120 bash scripts/memory_pressure_probe.sh --bin "$bin" 2>&1); then
        pass "U8 bounded memory pressure probe"
        printf '%s\n' "$out" | sed 's/^/    /'
    else
        fail "U8 bounded memory pressure probe"
        printf '%s\n' "$out" >&2
    fi
else
    fail "U8 bounded memory pressure probe (missing scripts/memory_pressure_probe.sh)"
fi

rm -rf "$tmp"
if [ "$status" -eq 0 ]; then
    echo "usability_gate: all checks passed"
fi
exit "$status"
