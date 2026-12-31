#!/usr/bin/env bash
# Verifies that running with ADYTUM_JIT=0 gives the same bench/oracle verdicts
# as the default JIT-enabled path (A-15 consistency check).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
bin="${1:-target/release/adytum}"
[ -x "$bin" ] || bin="target/debug/adytum"
[ -x "$bin" ] || { echo "jit_consistency: no adytum binary" >&2; exit 2; }
python3 - "$bin" << 'PY'
import json, os, subprocess, sys
binary = sys.argv[1]

def run(args, env=None):
    e = dict(os.environ)
    if env:
        e.update(env)
    p = subprocess.run([binary] + args, capture_output=True, text=True, env=e)
    return json.loads(p.stdout)

ok = True
# jit corpus cases: stdout must be byte-identical with and without the JIT
for rel in [
    "corpus/cases/builtins/193_jit_multi_output.m",
    "corpus/cases/builtins/194_jit_array_sum.m",
    "corpus/cases/builtins/195_jit_numel.m",
]:
    e = dict(os.environ); e["ADYTUM_JIT"] = "0"
    on = subprocess.run([binary, "run", rel], capture_output=True)
    off = subprocess.run([binary, "run", rel], capture_output=True, env=e)
    if on.returncode != 0 or off.returncode != 0 or on.stdout != off.stdout:
        print(f"FAIL jit corpus {rel}: rc on={on.returncode} off={off.returncode} stdout differs")
        ok = False
    else:
        print(f"ok jit corpus {rel} identical")

# eval path: JIT on/off stdout identical, and eval 1e6 loop is fast (R3-11)
eval_cases = [
    "s=0; for k=1:1000000, s=s+k; end; disp(s)",
    "disp(sum(1:10))",
    "x=3; for k=1:5; x=x+k; end; disp(x)",
]
for code in eval_cases:
    e = dict(os.environ); e["ADYTUM_JIT"] = "0"
    on = subprocess.run([binary, "eval", code], capture_output=True)
    off = subprocess.run([binary, "eval", code], capture_output=True, env=e)
    if on.returncode != 0 or off.returncode != 0 or on.stdout != off.stdout:
        print(f"FAIL eval {code!r}: rc on={on.returncode} off={off.returncode} stdout differs")
        ok = False
    else:
        print("ok eval identical")
timed = subprocess.run(
    [binary, "eval", "t=tic; s=0; for k=1:1000000, s=s+k; end; disp(toc(t))"],
    capture_output=True, text=True,
)
if timed.returncode != 0:
    print("FAIL eval perf: rc", timed.returncode)
    ok = False
else:
    try:
        secs = float(timed.stdout.strip().splitlines()[-1].strip())
        if secs <= 0.05:
            print(f"ok eval 1e6 loop {secs:.4f}s <= 0.05s")
        else:
            print(f"FAIL eval 1e6 loop {secs:.4f}s > 0.05s")
            ok = False
    except Exception:
        print("FAIL eval perf: cannot parse output", repr(timed.stdout[:80]))
        ok = False

# bench perf: compare passed flags per case
a = run(["bench", "--suite", "perf", "--json"])
b = run(["bench", "--suite", "perf", "--json"], {"ADYTUM_JIT": "0"})
pa = [(c["name"], c["passed"]) for c in a.get("cases", [])]
pb = [(c["name"], c["passed"]) for c in b.get("cases", [])]
if pa != pb:
    print("FAIL perf passed flags differ:\n ", pa, "\n ", pb)
    ok = False
else:
    print(f"ok perf cases identical ({len(pa)} cases)")

# oracle suites: compare case verdict lists
for suite in ["core", "builtins", "linalg", "toolbox"]:
    oa = run(["oracle", "run", "--suite", suite, "--json"])
    ob = run(["oracle", "run", "--suite", suite, "--json"], {"ADYTUM_JIT": "0"})
    va = [(c["name"], c["passed"]) for c in oa.get("cases", [])]
    vb = [(c["name"], c["passed"]) for c in ob.get("cases", [])]
    if va != vb:
        print(f"FAIL oracle {suite} verdicts differ")
        ok = False
    else:
        print(f"ok oracle {suite} identical ({len(va)} cases)")

# jit_cases_passed metric must drop to 0 when disabled
smoke_off = run(["bench", "--suite", "smoke", "--json"], {"ADYTUM_JIT": "0"})
m = {x["name"]: x["value"] for x in smoke_off.get("metrics", [])}
jit_off = m.get("jit_cases_passed", -1)
if jit_off != 0:
    print(f"FAIL jit_cases_passed with ADYTUM_JIT=0 is {jit_off}, expected 0")
    ok = False
else:
    print("ok jit_cases_passed = 0 with ADYTUM_JIT=0")
sys.exit(0 if ok else 1)
PY
